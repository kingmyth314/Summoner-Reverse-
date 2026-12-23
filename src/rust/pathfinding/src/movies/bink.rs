//! The eight Bink calls through FFmpeg (round 14 stage 2, notes/movies_host.md): src/decomp/modern/bink.cpp in Rust, line
//! for line. FFmpeg's five DLLs are loaded at the first BinkOpen from the exe's folder and its 26 functions taken by
//! GetProcAddress into `FF` (the C++'s `p_*`); the structures are host_ffi/ffmpeg.rs's (helper_b's table, checked against
//! FFmpeg n9.0's headers by tools/host-ffi-check.mjs). Video becomes RGB565 or 24-bit BGR in BinkCopyToBuffer, paced by
//! the clock in BinkWait; audio 16-bit stereo through waveOut.
//!
//! The functions here are `rs_bink_*`; movies.rs gives them the public names (and the switch). The same file builds in
//! tools/rust-movies-difftest.mjs's crate, which calls them beside the C++'s `cpp_Bink*` on every movie.
//!
//! Test-only, as in the C++: `[Debug] MovieTrace=1` (the trace file, every line as the C++'s), `[Debug] MovieSilent=1`
//! (no waveOut; the audio still converted and traced). `[Debug] RustMovieFault=1..3` plants a fault in this side only:
//! 1 the stereo channels swapped in each block given to waveOut (the forwarding only: decoding is untouched), 2 the last
//! row of each frame not written, 3 BinkNextFrame skips a frame once (frame 10 -> 12).
#![allow(clippy::missing_safety_doc, static_mut_refs)]

use super::ffmpeg::*;
use super::sys::*;
use core::ffi::{c_char, c_int, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null, null_mut};

type Ctx = AVCodecContext;
type Sws = c_void;
type Swr = c_void;

// ---- FFmpeg's functions (bink.cpp's FF_FUNCS, in its order) ----
#[allow(non_snake_case)]
#[derive(Clone, Copy)]
struct Ff {
    avformat_open_input: unsafe extern "C" fn(*mut *mut AVFormatContext, *const c_char, *const c_void, *mut *mut c_void) -> c_int,
    avformat_find_stream_info: unsafe extern "C" fn(*mut AVFormatContext, *mut *mut c_void) -> c_int,
    av_find_best_stream: unsafe extern "C" fn(*mut AVFormatContext, c_int, c_int, c_int, *mut *const c_void, c_int) -> c_int,
    av_read_frame: unsafe extern "C" fn(*mut AVFormatContext, *mut AVPacket) -> c_int,
    avformat_close_input: unsafe extern "C" fn(*mut *mut AVFormatContext),
    avcodec_find_decoder: unsafe extern "C" fn(c_int) -> *const c_void,
    avcodec_alloc_context3: unsafe extern "C" fn(*const c_void) -> *mut Ctx,
    avcodec_parameters_to_context: unsafe extern "C" fn(*mut Ctx, *const AVCodecParameters) -> c_int,
    avcodec_open2: unsafe extern "C" fn(*mut Ctx, *const c_void, *mut *mut c_void) -> c_int,
    avcodec_send_packet: unsafe extern "C" fn(*mut Ctx, *const AVPacket) -> c_int,
    avcodec_receive_frame: unsafe extern "C" fn(*mut Ctx, *mut AVFrame) -> c_int,
    avcodec_free_context: unsafe extern "C" fn(*mut *mut Ctx),
    av_packet_alloc: unsafe extern "C" fn() -> *mut AVPacket,
    av_packet_free: unsafe extern "C" fn(*mut *mut AVPacket),
    av_packet_unref: unsafe extern "C" fn(*mut AVPacket),
    av_frame_alloc: unsafe extern "C" fn() -> *mut AVFrame,
    av_frame_free: unsafe extern "C" fn(*mut *mut AVFrame),
    av_channel_layout_default: unsafe extern "C" fn(*mut AVChannelLayout, c_int),
    sws_getContext: unsafe extern "C" fn(c_int, c_int, c_int, c_int, c_int, c_int, c_int, *mut c_void, *mut c_void, *const f64) -> *mut Sws,
    sws_scale: unsafe extern "C" fn(*mut Sws, *const *const u8, *const c_int, c_int, c_int, *const *mut u8, *const c_int) -> c_int,
    sws_freeContext: unsafe extern "C" fn(*mut Sws),
    swr_alloc_set_opts2: unsafe extern "C" fn(*mut *mut Swr, *const AVChannelLayout, c_int, c_int, *const AVChannelLayout, c_int, c_int, c_int, *mut c_void) -> c_int,
    swr_init: unsafe extern "C" fn(*mut Swr) -> c_int,
    swr_convert: unsafe extern "C" fn(*mut Swr, *const *mut u8, c_int, *const *const u8, c_int) -> c_int,
    swr_free: unsafe extern "C" fn(*mut *mut Swr),
    swr_get_out_samples: unsafe extern "C" fn(*mut Swr, c_int) -> c_int,
}

/// (DLL index into DLLS' load order below, name): the C++'s FF_FUNCS. DLL indices: 0 avutil, 1 swresample, 2 swscale,
/// 3 avcodec, 4 avformat.
const FF_NAMES: [(usize, &[u8]); 26] = [
    (4, b"avformat_open_input\0"), (4, b"avformat_find_stream_info\0"), (4, b"av_find_best_stream\0"),
    (4, b"av_read_frame\0"), (4, b"avformat_close_input\0"),
    (3, b"avcodec_find_decoder\0"), (3, b"avcodec_alloc_context3\0"), (3, b"avcodec_parameters_to_context\0"),
    (3, b"avcodec_open2\0"), (3, b"avcodec_send_packet\0"), (3, b"avcodec_receive_frame\0"),
    (3, b"avcodec_free_context\0"), (3, b"av_packet_alloc\0"), (3, b"av_packet_free\0"), (3, b"av_packet_unref\0"),
    (0, b"av_frame_alloc\0"), (0, b"av_frame_free\0"), (0, b"av_channel_layout_default\0"),
    (2, b"sws_getContext\0"), (2, b"sws_scale\0"), (2, b"sws_freeContext\0"),
    (1, b"swr_alloc_set_opts2\0"), (1, b"swr_init\0"), (1, b"swr_convert\0"), (1, b"swr_free\0"),
    (1, b"swr_get_out_samples\0"),
];
const _: () = assert!(core::mem::size_of::<Ff>() == 26 * 8);
const DLLS: [&[u8]; 5] = [b"avutil-61.dll\0", b"swresample-7.dll\0", b"swscale-10.dll\0", b"avcodec-63.dll\0", b"avformat-63.dll\0"];

static mut FF: MaybeUninit<Ff> = MaybeUninit::uninit();
static mut FF_STATE: c_int = 0; // 0 not tried, 1 loaded, -1 missing

#[inline(always)]
unsafe fn ff() -> &'static Ff {
    &*(addr_of_mut!(FF) as *const Ff)
}

/// One log line: formatted by the C runtime's sprintf (the C++'s modern_log formats with _vsnprintf: the same bytes).
macro_rules! log {
    ($fmt:literal $(, $a:expr)*) => {{
        let mut line = [0u8; 2048];
        sprintf(line.as_mut_ptr() as *mut c_char, concat!($fmt, "\0").as_ptr() as *const c_char $(, $a)*);
        mv_log(line.as_ptr() as *const c_char);
    }};
}

unsafe fn ff_load() -> bool {
    if FF_STATE != 0 {
        return FF_STATE > 0;
    }
    FF_STATE = -1;
    let mut mods: [HMODULE; 5] = [null_mut(); 5];
    for i in 0..5 {
        let mut path = [0u8; 2 * MAX_PATH + 32];
        sprintf(path.as_mut_ptr() as *mut c_char, mvs!("%s\\%s"), mv_dir(), DLLS[i].as_ptr());
        path[MAX_PATH - 1] = 0; // _snprintf(path, MAX_PATH, ...) (no longer path fits a folder the game runs from)
        mods[i] = LoadLibraryA(path.as_ptr() as *const c_char);
        if mods[i].is_null() {
            log!("movies: %s not found; movies are skipped", DLLS[i].as_ptr());
            return false;
        }
    }
    let table = addr_of_mut!(FF) as *mut *mut c_void;
    for (k, (lib, name)) in FF_NAMES.iter().enumerate() {
        let p = GetProcAddress(mods[*lib], name.as_ptr() as *const c_char);
        if p.is_null() {
            log!("movies: %s missing", name.as_ptr());
            return false;
        }
        *table.add(k) = p;
    }
    FF_STATE = 1;
    log!("movies: FFmpeg loaded");
    true
}

// ---- [Debug] MovieTrace, MovieSilent and RustMovieFault ----
static mut MT_FILE: *mut File = null_mut();
static mut MT_TRIED: bool = false;
static mut MT_SILENT: bool = false;
static mut FAULT: c_int = -1;
const FNV0: u64 = 1469598103934665603;

pub unsafe fn fault() -> c_int {
    if FAULT < 0 {
        FAULT = mv_ini_int(mvs!("Debug"), mvs!("RustMovieFault"), 0);
        if !(0..=3).contains(&FAULT) {
            FAULT = 0;
        }
        if FAULT != 0 {
            log!("movies: planted fault %d (RustMovieFault)", FAULT);
        }
    }
    FAULT
}

unsafe fn mt_read_keys() {
    MT_SILENT = mv_ini_int(mvs!("Debug"), mvs!("MovieSilent"), 0) != 0;
    if MT_TRIED {
        return;
    }
    MT_TRIED = true;
    if mv_ini_int(mvs!("Debug"), mvs!("MovieTrace"), 0) == 0 {
        return;
    }
    let mut name = [0u8; MAX_PATH];
    let mut path = [0u8; 2 * MAX_PATH + 32];
    let mut dir = [0u8; MAX_PATH + 32];
    mv_ini_str(mvs!("Debug"), mvs!("MovieTraceFile"), mvs!("agent\\movietrace.txt"), name.as_mut_ptr() as *mut c_char, MAX_PATH as c_int);
    sprintf(path.as_mut_ptr() as *mut c_char, mvs!("%s\\%s"), mv_dir(), name.as_ptr());
    path[MAX_PATH - 1] = 0;
    sprintf(dir.as_mut_ptr() as *mut c_char, mvs!("%s\\agent"), mv_dir());
    dir[MAX_PATH - 1] = 0;
    CreateDirectoryA(dir.as_ptr() as *const c_char, null_mut());
    MT_FILE = fopen(path.as_ptr() as *const c_char, mvs!("wb"));
    if MT_FILE.is_null() {
        log!("movie trace: cannot write %s", path.as_ptr());
        return;
    }
    let head = b"# movietrace 1\n";
    fwrite(head.as_ptr() as *const c_void, 1, head.len(), MT_FILE);
    fflush(MT_FILE);
    log!("movie trace: %s", path.as_ptr());
}

/// One trace line (a newline added), formatted by sprintf as the C++'s vfprintf formats it.
macro_rules! mt_line {
    ($fmt:literal $(, $a:expr)*) => {{
        if !MT_FILE.is_null() {
            let mut line = [0u8; 2 * MAX_PATH + 128];
            let n = sprintf(line.as_mut_ptr() as *mut c_char, concat!($fmt, "\n\0").as_ptr() as *const c_char $(, $a)*);
            if n > 0 {
                fwrite(line.as_ptr() as *const c_void, 1, n as usize, MT_FILE);
            }
            fflush(MT_FILE);
        }
    }};
}

#[inline]
fn mt_hash(mut h: u64, b: &[u8]) -> u64 {
    for &c in b {
        h = (h ^ c as u64).wrapping_mul(1099511628211);
    }
    h
}

/// The name after the last separator.
unsafe fn mt_base(name: *const c_char) -> *const c_char {
    let mut b = name;
    let mut p = name;
    while *p != 0 {
        if *p as u8 == b'\\' || *p as u8 == b'/' {
            b = p.add(1);
        }
        p = p.add(1);
    }
    b
}

// ---- the movie ----
const AUDIO_BUFFERS: usize = 64;

/// bink.cpp's `bink_movie`; the game reads the first four fields (its BINK).
#[repr(C)]
pub struct BinkMovie {
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub frame_num: u32,
    fmt: *mut AVFormatContext,
    vdec: *mut Ctx,
    adec: *mut Ctx,
    vstream: c_int,
    astream: c_int,
    pkt: *mut AVPacket,
    frame: *mut AVFrame,
    aframe: *mut AVFrame,
    sws: *mut Sws,
    swr: *mut Swr,
    have_frame: bool,
    fps: f64,
    start: i64,
    freq: i64,
    wave: HWAVEOUT,
    hdr: [WAVEHDR; AUDIO_BUFFERS],
    next_hdr: c_int,
    dropped: c_int,  // audio chunks dropped with every buffer busy
    max_late: f64,   // the latest a frame was shown after its time, in seconds
    blocks: c_int,   // audio blocks given to waveOut (MovieTrace)
    silent: bool,    // [Debug] MovieSilent: no waveOut
    rs: *mut RustPart, // [Debug] MovieDecoder=rust: the Rust decoder's state (null: FFmpeg)
}

#[inline]
unsafe fn ctx_i32(c: *mut Ctx, f: (usize, usize)) -> c_int {
    *((c as *const u8).add(f.0) as *const c_int)
}
#[inline]
unsafe fn ctx_layout(c: *mut Ctx) -> *const AVChannelLayout {
    (c as *const u8).add(codec_ctx::CH_LAYOUT.0) as *const AVChannelLayout
}

unsafe fn audio_reap(m: *mut BinkMovie) {
    for i in 0..AUDIO_BUFFERS {
        let w = addr_of_mut!((*m).hdr[i]);
        if !(*w).lpData.is_null() && ((*w).dwFlags & WHDR_DONE) != 0 {
            waveOutUnprepareHeader((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
            free((*w).lpData as *mut c_void);
            memset(w as *mut c_void, 0, core::mem::size_of::<WAVEHDR>());
        }
    }
}

/// Fault 1: the stereo channels swapped (16-bit samples, left and right of each frame of 4 bytes).
unsafe fn fault_swap(out: *mut u8, n: c_int) {
    if fault() == 1 {
        for k in 0..n as usize {
            let p = out.add(k * 4) as *mut u16;
            let l = p.read_unaligned();
            p.write_unaligned(p.add(1).read_unaligned());
            p.add(1).write_unaligned(l);
        }
    }
}

/// Decoded audio: converted to 16-bit stereo at the stream's rate and queued on waveOut.
unsafe fn audio_queue(m: *mut BinkMovie) {
    let f = ff();
    if ((*m).wave.is_null() && !(*m).silent) || (*m).swr.is_null() {
        return;
    }
    let af = (*m).aframe;
    if (*m).silent {
        // [Debug] MovieSilent: converted and traced, never played
        let cap = (f.swr_get_out_samples)((*m).swr, (*af).nb_samples);
        if cap <= 0 {
            return;
        }
        let out = malloc(cap as usize * 4) as *mut u8;
        if out.is_null() {
            return;
        }
        let outs = [out];
        let n = (f.swr_convert)((*m).swr, outs.as_ptr(), cap, (*af).extended_data as *const *const u8, (*af).nb_samples);
        if n > 0 {
            fault_swap(out, n);
            let b = (*m).blocks;
            (*m).blocks += 1;
            mt_line!("A %d %d %016llx", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 4)));
        }
        free(out as *mut c_void);
        return;
    }
    audio_reap(m);
    let cap = (f.swr_get_out_samples)((*m).swr, (*af).nb_samples);
    if cap <= 0 {
        return;
    }
    let w = addr_of_mut!((*m).hdr[(*m).next_hdr as usize]);
    if !(*w).lpData.is_null() {
        // all buffers still playing: this chunk is dropped
        (*m).dropped += 1;
        mt_line!("X %d", (*m).blocks);
        return;
    }
    let out = malloc(cap as usize * 4) as *mut u8;
    if out.is_null() {
        return;
    }
    let outs = [out];
    let n = (f.swr_convert)((*m).swr, outs.as_ptr(), cap, (*af).extended_data as *const *const u8, (*af).nb_samples);
    if n <= 0 {
        free(out as *mut c_void);
        return;
    }
    fault_swap(out, n);
    let b = (*m).blocks;
    (*m).blocks += 1;
    mt_line!("A %d %d %016llx", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 4)));
    (*w).lpData = out;
    (*w).dwBufferLength = (n as u32).wrapping_mul(4);
    waveOutPrepareHeader((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
    waveOutWrite((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
    (*m).next_hdr = ((*m).next_hdr + 1) % AUDIO_BUFFERS as c_int;
}

unsafe fn open_decoder(st: *mut AVStream) -> *mut Ctx {
    let f = ff();
    let codec = (f.avcodec_find_decoder)((*(*st).codecpar).codec_id);
    if codec.is_null() {
        return null_mut();
    }
    let mut c = (f.avcodec_alloc_context3)(codec);
    if c.is_null() || (f.avcodec_parameters_to_context)(c, (*st).codecpar) < 0 || (f.avcodec_open2)(c, codec, null_mut()) < 0 {
        (f.avcodec_free_context)(&mut c);
        return null_mut();
    }
    c
}

pub unsafe extern "system" fn rs_bink_open(name: *const c_char, _flags: u32) -> *mut c_void {
    mt_read_keys();
    fault();
    if decoder_rust() {
        return rust_open(name);
    }
    if !ff_load() {
        mt_line!("E %s 1", mt_base(name));
        return null_mut();
    }
    let f = ff();
    let m = calloc(1, core::mem::size_of::<BinkMovie>()) as *mut BinkMovie;
    if m.is_null()
        || (f.avformat_open_input)(addr_of_mut!((*m).fmt), name, null(), null_mut()) < 0
        || (f.avformat_find_stream_info)((*m).fmt, null_mut()) < 0
    {
        log!("movies: cannot open %s", name);
        mt_line!("E %s 2", mt_base(name));
        if !m.is_null() && !(*m).fmt.is_null() {
            (f.avformat_close_input)(addr_of_mut!((*m).fmt));
        }
        free(m as *mut c_void);
        return null_mut();
    }
    (*m).vstream = (f.av_find_best_stream)((*m).fmt, AVMEDIA_TYPE_VIDEO, -1, -1, null_mut(), 0);
    (*m).astream = (f.av_find_best_stream)((*m).fmt, AVMEDIA_TYPE_AUDIO, -1, (*m).vstream, null_mut(), 0);
    log!("movies: %u streams, video %d, audio %d", (*(*m).fmt).nb_streams, (*m).vstream, (*m).astream);
    (*m).vdec = if (*m).vstream >= 0 { open_decoder(*(*(*m).fmt).streams.add((*m).vstream as usize)) } else { null_mut() };
    if (*m).vdec.is_null() {
        log!("movies: no video decoder for %s", name);
        mt_line!("E %s 3", mt_base(name));
        (f.avformat_close_input)(addr_of_mut!((*m).fmt));
        free(m as *mut c_void);
        return null_mut();
    }
    let vs = *(*(*m).fmt).streams.add((*m).vstream as usize);
    let afr = (*vs).avg_frame_rate;
    (*m).fps = if afr.num > 0 { afr.num as f64 / afr.den as f64 } else { 25.0 };
    (*m).width = ctx_i32((*m).vdec, codec_ctx::WIDTH) as u32;
    (*m).height = ctx_i32((*m).vdec, codec_ctx::HEIGHT) as u32;
    // (unsigned int) of a double: clang's 64-bit truncation, then the low 32 bits
    (*m).frames = if (*vs).nb_frames > 0 {
        (*vs).nb_frames as u32
    } else {
        (((*(*m).fmt).duration as f64 / AV_TIME_BASE as f64 * (*m).fps + 0.5) as i64) as u32
    };
    (*m).frame_num = 1;
    (*m).pkt = (f.av_packet_alloc)();
    (*m).frame = (f.av_frame_alloc)();
    (*m).aframe = (f.av_frame_alloc)();

    if (*m).astream >= 0 && {
        (*m).adec = open_decoder(*(*(*m).fmt).streams.add((*m).astream as usize));
        !(*m).adec.is_null()
    } {
        let mut stereo: MaybeUninit<AVChannelLayout> = MaybeUninit::uninit();
        (f.av_channel_layout_default)(stereo.as_mut_ptr(), 2);
        let rate = ctx_i32((*m).adec, codec_ctx::SAMPLE_RATE);
        if (f.swr_alloc_set_opts2)(addr_of_mut!((*m).swr), stereo.as_ptr(), AV_SAMPLE_FMT_S16, rate, ctx_layout((*m).adec),
            ctx_i32((*m).adec, codec_ctx::SAMPLE_FMT), rate, 0, null_mut()) < 0
            || (f.swr_init)((*m).swr) < 0
        {
            (f.swr_free)(addr_of_mut!((*m).swr));
        }
        let wf = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM,
            nChannels: 2,
            nSamplesPerSec: rate as u32,
            nAvgBytesPerSec: (rate as u32).wrapping_mul(4),
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        if (*m).swr.is_null() {
            log!("movies: no resampler for the audio (%d Hz), no sound", rate);
        } else if MT_SILENT {
            (*m).silent = true;
        } else {
            let wr = waveOutOpen(addr_of_mut!((*m).wave), WAVE_MAPPER, &wf, 0, 0, CALLBACK_NULL);
            if wr != MMSYSERR_NOERROR {
                log!("movies: waveOutOpen failed (%u) for %d Hz stereo, no sound", wr, rate);
                (*m).wave = null_mut();
            }
        }
    } else if (*m).astream >= 0 {
        log!("movies: no audio decoder, no sound");
    }
    QueryPerformanceFrequency(addr_of_mut!((*m).freq));
    QueryPerformanceCounter(addr_of_mut!((*m).start));
    let audio: *const c_char = if !(*m).wave.is_null() {
        mvs!("on")
    } else if (*m).silent {
        mvs!("silent (MovieSilent)")
    } else {
        mvs!("off")
    };
    log!("movies: %s, %ux%u, %u frames at %.2f fps, audio %s", name, (*m).width, (*m).height, (*m).frames, (*m).fps, audio);
    let audio2: *const c_char = if !(*m).wave.is_null() {
        mvs!("on")
    } else if (*m).silent {
        mvs!("silent")
    } else {
        mvs!("off")
    };
    mt_line!("O %s %u %u %u %d %d %d %s", mt_base(name), (*m).width, (*m).height, (*m).frames,
        if afr.num > 0 { afr.num } else { 25 }, if afr.num > 0 { afr.den } else { 1 },
        if (*m).adec.is_null() { 0 } else { ctx_i32((*m).adec, codec_ctx::SAMPLE_RATE) }, audio2);
    m as *mut c_void
}

/// Decodes the next video frame, queueing the audio read on the way.
pub unsafe extern "system" fn rs_bink_do_frame(bink: *mut c_void) -> c_int {
    let m = bink as *mut BinkMovie;
    if !(*m).rs.is_null() {
        return rust_do_frame(m);
    }
    let f = ff();
    (*m).have_frame = false;
    loop {
        if (f.avcodec_receive_frame)((*m).vdec, (*m).frame) == 0 {
            (*m).have_frame = true;
            return 0;
        }
        if (f.av_read_frame)((*m).fmt, (*m).pkt) < 0 {
            (f.avcodec_send_packet)((*m).vdec, null()); // drain
            (*m).have_frame = (f.avcodec_receive_frame)((*m).vdec, (*m).frame) == 0;
            return 0;
        }
        if (*(*m).pkt).stream_index == (*m).vstream {
            (f.avcodec_send_packet)((*m).vdec, (*m).pkt);
        } else if !(*m).adec.is_null() && (*(*m).pkt).stream_index == (*m).astream {
            if (f.avcodec_send_packet)((*m).adec, (*m).pkt) == 0 {
                while (f.avcodec_receive_frame)((*m).adec, (*m).aframe) == 0 {
                    audio_queue(m);
                }
            }
        }
        (f.av_packet_unref)((*m).pkt);
    }
}

pub unsafe extern "system" fn rs_bink_copy_to_buffer(bink: *mut c_void, dest: *mut c_void, destpitch: c_int, _destheight: u32,
    destx: u32, desty: u32, flags: u32) -> c_int {
    let m = bink as *mut BinkMovie;
    if !(*m).rs.is_null() {
        return rust_copy(m, dest, destpitch, destx, desty, flags);
    }
    let f = ff();
    if !(*m).have_frame {
        mt_line!("S %u %u", (*m).frame_num, flags & 0xf);
        return 1; // nothing new: skipped
    }
    // The surface type is the flags' low bits: BINKSURFACE565 (0xa) as the game passes it, or BINKSURFACE24 (1, BGR
    // bytes) from the 64-bit build's movie bitmap; 24 bits also interpolates the chroma.
    let rgb24 = (flags & 0xf) == 1;
    let fr = (*m).frame;
    (*m).sws = (f.sws_getContext)((*fr).width, (*fr).height, (*fr).format, (*fr).width, (*fr).height,
        if rgb24 { AV_PIX_FMT_BGR24 } else { AV_PIX_FMT_RGB565LE },
        if rgb24 { SWS_BILINEAR | SWS_FULL_CHR_H_INT | SWS_ACCURATE_RND } else { SWS_POINT },
        null_mut(), null_mut(), null());
    if (*m).sws.is_null() {
        mt_line!("K %u %u", (*m).frame_num, flags & 0xf);
        return 1;
    }
    let bpp: usize = if rgb24 { 3 } else { 2 };
    let d0 = (dest as *mut u8)
        .wrapping_add((desty as usize).wrapping_mul(destpitch as isize as usize))
        .wrapping_add(destx as usize * bpp);
    let dst: [*mut u8; 4] = [d0, null_mut(), null_mut(), null_mut()];
    let dst_pitch: [c_int; 4] = [destpitch, 0, 0, 0];
    let rows = if fault() == 2 { (*fr).height - 1 } else { (*fr).height };
    (f.sws_scale)((*m).sws, (*fr).data.as_ptr() as *const *const u8, (*fr).linesize.as_ptr(), 0, rows, dst.as_ptr(), dst_pitch.as_ptr());
    (f.sws_freeContext)((*m).sws);
    (*m).sws = null_mut();
    if !MT_FILE.is_null() {
        let mut h = FNV0;
        for y in 0..(*fr).height.max(0) as usize {
            let row = d0.wrapping_add(y.wrapping_mul(destpitch as isize as usize));
            h = mt_hash(h, core::slice::from_raw_parts(row, (*fr).width as usize * bpp));
        }
        mt_line!("F %u %u %d %d %d %u %u %016llx", (*m).frame_num, flags & 0xf, (*fr).width, (*fr).height, destpitch, destx, desty, h);
    }
    0
}

pub unsafe extern "system" fn rs_bink_next_frame(bink: *mut c_void) {
    let m = bink as *mut BinkMovie;
    if (*m).frame_num < (*m).frames {
        (*m).frame_num += 1;
        if fault() == 3 && (*m).frame_num == 11 && (*m).frame_num < (*m).frames {
            (*m).frame_num += 1; // planted: frame 10 -> 12
        }
    }
}

/// Nonzero while the current frame's time has not come yet (the player then polls again).
pub unsafe extern "system" fn rs_bink_wait(bink: *mut c_void) -> c_int {
    let m = bink as *mut BinkMovie;
    let mut now = 0i64;
    QueryPerformanceCounter(&mut now);
    let t = (now - (*m).start) as f64 / (*m).freq as f64;
    let due = (*m).frame_num.wrapping_sub(1) as f64 / (*m).fps;
    if t < due {
        Sleep(1);
        return 1;
    }
    if t - due > (*m).max_late {
        (*m).max_late = t - due;
    }
    0
}

pub unsafe extern "system" fn rs_bink_close(bink: *mut c_void) {
    let m = bink as *mut BinkMovie;
    if m.is_null() {
        return;
    }
    if !(*m).rs.is_null() {
        return rust_close(m);
    }
    let f = ff();
    // Sync: the video time shown, the wall time, and the audio played so far (waveOut's position).
    let mut now = 0i64;
    QueryPerformanceCounter(&mut now);
    let mut pos = MMTIME { wType: TIME_SAMPLES, u: [0, 0] };
    let mut audio = -1.0f64;
    if !(*m).wave.is_null()
        && waveOutGetPosition((*m).wave, &mut pos, core::mem::size_of::<MMTIME>() as u32) == MMSYSERR_NOERROR
        && pos.wType == TIME_SAMPLES
    {
        audio = pos.u[0] as f64 / ctx_i32((*m).adec, codec_ctx::SAMPLE_RATE) as f64;
    }
    log!("movies: closed at frame %u of %u: video %.2f s, wall %.2f s, audio %.2f s; latest frame %.0f ms late, %d audio chunks dropped",
        (*m).frame_num, (*m).frames, (*m).frame_num.wrapping_sub(1) as f64 / (*m).fps,
        (now - (*m).start) as f64 / (*m).freq as f64, audio, (*m).max_late * 1000.0, (*m).dropped);
    mt_line!("C %u %u %d %d", (*m).frame_num, (*m).frames, (*m).blocks, (*m).dropped);
    if !(*m).wave.is_null() {
        waveOutReset((*m).wave);
        audio_reap(m);
        for i in 0..AUDIO_BUFFERS {
            let w = addr_of_mut!((*m).hdr[i]);
            if !(*w).lpData.is_null() {
                waveOutUnprepareHeader((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
                free((*w).lpData as *mut c_void);
            }
        }
        waveOutClose((*m).wave);
    }
    (f.swr_free)(addr_of_mut!((*m).swr));
    (f.av_frame_free)(addr_of_mut!((*m).frame));
    (f.av_frame_free)(addr_of_mut!((*m).aframe));
    (f.av_packet_free)(addr_of_mut!((*m).pkt));
    (f.avcodec_free_context)(addr_of_mut!((*m).vdec));
    (f.avcodec_free_context)(addr_of_mut!((*m).adec));
    (f.avformat_close_input)(addr_of_mut!((*m).fmt));
    free(m as *mut c_void);
}

// Bink's own DirectSound output: the audio above goes through waveOut instead.
pub unsafe extern "system" fn rs_bink_open_direct_sound(_param: u32) -> *mut c_void {
    null_mut()
}
pub unsafe extern "system" fn rs_bink_set_sound_system(_open: *mut c_void, _param: u32) -> c_int {
    1
}

// ---- [Debug] MovieDecoder=rust: the Rust Bink decoder (round 15, notes/bink_decoder.md) ----
// The same calls, the same trace and log lines; FFmpeg is not loaded. [Debug] RustBinkFault=1..3 plants a fault in the
// decoder (1 the IDCT's rounding, 2 the run blocks' scan, 3 the residue blocks' vertical motion).

use super::bink_audio::{self, Audio};
use super::bink_dec::{self, Header, Video};
use super::bink_rgb;

pub struct RustPart {
    file: *mut u8,
    len: usize,
    hd: Header,
    video: *mut Video,
    audio: *mut Audio,
    next: u32, // the next frame of the file to read
}

static mut DECODER: c_int = -1;

/// `[Debug] MovieDecoder`: `rust` = the Rust decoder; anything else (default `ffmpeg`) = FFmpeg.
unsafe fn decoder_rust() -> bool {
    if DECODER < 0 {
        let mut v = [0u8; 16];
        mv_ini_str(mvs!("Debug"), mvs!("MovieDecoder"), mvs!("ffmpeg"), v.as_mut_ptr() as *mut c_char, 16);
        DECODER = ((v[0] | 0x20) == b'r' && (v[1] | 0x20) == b'u' && (v[2] | 0x20) == b's' && (v[3] | 0x20) == b't' && v[4] == 0) as c_int;
        if DECODER != 0 {
            log!("movies: the Rust Bink decoder (MovieDecoder=rust)");
        }
    }
    DECODER != 0
}

unsafe fn bink_fault() -> c_int {
    let f = mv_ini_int(mvs!("Debug"), mvs!("RustBinkFault"), 0);
    if (1..=3).contains(&f) {
        f
    } else {
        0
    }
}

unsafe fn read_file(name: *const c_char) -> (*mut u8, usize) {
    let f = fopen(name, mvs!("rb"));
    if f.is_null() {
        return (null_mut(), 0);
    }
    let mut cap = 1usize << 20;
    let mut buf = malloc(cap) as *mut u8;
    let mut n = 0usize;
    while !buf.is_null() {
        let got = fread(buf.add(n) as *mut c_void, 1, cap - n, f);
        n += got;
        if n < cap {
            break;
        }
        cap *= 2;
        let nb = realloc(buf as *mut c_void, cap) as *mut u8;
        if nb.is_null() {
            free(buf as *mut c_void);
            buf = null_mut();
        } else {
            buf = nb;
        }
    }
    fclose(f);
    (buf, n)
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

unsafe fn rust_open(name: *const c_char) -> *mut c_void {
    let (file, len) = read_file(name);
    let hd = if file.is_null() { None } else { bink_dec::parse_header(core::slice::from_raw_parts(file, len)) };
    let Some(hd) = hd else {
        log!("movies: cannot open %s", name);
        mt_line!("E %s 2", mt_base(name));
        free(file as *mut c_void);
        return null_mut();
    };
    let m = calloc(1, core::mem::size_of::<BinkMovie>()) as *mut BinkMovie;
    let rp = calloc(1, core::mem::size_of::<RustPart>()) as *mut RustPart;
    let video = Video::new(hd.width as usize, hd.height as usize);
    if m.is_null() || rp.is_null() || video.is_null() {
        free(m as *mut c_void);
        free(rp as *mut c_void);
        Video::free(video);
        free(file as *mut c_void);
        return null_mut();
    }
    (*video).fault = bink_fault();
    if (*video).fault != 0 {
        log!("movies: planted fault %d (RustBinkFault)", (*video).fault);
    }
    let astreams = if hd.tracks > 0 { 1 } else { -1 };
    log!("movies: %u streams, video %d, audio %d", 1 + hd.tracks, 0, astreams);
    let g = gcd(hd.fps_num, hd.fps_den.max(1));
    let (num, den) = if hd.fps_num > 0 && hd.fps_den > 0 { ((hd.fps_num / g) as c_int, (hd.fps_den / g) as c_int) } else { (0, 1) };
    (*m).fps = if num > 0 { num as f64 / den as f64 } else { 25.0 };
    (*m).width = hd.width;
    (*m).height = hd.height;
    (*m).frames = hd.frames;
    (*m).frame_num = 1;
    let mut rate = 0;
    let mut audio: *mut Audio = null_mut();
    if hd.tracks > 0 {
        match Audio::new(hd.rate, hd.aflags & 0x2000 != 0, hd.aflags & 0x1000 != 0) {
            Some(a) => {
                audio = malloc(core::mem::size_of::<Audio>()) as *mut Audio;
                if !audio.is_null() {
                    core::ptr::write(audio, a);
                    rate = hd.rate as c_int;
                }
            }
            None => log!("movies: no audio decoder, no sound"),
        }
    }
    if !audio.is_null() {
        let wf = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM,
            nChannels: 2,
            nSamplesPerSec: rate as u32,
            nAvgBytesPerSec: (rate as u32).wrapping_mul(4),
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        if MT_SILENT {
            (*m).silent = true;
        } else {
            let wr = waveOutOpen(addr_of_mut!((*m).wave), WAVE_MAPPER, &wf, 0, 0, CALLBACK_NULL);
            if wr != MMSYSERR_NOERROR {
                log!("movies: waveOutOpen failed (%u) for %d Hz stereo, no sound", wr, rate);
                (*m).wave = null_mut();
            }
        }
    }
    *rp = RustPart { file, len, hd, video, audio, next: 0 };
    (*m).rs = rp;
    QueryPerformanceFrequency(addr_of_mut!((*m).freq));
    QueryPerformanceCounter(addr_of_mut!((*m).start));
    let a1: *const c_char = if !(*m).wave.is_null() { mvs!("on") } else if (*m).silent { mvs!("silent (MovieSilent)") } else { mvs!("off") };
    log!("movies: %s, %ux%u, %u frames at %.2f fps, audio %s", name, (*m).width, (*m).height, (*m).frames, (*m).fps, a1);
    let a2: *const c_char = if !(*m).wave.is_null() { mvs!("on") } else if (*m).silent { mvs!("silent") } else { mvs!("off") };
    mt_line!("O %s %u %u %u %d %d %d %s", mt_base(name), (*m).width, (*m).height, (*m).frames, if num > 0 { num } else { 25 },
        if num > 0 { den } else { 1 }, rate, a2);
    m as *mut c_void
}

/// One block of 16-bit stereo for waveOut (or the trace alone under MovieSilent), as audio_queue does after swr_convert.
unsafe fn queue_pcm(m: *mut BinkMovie, pcm: &[i16]) {
    let n = (pcm.len() / 2) as c_int;
    if (*m).wave.is_null() && !(*m).silent {
        return;
    }
    if (*m).silent {
        let out = malloc(n as usize * 4) as *mut u8;
        if out.is_null() {
            return;
        }
        core::ptr::copy_nonoverlapping(pcm.as_ptr() as *const u8, out, n as usize * 4);
        fault_swap(out, n);
        let b = (*m).blocks;
        (*m).blocks += 1;
        mt_line!("A %d %d %016llx", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 4)));
        free(out as *mut c_void);
        return;
    }
    audio_reap(m);
    let w = addr_of_mut!((*m).hdr[(*m).next_hdr as usize]);
    if !(*w).lpData.is_null() {
        (*m).dropped += 1;
        mt_line!("X %d", (*m).blocks);
        return;
    }
    let out = malloc(n as usize * 4) as *mut u8;
    if out.is_null() {
        return;
    }
    core::ptr::copy_nonoverlapping(pcm.as_ptr() as *const u8, out, n as usize * 4);
    fault_swap(out, n);
    let b = (*m).blocks;
    (*m).blocks += 1;
    mt_line!("A %d %d %016llx", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 4)));
    (*w).lpData = out;
    (*w).dwBufferLength = (n as u32).wrapping_mul(4);
    waveOutPrepareHeader((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
    waveOutWrite((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
    (*m).next_hdr = ((*m).next_hdr + 1) % AUDIO_BUFFERS as c_int;
}

/// The next frame of the file: its audio first (as av_read_frame gives it), then the picture.
unsafe fn rust_do_frame(m: *mut BinkMovie) -> c_int {
    let rp = (*m).rs;
    (*m).have_frame = false;
    let file = core::slice::from_raw_parts((*rp).file, (*rp).len);
    while (*rp).next < (*rp).hd.frames {
        let n = (*rp).next;
        (*rp).next += 1;
        let Some((au, vid)) = bink_dec::frame_parts(file, &(*rp).hd, n) else { return 0 };
        if !(*rp).audio.is_null() && au.len() >= 4 {
            let al = u32::from_le_bytes([au[0], au[1], au[2], au[3]]) as usize;
            if al > 0 && 4 + al <= au.len() {
                bink_audio::packet_frames(&mut *(*rp).audio, &au[4..4 + al], |blk| queue_pcm(m, blk));
            }
        }
        if (*(*rp).video).decode(vid).is_ok() {
            (*m).have_frame = true;
            return 0;
        }
    }
    0
}

unsafe fn rust_copy(m: *mut BinkMovie, dest: *mut c_void, destpitch: c_int, destx: u32, desty: u32, flags: u32) -> c_int {
    if !(*m).have_frame {
        mt_line!("S %u %u", (*m).frame_num, flags & 0xf);
        return 1;
    }
    let v = &*(*(*m).rs).video;
    let rgb24 = (flags & 0xf) == 1;
    let bpp: usize = if rgb24 { 3 } else { 2 };
    let d0 = (dest as *mut u8)
        .wrapping_add((desty as usize).wrapping_mul(destpitch as isize as usize))
        .wrapping_add(destx as usize * bpp);
    let (w, h) = (v.width, v.height);
    let rows = if fault() == 2 { h - 1 } else { h };
    let pl = [v.cur[0] as *const u8, v.cur[1] as *const u8, v.cur[2] as *const u8];
    let st = [v.stride(0), v.stride(1), v.stride(2)];
    if rgb24 {
        bink_rgb::to_bgr24(pl, st, w, h, d0, destpitch as isize, rows);
    } else {
        bink_rgb::to_565(pl, st, w, h, d0, destpitch as isize, rows);
    }
    if !MT_FILE.is_null() {
        let mut hsh = FNV0;
        for y in 0..h {
            let row = d0.wrapping_add(y.wrapping_mul(destpitch as isize as usize));
            hsh = mt_hash(hsh, core::slice::from_raw_parts(row, w * bpp));
        }
        mt_line!("F %u %u %d %d %d %u %u %016llx", (*m).frame_num, flags & 0xf, w as c_int, h as c_int, destpitch, destx, desty, hsh);
    }
    0
}

unsafe fn rust_close(m: *mut BinkMovie) {
    let rp = (*m).rs;
    let mut now = 0i64;
    QueryPerformanceCounter(&mut now);
    let mut pos = MMTIME { wType: TIME_SAMPLES, u: [0, 0] };
    let mut audio = -1.0f64;
    if !(*m).wave.is_null()
        && waveOutGetPosition((*m).wave, &mut pos, core::mem::size_of::<MMTIME>() as u32) == MMSYSERR_NOERROR
        && pos.wType == TIME_SAMPLES
    {
        audio = pos.u[0] as f64 / (*rp).hd.rate as f64;
    }
    log!("movies: closed at frame %u of %u: video %.2f s, wall %.2f s, audio %.2f s; latest frame %.0f ms late, %d audio chunks dropped",
        (*m).frame_num, (*m).frames, (*m).frame_num.wrapping_sub(1) as f64 / (*m).fps,
        (now - (*m).start) as f64 / (*m).freq as f64, audio, (*m).max_late * 1000.0, (*m).dropped);
    mt_line!("C %u %u %d %d", (*m).frame_num, (*m).frames, (*m).blocks, (*m).dropped);
    if !(*m).wave.is_null() {
        waveOutReset((*m).wave);
        audio_reap(m);
        for i in 0..AUDIO_BUFFERS {
            let w = addr_of_mut!((*m).hdr[i]);
            if !(*w).lpData.is_null() {
                waveOutUnprepareHeader((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
                free((*w).lpData as *mut c_void);
            }
        }
        waveOutClose((*m).wave);
    }
    Video::free((*rp).video);
    free((*rp).audio as *mut c_void);
    free((*rp).file as *mut c_void);
    free(rp as *mut c_void);
    free(m as *mut c_void);
}
