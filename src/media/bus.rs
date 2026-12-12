//! The process-wide audio bus.
//!
//! Every source the app plays — a video's soundtrack, the audio dock's
//! track, a media cue from the service plan — is a [`rodio::Player`] on one
//! shared [`rodio::mixer::Mixer`]. The room hears the mix, and so do the
//! recorder and the NDI broadcast: a [`Tap`] copies the mix into a ring
//! buffer, and a [`AudioReader`] takes a copy of it from its own cursor.
//!
//! The ring is the answer to the two questions the rest of the app asks:
//! what is the room hearing right now ([`AudioBus::mixdown`]) and what does
//! the take need to hold ([`AudioBus::reader`]). A reader that falls behind
//! the ring loses its oldest samples rather than blocking the sound, and the
//! loss is counted so the operator can be told.

use rodio::mixer::{self, Mixer};
use rodio::source::Zero;
use rodio::{
    ChannelCount, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Player, SampleRate, Source,
};
use std::sync::{Arc, Mutex, OnceLock};

/// The sample rate of the bus.
///
/// One rate for every consumer keeps the recorder and the broadcast from
/// resampling the same mix twice.
pub const SAMPLE_RATE: u32 = BUS_RATE.get();

/// The channels of the bus: stereo, interleaved between tracks.
pub const CHANNELS: usize = BUS_CHANNELS.get() as usize;

/// The number of seconds of the mix the tap keeps.
///
/// It is a delay line for a reader that arrives a moment late and a cushion
/// for a reader that is a moment slow; four seconds is longer than either.
const TAP_SECONDS: usize = 4;

/// How many interleaved samples the tap holds.
const TAP_CAPACITY: usize = SAMPLE_RATE as usize * CHANNELS * TAP_SECONDS;

const BUS_CHANNELS: ChannelCount = rodio::nz!(2);
const BUS_RATE: SampleRate = rodio::nz!(48_000);

fn bus_channels() -> ChannelCount {
    BUS_CHANNELS
}

fn bus_rate() -> SampleRate {
    BUS_RATE
}

/// The interleaved samples the bus produced, in a ring.
///
/// The writer is the audio device's callback; the readers are the recorder,
/// the broadcast and the dock's mixdown. A reader has a cursor of its own,
/// so two consumers see the same mix instead of taking it from each other.
struct TapRing {
    buffer: Vec<f32>,
    /// Every sample ever written, one at a time, interleaved.
    written: u64,
}

impl TapRing {
    fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![0.0; capacity],
            written: 0,
        }
    }

    fn capacity(&self) -> usize {
        self.buffer.len()
    }

    /// The oldest sample still in the ring.
    fn oldest(&self) -> u64 {
        self.written.saturating_sub(self.capacity() as u64)
    }

    fn push(&mut self, sample: f32) {
        if self.buffer.is_empty() {
            return;
        }
        let sample = sample.clamp(-1.0, 1.0);
        let index = (self.written % self.capacity() as u64) as usize;
        self.buffer[index] = sample;
        self.written += 1;
    }

    /// Copy the samples from `cursor` onwards, up to `out.len()`.
    ///
    /// The cursor is moved past the samples that were copied. A cursor that
    /// fell behind the ring is moved to the oldest sample there is, and the
    /// gap is counted by the reader, not by the ring: the ring cannot know
    /// whether anybody cared about the sample it overwrote.
    fn read(&self, cursor: &mut u64, out: &mut [f32]) -> usize {
        if out.is_empty() || self.buffer.is_empty() {
            return 0;
        }
        *cursor = (*cursor).max(self.oldest());
        let available = self.written.saturating_sub(*cursor) as usize;
        let count = available.min(out.len());
        for (index, slot) in out[..count].iter_mut().enumerate() {
            let position = *cursor + index as u64;
            let ring_index = (position % self.capacity() as u64) as usize;
            *slot = self.buffer[ring_index];
        }
        *cursor += count as u64;
        count
    }
}

/// A copy of the bus mix, taken at the reader's own pace.
///
/// The reader starts at the moment it is made — a take that begins in the
/// middle of a service does not get the four seconds before it — and it
/// never blocks the sound. A reader that is slower than the audio device
/// loses the samples that were overwritten, which [`AudioReader::lost_samples`]
/// counts.
pub struct AudioReader {
    ring: Arc<Mutex<TapRing>>,
    cursor: u64,
    lost: u64,
    warned: bool,
}

impl AudioReader {
    /// Fill `out` with the next interleaved samples of the mix.
    ///
    /// Returns how many samples were copied. The rest of `out` is left as
    /// it was: a caller that needs a whole frame fills the gap with silence.
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ring = self
            .ring
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let oldest = ring.oldest();
        if self.cursor < oldest {
            self.lost += oldest - self.cursor;
            if !self.warned {
                self.warned = true;
                log::warn!(
                    "[audio] a reader fell {:.1}s behind the bus; the oldest samples are dropped",
                    (oldest - self.cursor) as f32 / (SAMPLE_RATE as f32 * CHANNELS as f32)
                );
            }
        }
        self.cursor = self.cursor.max(oldest);
        let mut cursor = self.cursor;
        let count = ring.read(&mut cursor, out);
        self.cursor = cursor;
        count
    }

    /// The interleaved samples this reader never saw, because the ring had
    /// moved past them.
    pub fn lost_samples(&self) -> u64 {
        self.lost
    }

    /// The frames of audio this reader never saw.
    pub fn lost_frames(&self) -> u64 {
        self.lost / CHANNELS as u64
    }
}

/// A `Source` that copies every sample the bus produces into the ring.
struct Tap<S> {
    inner: S,
    ring: Arc<Mutex<TapRing>>,
}

impl<S> Iterator for Tap<S>
where
    S: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.inner.next()?;
        let clamped = sample.clamp(-1.0, 1.0);
        // A reader that panicked left the ring usable — it is a buffer, not
        // a state machine — and the sound going out must not depend on it.
        let mut ring = self
            .ring
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        ring.push(clamped);
        Some(clamped)
    }
}

impl<S> Source for Tap<S>
where
    S: Source<Item = f32>,
{
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

/// What one [`AudioBus::mixdown`] took from the bus.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mixdown {
    /// How many interleaved samples were copied.
    pub samples: usize,
    /// The loudest of them, after clamping.
    pub peak: f32,
}

impl Mixdown {
    /// The frames of audio the mixdown holds.
    pub fn frames(&self) -> usize {
        self.samples / CHANNELS
    }
}

/// The one audio output of the process.
///
/// The bus owns the device and the mixer on it. A player made by
/// [`AudioBus::track`] is a track on the bus; the tap behind the mixer is
/// what the recorder and the broadcast read.
pub struct AudioBus {
    /// The mixer every track is added to. `None` on a null bus.
    mixer: Option<Mixer>,
    /// The mix, copied sample by sample as the device pulls it.
    tap: Arc<Mutex<TapRing>>,
    /// The device. It is kept alive for as long as the bus is: dropping it
    /// would stop the sound of every track at once.
    device: Option<MixerDeviceSink>,
    /// The mixdown reader, so [`AudioBus::mixdown`] has a cursor of its own.
    mixdown: Mutex<AudioReader>,
}

impl AudioBus {
    /// Open the default output device and put the bus on it.
    ///
    /// The silent source keeps the mixer's output attached to the device:
    /// rodio removes a source that has run out, and without it a bus that
    /// was silent for a moment would never be heard again — the track
    /// added later would be mixed into nothing.
    pub fn output() -> Result<Self, DeviceSinkError> {
        let device = DeviceSinkBuilder::open_default_sink()?;
        let (mixer, output) = mixer::mixer(bus_channels(), bus_rate());
        mixer.add(Zero::new(bus_channels(), bus_rate()));

        let tap = Arc::new(Mutex::new(TapRing::new(TAP_CAPACITY)));
        device.mixer().add(Tap {
            inner: output,
            ring: Arc::clone(&tap),
        });

        log::info!(
            "[audio] bus opened at {} Hz stereo on a {} Hz device",
            SAMPLE_RATE,
            device.config().sample_rate()
        );

        let reader = AudioReader {
            ring: Arc::clone(&tap),
            cursor: 0,
            lost: 0,
            warned: false,
        };
        Ok(Self {
            mixer: Some(mixer),
            tap,
            device: Some(device),
            mixdown: Mutex::new(reader),
        })
    }

    /// A bus with no device, for tests and headless paths.
    ///
    /// Nothing is heard and the tap stays silent, which is exactly the audio
    /// a headless run has. The bus has no mixer, so it has no tracks; a
    /// component that plays sound has to handle the absence the way it would
    /// handle a machine with no output device.
    pub fn null() -> Self {
        let reader = AudioReader {
            ring: Arc::new(Mutex::new(TapRing::new(TAP_CAPACITY))),
            cursor: 0,
            lost: 0,
            warned: false,
        };
        Self {
            mixer: None,
            tap: Arc::clone(&reader.ring),
            device: None,
            mixdown: Mutex::new(reader),
        }
    }

    /// The process's bus, opened on first use.
    ///
    /// A device that cannot be opened is reported to the caller; the next
    /// call tries again, so headphones that were plugged in after launch
    /// bring the sound back.
    pub fn global() -> Result<Arc<Self>, DeviceSinkError> {
        static GLOBAL: OnceLock<Mutex<Option<Arc<AudioBus>>>> = OnceLock::new();
        let slot = GLOBAL.get_or_init(|| Mutex::new(None));
        let mut slot = slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(bus) = slot.as_ref() {
            return Ok(Arc::clone(bus));
        }
        let bus = Arc::new(Self::output()?);
        *slot = Some(Arc::clone(&bus));
        Ok(bus)
    }

    /// A player on the bus, whose samples are mixed with every other track.
    ///
    /// A null bus has no mixer, so it has no tracks.
    pub fn track(&self) -> Option<Player> {
        self.mixer.as_ref().map(Player::connect_new)
    }

    /// A reader that starts at the current moment of the mix.
    pub fn reader(&self) -> AudioReader {
        let cursor = self
            .tap
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .written;
        AudioReader {
            ring: Arc::clone(&self.tap),
            cursor,
            lost: 0,
            warned: false,
        }
    }

    /// Take the next samples of the mix, as the room hears them.
    ///
    /// The samples that are not there yet are left alone, so a caller that
    /// asked for a frame gets whatever the bus has. The peak is measured
    /// over what was copied.
    pub fn mixdown(&self, out: &mut [f32]) -> Mixdown {
        let mut reader = self
            .mixdown
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let samples = reader.read(out);
        let peak = out[..samples]
            .iter()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        Mixdown { samples, peak }
    }

    /// The device the bus is on. `None` on a null bus.
    pub fn device(&self) -> Option<&MixerDeviceSink> {
        self.device.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;

    /// A tap on a mixer, the way the bus puts one behind its output.
    fn tapped_mixer(
        capacity: usize,
    ) -> (Mixer, Tap<rodio::mixer::MixerSource>, Arc<Mutex<TapRing>>) {
        let (mixer, output) = mixer::mixer(bus_channels(), bus_rate());
        mixer.add(Zero::new(bus_channels(), bus_rate()));
        let ring = Arc::new(Mutex::new(TapRing::new(capacity)));
        let tap = Tap {
            inner: output,
            ring: Arc::clone(&ring),
        };
        (mixer, tap, ring)
    }

    fn reader(ring: &Arc<Mutex<TapRing>>) -> AudioReader {
        let cursor = ring
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .written;
        AudioReader {
            ring: Arc::clone(ring),
            cursor,
            lost: 0,
            warned: false,
        }
    }

    #[test]
    fn the_mix_sums_two_tracks_and_clamps() {
        let (bus, mut tap, ring) = tapped_mixer(TAP_CAPACITY);
        let mut reader = reader(&ring);

        // Two tracks on one mixer: the bus brings them together, and the
        // tap is what the recorder would hear.
        let (first, output) = Player::new();
        first.append(SamplesBuffer::new(
            bus_channels(),
            bus_rate(),
            vec![0.25_f32; 4800],
        ));
        bus.add(output);
        let (second, output) = Player::new();
        second.append(SamplesBuffer::new(
            bus_channels(),
            bus_rate(),
            vec![0.5_f32; 4800],
        ));
        bus.add(output);

        for _ in 0..4800 {
            tap.next().expect("the bus is kept alive by its silence");
        }

        let mut mix = vec![0.0_f32; 4800];
        assert_eq!(reader.read(&mut mix), 4800);
        assert!(
            mix.iter().all(|sample| (sample - 0.75).abs() < 1e-6),
            "the two tracks are summed: {mix:?}"
        );

        // A track beyond full scale is clamped, so a take cannot carry a
        // sample no player can play.
        let (loud, output) = Player::new();
        loud.append(SamplesBuffer::new(
            bus_channels(),
            bus_rate(),
            vec![1.4_f32; 4800],
        ));
        bus.add(output);
        let mut peak = 0.0_f32;
        for _ in 0..4800 {
            peak = peak.max(tap.next().unwrap());
        }
        assert_eq!(peak, 1.0, "a sum above full scale is clamped");
    }

    #[test]
    fn a_reader_that_falls_behind_loses_the_oldest_samples() {
        let ring = Arc::new(Mutex::new(TapRing::new(4)));
        let mut reader = reader(&ring);
        {
            let mut ring = ring.lock().unwrap();
            for sample in 1..=8 {
                ring.push(sample as f32 / 10.0);
            }
        }
        let mut out = [0.0_f32; 4];
        assert_eq!(reader.read(&mut out), 4);
        assert_eq!(out, [0.5, 0.6, 0.7, 0.8]);
        assert_eq!(reader.lost_samples(), 4);
        assert_eq!(reader.lost_frames(), 2);
    }

    #[test]
    fn a_null_bus_opens_no_device() {
        let bus = AudioBus::null();
        assert!(bus.device().is_none());
        assert!(bus.track().is_none());

        let mut out = [1.0_f32; 8];
        let mix = bus.mixdown(&mut out);
        assert_eq!(mix.samples, 0);
        assert_eq!(mix.peak, 0.0);
        assert_eq!(out, [1.0; 8], "the caller's buffer is left alone");
    }

    #[test]
    fn every_reader_gets_the_same_mix() {
        let (bus, mut tap, ring) = tapped_mixer(TAP_CAPACITY);
        let mut first = reader(&ring);
        let mut second = reader(&ring);

        let (player, output) = Player::new();
        player.append(SamplesBuffer::new(
            bus_channels(),
            bus_rate(),
            vec![0.4_f32; 480],
        ));
        bus.add(output);
        for _ in 0..480 {
            tap.next().unwrap();
        }

        let mut a = vec![0.0_f32; 480];
        let mut b = vec![0.0_f32; 480];
        assert_eq!(first.read(&mut a), 480);
        assert_eq!(second.read(&mut b), 480);
        assert_eq!(a, b, "a reader does not take the mix from another");
        assert_eq!(first.lost_samples(), 0);
        assert_eq!(second.lost_samples(), 0);
    }
}
