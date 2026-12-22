//! The Rust side of tools/host-ffi-check.mjs (round 14 step 0, 2026-12-22): the test `host_ffi_dump` writes, to the file named by
//! HOST_FFI_OUT, the same lines as the tool's C++ program: for each structure its size and alignment (complete ones only), each
//! field's offset and size, the constants, and each shader's words. Without HOST_FFI_OUT it does nothing (a plain cargo test).
//! HOST_FFI_FAULT=1|2|3 plants a fault in the dump (a wrong AVCodecContext offset, a Vulkan field left out, a shader word changed),
//! which the tool must report.
use super::ffmpeg::*;
use core::mem::size_of;
use std::fmt::Write;

pub(super) fn size_of_ptr<F>(_: *const F) -> usize {
    size_of::<F>()
}

/// `T.f offset size`, with the C names.
macro_rules! fld {
    ($o:expr, $t:ty, $cn:expr, $f:ident, $cf:expr) => {{
        let u = core::mem::MaybeUninit::<$t>::uninit();
        let p = u.as_ptr();
        let s = super::layout::size_of_ptr(unsafe { core::ptr::addr_of!((*p).$f) });
        let _ = std::fmt::Write::write_fmt($o, format_args!("{}.{} {} {}\n", $cn, $cf, core::mem::offset_of!($t, $f), s));
    }};
}
/// `T size N align A`.
macro_rules! whole {
    ($o:expr, $t:ty, $cn:expr) => {{
        let _ = std::fmt::Write::write_fmt($o, format_args!("{} size {} align {}\n", $cn, core::mem::size_of::<$t>(), core::mem::align_of::<$t>()));
    }};
}
pub(super) use {fld, whole};

fn ffmpeg_lines(o: &mut String, fault: u32) {
    whole!(o, AVRational, "AVRational");
    fld!(o, AVRational, "AVRational", num, "num");
    fld!(o, AVRational, "AVRational", den, "den");
    whole!(o, AVChannelLayout, "AVChannelLayout");
    fld!(o, AVChannelLayout, "AVChannelLayout", order, "order");
    fld!(o, AVChannelLayout, "AVChannelLayout", nb_channels, "nb_channels");
    fld!(o, AVChannelLayout, "AVChannelLayout", u, "u");
    fld!(o, AVChannelLayout, "AVChannelLayout", opaque, "opaque");
    macro_rules! all {
        ($t:ident: $($f:ident)*) => { $( fld!(o, $t, stringify!($t), $f, stringify!($f)); )* };
    }
    all!(AVFrame: data linesize extended_data width height nb_samples format);
    all!(AVPacket: buf pts dts data size stream_index);
    all!(AVFormatContext: av_class iformat oformat priv_data pb ctx_flags nb_streams streams nb_stream_groups stream_groups nb_chapters
        chapters url start_time duration);
    all!(AVStream: av_class index id codecpar priv_data time_base start_time duration nb_frames disposition discard sample_aspect_ratio
        metadata avg_frame_rate);
    all!(AVCodecParameters: codec_type codec_id);
    let width = if fault == 1 { (codec_ctx::WIDTH.0 + 4, codec_ctx::WIDTH.1) } else { codec_ctx::WIDTH };
    for (n, (off, sz)) in [("width", width), ("height", codec_ctx::HEIGHT), ("sample_rate", codec_ctx::SAMPLE_RATE),
        ("sample_fmt", codec_ctx::SAMPLE_FMT), ("ch_layout", codec_ctx::CH_LAYOUT)]
    {
        let _ = writeln!(o, "AVCodecContext.{n} {off} {sz}");
    }
    // The AVCodecContext entries must also fit the Rust types they are read as.
    assert_eq!(codec_ctx::CH_LAYOUT.1, size_of::<AVChannelLayout>());
    macro_rules! consts {
        ($($c:ident)*) => { $( let _ = writeln!(o, "const {} {}", stringify!($c), $c as i64); )* };
    }
    consts!(AVMEDIA_TYPE_VIDEO AVMEDIA_TYPE_AUDIO AV_SAMPLE_FMT_S16 AV_PIX_FMT_BGR24 AV_PIX_FMT_RGB565LE AV_TIME_BASE SWS_BILINEAR SWS_POINT
        SWS_ACCURATE_RND SWS_FULL_CHR_H_INT LIBAVFORMAT_VERSION_MAJOR LIBAVCODEC_VERSION_MAJOR LIBAVUTIL_VERSION_MAJOR
        LIBSWSCALE_VERSION_MAJOR LIBSWRESAMPLE_VERSION_MAJOR AV_NUM_DATA_POINTERS);
}

#[cfg(feature = "host_vulkan")]
fn shader_lines(o: &mut String, fault: u32) {
    for (i, (id, w)) in super::vk_shaders::VK_SHADERS.iter().enumerate() {
        let _ = write!(o, "spv {id} {}", w.len());
        for (j, x) in w.iter().enumerate() {
            let x = if fault == 3 && i == 0 && j == w.len() / 2 { x ^ 1 } else { *x };
            let _ = write!(o, " {x:08x}");
        }
        o.push('\n');
    }
}

#[test]
fn host_ffi_dump() {
    let Some(path) = std::env::var_os("HOST_FFI_OUT") else { return };
    let fault: u32 = std::env::var("HOST_FFI_FAULT").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut o = String::new();
    ffmpeg_lines(&mut o, fault);
    #[cfg(feature = "host_vulkan")]
    {
        let mut v = String::new();
        super::vk_layout_gen::dump(&mut v);
        if fault == 2 {
            // the swapchain's extent left out, as if a Rust structure lacked a field
            v = v.lines().filter(|l| !l.starts_with("VkSwapchainCreateInfoKHR.imageExtent ")).map(|l| format!("{l}\n")).collect();
        }
        o += &v;
        shader_lines(&mut o, fault);
    }
    std::fs::write(path, o).unwrap();
}
