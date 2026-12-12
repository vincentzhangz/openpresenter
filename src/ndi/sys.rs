use std::ffi::c_char;

#[repr(C)]
pub struct NDIlib_send_instance_t {
    _private: [u8; 0],
}

#[repr(C)]
pub struct NDIlib_video_frame_v2_t {
    pub xres: i32,
    pub yres: i32,
    pub fourcc: u32,
    pub frame_rate_n: i32,
    pub frame_rate_d: i32,
    pub picture_aspect_ratio: f32,
    pub frame_format_type: i32,
    pub timecode: i64,
    pub p_data: *const u8,
    pub line_stride_in_bytes: i32,
    pub p_metadata: *const c_char,
    pub timestamp: i64,
}

impl Default for NDIlib_video_frame_v2_t {
    fn default() -> Self {
        Self {
            xres: 0,
            yres: 0,
            fourcc: FOURCC_BGRA,
            frame_rate_n: 60,
            frame_rate_d: 1,
            picture_aspect_ratio: 16.0 / 9.0,
            frame_format_type: 0,
            timecode: 0,
            p_data: std::ptr::null(),
            line_stride_in_bytes: 0,
            p_metadata: std::ptr::null(),
            timestamp: 0,
        }
    }
}

#[repr(C)]
pub struct NDIlib_send_create_t {
    pub p_ndi_name: *const c_char,
    pub p_groups: *const c_char,
    pub clock_video: bool,
    pub clock_audio: bool,
}

/// An audio frame, in the layout NDI expects: the channels one after
/// another, each `no_samples` floats long.
#[repr(C)]
pub struct NDIlib_audio_frame_v2_t {
    /// The sample rate of this buffer.
    pub sample_rate: i32,
    /// The number of audio channels.
    pub no_channels: i32,
    /// The number of audio samples per channel.
    pub no_samples: i32,
    /// The timecode of this frame, in 100-nanosecond intervals.
    pub timecode: i64,
    /// The audio data.
    pub p_data: *mut f32,
    /// The stride from one channel to the next, in bytes.
    pub channel_stride_in_bytes: i32,
    /// Per-frame metadata; null when there is none.
    pub p_metadata: *const c_char,
    /// The moment the frame was submitted, in 100-nanosecond intervals.
    pub timestamp: i64,
}

/// Ask NDI to time-stamp the frame itself.
///
/// The name is the SDK's own (`NDIlib_send_timecode_synthesize`), kept so a
/// reader can match it against the header.
#[allow(non_upper_case_globals)]
pub const NDIlib_send_timecode_synthesize: i64 = i64::MAX;

pub const FOURCC_BGRA: u32 = 0x41524742;

#[cfg(not(feature = "ndi-sdk"))]
#[allow(non_snake_case)]
pub unsafe fn NDIlib_initialize() -> bool {
    log::info!("NDI stub: initialize called (no-op)");
    true
}

#[cfg(not(feature = "ndi-sdk"))]
#[allow(non_snake_case)]
pub unsafe fn NDIlib_destroy() {
    log::info!("NDI stub: destroy called (no-op)");
}

#[cfg(not(feature = "ndi-sdk"))]
#[allow(non_snake_case)]
pub unsafe fn NDIlib_send_create(
    _p_create_settings: *const NDIlib_send_create_t,
) -> *mut NDIlib_send_instance_t {
    log::info!("NDI stub: send_create called (returning dummy pointer)");
    std::ptr::dangling_mut::<NDIlib_send_instance_t>()
}

#[cfg(not(feature = "ndi-sdk"))]
#[allow(non_snake_case)]
pub unsafe fn NDIlib_send_destroy(_p_instance: *mut NDIlib_send_instance_t) {
    log::info!("NDI stub: send_destroy called (no-op)");
}

#[cfg(not(feature = "ndi-sdk"))]
#[allow(non_snake_case)]
pub unsafe fn NDIlib_send_send_video_v2(
    _p_instance: *mut NDIlib_send_instance_t,
    p_video_data: *const NDIlib_video_frame_v2_t,
) {
    unsafe {
        let frame = &*p_video_data;
        log::info!(
            "NDI stub: send_video_v2 called ({}x{}, no-op)",
            frame.xres,
            frame.yres
        );
    }
}

#[cfg(not(feature = "ndi-sdk"))]
#[allow(non_snake_case)]
pub unsafe fn NDIlib_send_send_audio_v2(
    _p_instance: *mut NDIlib_send_instance_t,
    p_audio_data: *const NDIlib_audio_frame_v2_t,
) {
    unsafe {
        let frame = &*p_audio_data;
        log::debug!(
            "NDI stub: send_audio_v2 called ({} Hz, {} ch, no-op)",
            frame.sample_rate,
            frame.no_channels
        );
    }
}

#[cfg(feature = "ndi-sdk")]
unsafe extern "C" {
    pub fn NDIlib_initialize() -> bool;
    pub fn NDIlib_destroy();
    pub fn NDIlib_send_create(
        p_create_settings: *const NDIlib_send_create_t,
    ) -> *mut NDIlib_send_instance_t;
    pub fn NDIlib_send_destroy(p_instance: *mut NDIlib_send_instance_t);
    pub fn NDIlib_send_send_video_v2(
        p_instance: *mut NDIlib_send_instance_t,
        p_video_data: *const NDIlib_video_frame_v2_t,
    );
    pub fn NDIlib_send_send_audio_v2(
        p_instance: *mut NDIlib_send_instance_t,
        p_audio_data: *const NDIlib_audio_frame_v2_t,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The struct has to match the SDK's own layout: a field in the wrong
    /// place would send the picture's bytes as sound.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn the_audio_frame_matches_the_sdk_layout() {
        assert_eq!(std::mem::size_of::<NDIlib_audio_frame_v2_t>(), 56);
    }
}
