//! FFmpeg n9.0's structures as modern/bink.cpp uses them (round 14 step 0, 2026-12-22; for stage 2's movies lane). The C++ loads
//! the DLLs at run time (avformat-63, avcodec-63, avutil-61, swscale-10, swresample-7) and FFmpeg allocates every structure, so the
//! Rust only reads fields: each structure is declared up to the last field bink.cpp reads (a prefix, never made or sized by the Rust),
//! except AVRational and AVChannelLayout, which bink.cpp keeps by value (complete). AVCodecContext's fields lie past about 40 others,
//! so they are offsets (`codec_ctx`). Every offset, size and constant here is compared with FFmpeg's own headers by
//! tools/host-ffi-check.mjs (a C++ program built against FFMPEG_DIR's include folder); a different FFmpeg fails that check.
#![allow(non_camel_case_types, non_snake_case, dead_code)]
use core::ffi::{c_char, c_void};

/// `AVRational` (libavutil/rational.h), complete.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AVRational {
    pub num: i32,
    pub den: i32,
}

/// `AVChannelLayout` (libavutil/channel_layout.h), complete: bink.cpp keeps the stereo layout on its stack.
#[repr(C)]
pub struct AVChannelLayout {
    pub order: i32,          // enum AVChannelOrder
    pub nb_channels: i32,
    pub u: AVChannelLayoutU, // uint64_t mask or AVChannelCustom *map
    pub opaque: *mut c_void,
}
#[repr(C)]
pub union AVChannelLayoutU {
    pub mask: u64,
    pub map: *mut c_void,
}

pub const AV_NUM_DATA_POINTERS: usize = 8;

/// `AVFrame` (libavutil/frame.h), a prefix.
#[repr(C)]
pub struct AVFrame {
    pub data: [*mut u8; AV_NUM_DATA_POINTERS],
    pub linesize: [i32; AV_NUM_DATA_POINTERS],
    pub extended_data: *mut *mut u8,
    pub width: i32,
    pub height: i32,
    pub nb_samples: i32,
    pub format: i32,
}

/// `AVPacket` (libavcodec/packet.h), a prefix.
#[repr(C)]
pub struct AVPacket {
    pub buf: *mut c_void,
    pub pts: i64,
    pub dts: i64,
    pub data: *mut u8,
    pub size: i32,
    pub stream_index: i32,
}

/// `AVFormatContext` (libavformat/avformat.h), a prefix.
#[repr(C)]
pub struct AVFormatContext {
    pub av_class: *const c_void,
    pub iformat: *const c_void,
    pub oformat: *const c_void,
    pub priv_data: *mut c_void,
    pub pb: *mut c_void,
    pub ctx_flags: i32,
    pub nb_streams: u32,
    pub streams: *mut *mut AVStream,
    pub nb_stream_groups: u32,
    pub stream_groups: *mut *mut c_void,
    pub nb_chapters: u32,
    pub chapters: *mut *mut c_void,
    pub url: *mut c_char,
    pub start_time: i64,
    pub duration: i64,
}

/// `AVStream` (libavformat/avformat.h), a prefix.
#[repr(C)]
pub struct AVStream {
    pub av_class: *const c_void,
    pub index: i32,
    pub id: i32,
    pub codecpar: *mut AVCodecParameters,
    pub priv_data: *mut c_void,
    pub time_base: AVRational,
    pub start_time: i64,
    pub duration: i64,
    pub nb_frames: i64,
    pub disposition: i32,
    pub discard: i32, // enum AVDiscard
    pub sample_aspect_ratio: AVRational,
    pub metadata: *mut c_void,
    pub avg_frame_rate: AVRational,
}

/// `AVCodecParameters` (libavcodec/codec_par.h), a prefix.
#[repr(C)]
pub struct AVCodecParameters {
    pub codec_type: i32, // enum AVMediaType
    pub codec_id: i32,   // enum AVCodecID
}

/// `AVCodecContext` (libavcodec/avcodec.h): opaque; the fields bink.cpp reads, as byte offsets and sizes.
pub enum AVCodecContext {}
pub mod codec_ctx {
    /// (offset, size) of each field.
    pub const WIDTH: (usize, usize) = (112, 4);
    pub const HEIGHT: (usize, usize) = (116, 4);
    pub const SAMPLE_RATE: (usize, usize) = (344, 4);
    pub const SAMPLE_FMT: (usize, usize) = (348, 4); // enum AVSampleFormat
    pub const CH_LAYOUT: (usize, usize) = (352, 24); // AVChannelLayout, by value
}

// The constants bink.cpp uses (enums and #defines of the headers).
pub const AVMEDIA_TYPE_VIDEO: i32 = 0;
pub const AVMEDIA_TYPE_AUDIO: i32 = 1;
pub const AV_SAMPLE_FMT_S16: i32 = 1;
pub const AV_PIX_FMT_BGR24: i32 = 3;
pub const AV_PIX_FMT_RGB565LE: i32 = 37;
pub const AV_TIME_BASE: i32 = 1_000_000;
pub const SWS_BILINEAR: i32 = 2;
pub const SWS_POINT: i32 = 0x10;
pub const SWS_ACCURATE_RND: i32 = 0x40000;
pub const SWS_FULL_CHR_H_INT: i32 = 0x2000;
// The DLL names' numbers (bink.cpp loads avformat-63, avcodec-63, avutil-61, swscale-10, swresample-7).
pub const LIBAVFORMAT_VERSION_MAJOR: i32 = 63;
pub const LIBAVCODEC_VERSION_MAJOR: i32 = 63;
pub const LIBAVUTIL_VERSION_MAJOR: i32 = 61;
pub const LIBSWSCALE_VERSION_MAJOR: i32 = 10;
pub const LIBSWRESAMPLE_VERSION_MAJOR: i32 = 7;
