//! The eight Bink calls over the Rust Bink decoder (bink_dec.rs, bink_audio.rs, bink_rgb.rs; notes/bink_decoder.md): the default since
//! 2026-12-24 and the only one since round 16 (before, FFmpeg's DLLs; the C++ builds still use them, src/decomp/modern/bink.cpp). Video
//! becomes RGB565 or 24-bit BGR in BinkCopyToBuffer, paced by the clock in BinkWait; audio 16-bit stereo through waveOut.
//! Test-only: `[Debug] MovieTrace=1` (the trace file), `[Debug] MovieSilent=1` (no waveOut; the audio still converted and traced).
#![allow(clippy::missing_safety_doc, static_mut_refs)]

use super::sys::*;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of_mut, null, null_mut};

/// One log line: formatted by cfmt.rs (the C++'s modern_log formats with _vsnprintf: the same bytes).
macro_rules! log {
    ($fmt:literal $(, $a:expr)*) => {{
        let mut line = [0u8; 2048];
        sprintf!(line.as_mut_ptr() as *mut c_char, concat!($fmt, "\0").as_ptr() as *const c_char $(, $a)*);
        mv_log(line.as_ptr() as *const c_char);
    }};
}

// ---- [Debug] MovieTrace, MovieSilent and RustMovieFault ----
static mut MT_FILE: *mut File = null_mut();
static mut MT_TRIED: bool = false;
static mut MT_SILENT: bool = false;
const FNV0: u64 = 1469598103934665603;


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
    sprintf!(path.as_mut_ptr() as *mut c_char, mvs!("%s\\%s"), mv_dir(), name.as_ptr());
    path[MAX_PATH - 1] = 0;
    sprintf!(dir.as_mut_ptr() as *mut c_char, mvs!("%s\\agent"), mv_dir());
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
            let n = sprintf!(line.as_mut_ptr() as *mut c_char, concat!($fmt, "\n\0").as_ptr() as *const c_char $(, $a)*);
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
    rs: *mut RustPart, // the decoder's state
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

pub unsafe extern "system" fn rs_bink_next_frame(bink: *mut c_void) {
    let m = bink as *mut BinkMovie;
    if (*m).frame_num < (*m).frames {
        (*m).frame_num += 1;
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

// Bink's own DirectSound output: the audio above goes through waveOut instead.
pub unsafe extern "system" fn rs_bink_open_direct_sound(_param: u32) -> *mut c_void {
    null_mut()
}
pub unsafe extern "system" fn rs_bink_set_sound_system(_open: *mut c_void, _param: u32) -> c_int {
    1
}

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

pub unsafe extern "system" fn rs_bink_open(name: *const c_char, _flags: u32) -> *mut c_void {
    mt_read_keys();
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

/// One block of 16-bit stereo for waveOut (or the trace alone under MovieSilent).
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
    let b = (*m).blocks;
    (*m).blocks += 1;
    mt_line!("A %d %d %016llx", b, n, mt_hash(FNV0, core::slice::from_raw_parts(out, n as usize * 4)));
    (*w).lpData = out;
    (*w).dwBufferLength = (n as u32).wrapping_mul(4);
    waveOutPrepareHeader((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
    waveOutWrite((*m).wave, w, core::mem::size_of::<WAVEHDR>() as u32);
    (*m).next_hdr = ((*m).next_hdr + 1) % AUDIO_BUFFERS as c_int;
}

/// The next frame of the file: its audio first, then the picture.
pub unsafe extern "system" fn rs_bink_do_frame(bink: *mut c_void) -> c_int {
    let m = bink as *mut BinkMovie;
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

pub unsafe extern "system" fn rs_bink_copy_to_buffer(bink: *mut c_void, dest: *mut c_void, destpitch: c_int, _destheight: u32,
    destx: u32, desty: u32, flags: u32) -> c_int {
    let m = bink as *mut BinkMovie;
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
    let rows = h;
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

pub unsafe extern "system" fn rs_bink_close(bink: *mut c_void) {
    let m = bink as *mut BinkMovie;
    if m.is_null() {
        return;
    }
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
