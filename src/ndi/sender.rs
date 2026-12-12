use super::FrameRate;
use super::sys::*;
use crate::Result;
use crate::render::Frame;
use std::ffi::CString;

pub struct NdiSender {
    instance: *mut NDIlib_send_instance_t,
    source_name: String,
    width: u32,
    height: u32,
    frame_rate: FrameRate,
    /// The sound of the show, in NDI's channel-after-channel layout.
    ///
    /// It is reused by every send, so a broadcast does not allocate a new
    /// buffer sixty times a second.
    audio_buffer: Vec<f32>,
}

unsafe impl Send for NdiSender {}
unsafe impl Sync for NdiSender {}

impl NdiSender {
    pub fn new(
        source_name: String,
        width: u32,
        height: u32,
        frame_rate: FrameRate,
    ) -> Result<Self> {
        let name_cstr = CString::new(source_name.clone())?;

        let create_settings = NDIlib_send_create_t {
            p_ndi_name: name_cstr.as_ptr(),
            p_groups: std::ptr::null(),
            clock_video: true,
            clock_audio: true,
        };

        let instance = unsafe { NDIlib_send_create(&create_settings) };

        if instance.is_null() {
            anyhow::bail!("Failed to create NDI sender");
        }

        Ok(Self {
            instance,
            source_name,
            width,
            height,
            frame_rate,
            audio_buffer: Vec::new(),
        })
    }

    pub fn send_frame(&mut self, frame: &Frame) -> Result<()> {
        if frame.width != self.width || frame.height != self.height {
            anyhow::bail!(
                "Frame size mismatch: expected {}x{}, got {}x{}",
                self.width,
                self.height,
                frame.width,
                frame.height
            );
        }

        let ndi_frame = NDIlib_video_frame_v2_t {
            xres: self.width as i32,
            yres: self.height as i32,
            fourcc: FOURCC_BGRA,
            frame_rate_n: self.frame_rate.numerator,
            frame_rate_d: self.frame_rate.denominator,
            picture_aspect_ratio: self.width as f32 / self.height as f32,
            frame_format_type: 0,
            timecode: 0,
            p_data: frame.data.as_ptr(),
            line_stride_in_bytes: (self.width * 4) as i32,
            p_metadata: std::ptr::null(),
            timestamp: 0,
        };

        unsafe {
            NDIlib_send_send_video_v2(self.instance, &ndi_frame);
        }

        Ok(())
    }

    /// Send the sound of the show with the picture.
    ///
    /// The bus hands over interleaved stereo samples; NDI wants the channels
    /// one after another, so they are deinterleaved into the sender's own
    /// buffer. The timecode is left to NDI, which knows when the frame is
    /// sent.
    pub fn send_audio(&mut self, samples: &[f32], sample_rate: u32) {
        let frames = planar_stereo(samples, &mut self.audio_buffer);
        if frames == 0 {
            return;
        }

        let audio_frame = NDIlib_audio_frame_v2_t {
            sample_rate: sample_rate as i32,
            no_channels: 2,
            no_samples: frames as i32,
            timecode: NDIlib_send_timecode_synthesize,
            p_data: self.audio_buffer.as_mut_ptr(),
            channel_stride_in_bytes: (frames * std::mem::size_of::<f32>()) as i32,
            p_metadata: std::ptr::null(),
            timestamp: 0,
        };

        unsafe {
            NDIlib_send_send_audio_v2(self.instance, &audio_frame);
        }
    }

    pub fn source_name(&self) -> &str {
        &self.source_name
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}

impl Drop for NdiSender {
    fn drop(&mut self) {
        unsafe {
            NDIlib_send_destroy(self.instance);
        }
    }
}

/// Lay interleaved stereo samples out the way NDI expects them: every left
/// sample, then every right one.
///
/// Returns the number of frames (samples per channel) the buffer holds. The
/// bus is stereo, so a trailing sample without its partner is dropped rather
/// than sent at the wrong channel's stride.
fn planar_stereo(samples: &[f32], out: &mut Vec<f32>) -> usize {
    let frames = samples.len() / 2;
    out.clear();
    out.resize(frames * 2, 0.0);
    let (pairs, _) = samples.as_chunks::<2>();
    for (frame, pair) in pairs.iter().enumerate() {
        out[frame] = pair[0];
        out[frames + frame] = pair[1];
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NDI takes each channel as one plane, not interleaved.
    #[test]
    fn the_channels_are_sent_one_plane_after_the_other() {
        let mut out = Vec::new();
        let frames = planar_stereo(&[1.0, -1.0, 2.0, -2.0, 3.0, -3.0], &mut out);
        assert_eq!(frames, 3);
        assert_eq!(out, [1.0, 2.0, 3.0, -1.0, -2.0, -3.0]);
    }

    /// A sample without its partner is not sent as half a frame.
    #[test]
    fn a_dangling_sample_is_dropped() {
        let mut out = Vec::new();
        assert_eq!(planar_stereo(&[0.5], &mut out), 0);
        assert!(out.is_empty());
    }
}
