//! Round 9 of the parallel Rust port (2026-12-17): the module `sndstream`, the sound streams of
//! vsdk/unnamed_sndstream_0x566560.cpp (Sum.exe 0x566560-0x56742b): the streamed sounds refilled by a multimedia
//! timer (`snd_stream_*`, `snd_timer_proc`), the MS-ADPCM converter through msacm32 (`acm_*`) and the RIFF wave
//! reader through mmio (`wav_*`). For `tools/link-build.mjs --rust` (RUST_SNDSTREAM) and `--rust-check`
//! (RUST_SNDSTREAM_CHECK). Notes: src/rust/notes/sndstream.md.
//!
//! Data stays C++'s: the unit's `.bss` (`snd_streams`, `snd_acm_out_buf`, `snd_stream_lock`, the `acm_*` driver
//! state) and the ds layer's `ds_buffers`, `ds_channels`, `ds_stream_src_buffer` (read here through `#[repr(C)]`
//! mirrors whose sizes and offsets the glue header asserts against the C++). Indices are not checked, as in the C++
//! (pointer arithmetic on the arrays: `ds_channels[-1]` reads what the C++ reads).
//!
//! The world calls (DirectSound buffer methods, winmm timers, mmio, ACM) go through the glue's `sndstream_w_*`
//! functions, which call helper_sound's shims (modern/ds_shims.cpp: the device log and the per-thread record /
//! replay of check mode). The critical section of `snd_stream_lock`, `LoadLibraryA` / `FreeLibrary` and `malloc` /
//! `free` go through the glue too (its own recorder in check mode). The CRT's `memcpy` / `memset` / `lstrcpy` /
//! `_stricmp` are written out here.
//!
//! The timer callback and the driver-enumeration callback passed to the OS are the public C names (the glue's
//! `snd_timer_proc` / `acm_driver_enum_callback`), read from the glue's `sndstream_cb_*` pointers, as the C++ passes
//! its public names.
#![allow(non_upper_case_globals, non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

// ---- Counters (the unit's 26 functions, in address order) ---------------------------------------------------------
pub const F_START_TIMER: usize = 0;
pub const F_TIMER_PROC: usize = 1;
pub const F_KILL_TIMER: usize = 2;
pub const F_GET_WRITABLE: usize = 3;
pub const F_FILL_ACM: usize = 4;
pub const F_FILL_PCM: usize = 5;
pub const F_FILL_SILENCE: usize = 6;
pub const F_STOP: usize = 7;
pub const F_REWIND: usize = 8;
pub const F_SERVICE: usize = 9;
pub const F_FIND_FREE: usize = 10;
pub const F_START: usize = 11;
pub const F_INIT: usize = 12;
pub const F_CLOSE_ALL: usize = 13;
pub const F_ENUM_CALLBACK: usize = 14;
pub const F_ACM_OPEN: usize = 15;
pub const F_ACM_CLOSE_STREAM: usize = 16;
pub const F_ACM_CONVERT: usize = 17;
pub const F_ACM_SIZE: usize = 18;
pub const F_ACM_SIZE_B: usize = 19;
pub const F_ACM_INIT: usize = 20;
pub const F_ACM_CLOSE: usize = 21;
pub const F_WAV_OPEN: usize = 22;
pub const F_WAV_DESCEND: usize = 23;
pub const F_WAV_READ: usize = 24;
pub const F_WAV_CLOSE: usize = 25;
pub const C_COUNT: usize = 26;
rs_counters!(rs_sndstream_counters, SndstreamCounters, C_COUNT);

// ---- Constants (mmsystem.h, mmreg.h, msacm.h) ------------------------------------------------------------------------
pub const SND_STREAM_USED: u32 = 0x1;
pub const SND_STREAM_LOOPING: u32 = 0x2;
pub const SND_STREAM_ENDED: u32 = 0x4;
pub const SND_MAX_STREAMS: usize = 16;
pub const SND_ACM_OUT_SIZE: usize = 0x2bf20;
pub const DS_STREAM_SRC_SIZE: usize = 44100 * 2 + 100;
pub const DS_MAX_BUFFERS: usize = 256;
pub const DS_MAX_CHANNELS: usize = 32;
pub const WAVE_FORMAT_PCM: u16 = 1;
pub const WAVE_FORMAT_ADPCM: u16 = 2;
pub const TIME_PERIODIC: u32 = 1;
pub const MMIO_ALLOCBUF: u32 = 0x10000;
pub const MMIO_FINDCHUNK: u32 = 0x10;
pub const MMIO_READ: u32 = 0;
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const FOURCC_RIFF: u32 = 0x4646_4952;
pub const FOURCC_WAVE: u32 = 0x4556_4157;
pub const FOURCC_FMT: u32 = 0x2074_6d66;
pub const FOURCC_DATA: u32 = 0x6174_6164;
pub const ACM_METRIC_DRIVER_PRIORITY: u32 = 101;
pub const ACMDRIVERDETAILS_SUPPORTF_DISABLED: u32 = 0x8000_0000;
pub const ACM_DRIVERENUMF_DISABLED: u32 = 0x8000_0000;
pub const ACM_STREAMOPENF_NONREALTIME: u32 = 0x4;
pub const ACM_STREAMSIZEF_SOURCE: u32 = 0x0;
pub const ACM_STREAMSIZEF_DESTINATION: u32 = 0x1;

// ---- Layouts (64-bit; mmsystem.h and msacm.h are pack(1), as windows-sys has them) -----------------------------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SndStreamSlot {
    pub buffer: i32,
    pub channel: i32,
    pub ring_size: u32,
    pub write_pos: u32,
    pub timer: u32,
    pub silence: u32,
    pub flags: u32,
}
const _: () = assert!(core::mem::size_of::<SndStreamSlot>() == 0x1c);

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct MmCkInfo {
    pub ckid: u32,
    pub cksize: u32,
    pub fcc_type: u32,
    pub data_offset: u32,
    pub flags: u32,
}
const _: () = assert!(core::mem::size_of::<MmCkInfo>() == 20);

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct WaveFormatEx {
    pub tag: u16,
    pub channels: u16,
    pub samples_per_sec: u32,
    pub avg_bytes_per_sec: u32,
    pub block_align: u16,
    pub bits_per_sample: u16,
    pub cb_size: u16,
}
const _: () = assert!(core::mem::size_of::<WaveFormatEx>() == 18);
pub const PCMWAVEFORMAT_SIZE: u32 = 16;

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct MmioInfo {
    pub flags: u32,
    pub fcc_io_proc: u32,
    pub io_proc: usize,
    pub error_ret: u32,
    pub htask: usize,
    pub cch_buffer: i32,
    pub pch_buffer: *mut u8,
    pub pch_next: *mut u8,
    pub pch_end_read: *mut u8,
    pub pch_end_write: *mut u8,
    pub buf_offset: i32,
    pub disk_offset: i32,
    pub info: [u32; 3],
    pub reserved1: u32,
    pub reserved2: u32,
    pub hmmio: usize,
}
const _: () = assert!(core::mem::size_of::<MmioInfo>() == 100);
const _: () = assert!(core::mem::offset_of!(MmioInfo, pch_next) == 40);
const _: () = assert!(core::mem::offset_of!(MmioInfo, pch_end_read) == 48);

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct AcmStreamHeader {
    pub cb_struct: u32,
    pub status: u32,
    pub user: usize,
    pub pb_src: *mut u8,
    pub cb_src_length: u32,
    pub cb_src_length_used: u32,
    pub src_user: usize,
    pub pb_dst: *mut u8,
    pub cb_dst_length: u32,
    pub cb_dst_length_used: u32,
    pub dst_user: usize,
    pub reserved_driver: [u32; 15],
}
const _: () = assert!(core::mem::size_of::<AcmStreamHeader>() == 124);
const _: () = assert!(core::mem::offset_of!(AcmStreamHeader, pb_dst) == 40);

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct AcmDriverDetails {
    pub cb_struct: u32,
    pub fcc_type: u32,
    pub fcc_comp: u32,
    pub mid: u16,
    pub pid: u16,
    pub vdw_acm: u32,
    pub vdw_driver: u32,
    pub support: u32,
    pub format_tags: u32,
    pub filter_tags: u32,
    pub hicon: usize,
    pub short_name: [u8; 32],
    pub long_name: [u8; 128],
    pub copyright: [u8; 80],
    pub licensing: [u8; 128],
    pub features: [u8; 512],
}
const _: () = assert!(core::mem::size_of::<AcmDriverDetails>() == 924);
const _: () = assert!(core::mem::offset_of!(AcmDriverDetails, short_name) == 44);
const _: () = assert!(core::mem::offset_of!(AcmDriverDetails, long_name) == 76);

/// `ds_buffer` (vsdk/snd/ds.h) as the 64-bit build lays it out (0x270 bytes): only the fields this unit reads.
#[repr(C)]
pub struct DsBuffer {
    pub name: [u8; 256],
    pub path: [u8; 256],
    pub offset: i32,
    pub hash: i32,
    pub group: i32,
    pub pdsb: *mut core::ffi::c_void,
    pub pds3db: *mut core::ffi::c_void,
    pub format: *mut WaveFormatEx,
    pub pcm_format: *mut WaveFormatEx,
    pub acm_stream: *mut core::ffi::c_void,
    pub hmmio: *mut core::ffi::c_void,
    pub data_ck: MmCkInfo,
    pub riff_ck: MmCkInfo,
    pub ref_count: i32,
}
const _: () = assert!(core::mem::size_of::<DsBuffer>() == 0x270);
const _: () = assert!(core::mem::offset_of!(DsBuffer, pdsb) == 0x210);
const _: () = assert!(core::mem::offset_of!(DsBuffer, format) == 0x220);
const _: () = assert!(core::mem::offset_of!(DsBuffer, pcm_format) == 0x228);
const _: () = assert!(core::mem::offset_of!(DsBuffer, acm_stream) == 0x230);
const _: () = assert!(core::mem::offset_of!(DsBuffer, hmmio) == 0x238);
const _: () = assert!(core::mem::offset_of!(DsBuffer, data_ck) == 0x240);
const _: () = assert!(core::mem::offset_of!(DsBuffer, riff_ck) == 0x254);

/// `ds_channel` (vsdk/snd/ds.h), 64-bit (0x38 bytes): only `pdsb` is read here.
#[repr(C)]
pub struct DsChannel {
    pub pdsb: *mut core::ffi::c_void,
    pub rest: [u8; 0x30],
}
const _: () = assert!(core::mem::size_of::<DsChannel>() == 0x38);

// ---- The CRT pieces, written out ------------------------------------------------------------------------------------

/// `_stricmp(a, b) == 0` in the C locale (ASCII case folding), over NUL-terminated byte strings.
pub fn stricmp_eq(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    loop {
        let x = a.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        let y = b.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

/// The ring position after `add` bytes (the C++'s `(pos + add) % size`, unsigned; a zero size faults in both).
#[inline]
pub fn ring_advance(pos: u32, add: u32, size: u32) -> u32 {
    pos.wrapping_add(add) % size
}

/// The bytes from the write position to the play cursor (`snd_stream_get_writable`'s arithmetic).
#[inline]
pub fn writable(write_pos: u32, play: u32, ring_size: u32) -> u32 {
    if write_pos <= play {
        play.wrapping_sub(write_pos)
    } else {
        ring_size.wrapping_sub(write_pos).wrapping_add(play)
    }
}

/// The PCM block align `(bits * channels) / 8` (int arithmetic of two promoted WORDs, never negative).
#[inline]
pub fn block_align(bits: u16, channels: u16) -> u16 {
    ((bits as i32 * channels as i32) / 8) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stricmp_cases() {
        assert!(stricmp_eq(b"MS-ADPCM\0", b"ms-adpcm\0"));
        assert!(stricmp_eq(b"MS-ADPCM\0", b"MS-ADPCM\0junk"));
        assert!(!stricmp_eq(b"MS-ADPCM\0", b"MS-ADPCM2\0"));
        assert!(!stricmp_eq(b"MS-ADPCM\0", b"????\0"));
        assert!(!stricmp_eq(b"MS-ADPCM\0", b"\0"));
    }
    #[test]
    fn ring_math() {
        assert_eq!(writable(10, 30, 100), 20);
        assert_eq!(writable(30, 30, 100), 0);
        assert_eq!(writable(90, 10, 100), 20);
        assert_eq!(ring_advance(90, 20, 100), 10);
        assert_eq!(ring_advance(u32::MAX, 2, 7), 1 % 7);
        assert_eq!(block_align(16, 2), 4);
        assert_eq!(block_align(8, 1), 1);
        assert_eq!(block_align(4, 1), 0);
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's world calls (not linked by cargo test).
#[cfg(not(test))]
mod game {
    use super::*;
    use core::ffi::{c_char, c_void};
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    pub type Handle = *mut c_void;
    pub type TimerProc = unsafe extern "system" fn(u32, u32, usize, usize, usize);
    pub type EnumProc = unsafe extern "system" fn(Handle, usize, u32) -> i32;

    extern "C" {
        // the unit's .bss (vsdk/unnamed_sndstream_0x566560.cpp)
        static mut snd_streams: [SndStreamSlot; SND_MAX_STREAMS];
        static mut snd_acm_out_buf: [u8; SND_ACM_OUT_SIZE];
        static mut snd_stream_lock: [u8; 40];
        static mut acm_driver_handle: Handle;
        static mut acm_dll: Handle;
        static mut acm_driver_id: Handle;
        static mut acm_initialized: u8;
        // the ds layer's (vsdk/unnamed_ds_0x55bf90.cpp)
        static mut ds_buffers: [DsBuffer; DS_MAX_BUFFERS];
        static mut ds_channels: [DsChannel; DS_MAX_CHANNELS];
        static mut ds_stream_src_buffer: [u8; DS_STREAM_SRC_SIZE];

        // the public callbacks the C++ passes (the glue's snd_timer_proc / acm_driver_enum_callback)
        static sndstream_cb_timer_proc: TimerProc;
        static sndstream_cb_enum: EnumProc;

        // the world calls (modern/rust_sndstream.cpp: helper_sound's shims, or the glue's own recorder)
        fn sndstream_w_dsb_get_current_position(b: Handle, play: *mut u32, write: *mut u32) -> i32;
        fn sndstream_w_dsb_lock(b: Handle, off: u32, bytes: u32, p1: *mut *mut u8, n1: *mut u32, p2: *mut *mut u8,
                                n2: *mut u32, flags: u32) -> i32;
        fn sndstream_w_dsb_unlock(b: Handle, p1: *mut u8, n1: u32, p2: *mut u8, n2: u32) -> i32;
        fn sndstream_w_dsb_stop(b: Handle) -> i32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_timeSetEvent")] fn sndstream_w_timeSetEvent(delay: u32, res: u32, proc_: TimerProc, user: usize, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_timeKillEvent")] fn sndstream_w_timeKillEvent(id: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_timeBeginPeriod")] fn sndstream_w_timeBeginPeriod(p: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_timeEndPeriod")] fn sndstream_w_timeEndPeriod(p: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioOpenA")] fn sndstream_w_mmioOpenA(path: *mut c_char, info: *mut MmioInfo, flags: u32) -> Handle;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioClose")] fn sndstream_w_mmioClose(h: Handle, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioSeek")] fn sndstream_w_mmioSeek(h: Handle, off: i32, origin: i32) -> i32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioRead")] fn sndstream_w_mmioRead(h: Handle, buf: *mut u8, n: i32) -> i32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioDescend")] fn sndstream_w_mmioDescend(h: Handle, ck: *mut MmCkInfo, parent: *const MmCkInfo, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioAscend")] fn sndstream_w_mmioAscend(h: Handle, ck: *mut MmCkInfo, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioGetInfo")] fn sndstream_w_mmioGetInfo(h: Handle, info: *mut MmioInfo, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioAdvance")] fn sndstream_w_mmioAdvance(h: Handle, info: *mut MmioInfo, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_mmioSetInfo")] fn sndstream_w_mmioSetInfo(h: Handle, info: *const MmioInfo, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmDriverDetailsA")] fn sndstream_w_acmDriverDetailsA(id: Handle, dd: *mut AcmDriverDetails, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmMetrics")] fn sndstream_w_acmMetrics(obj: Handle, metric: u32, out: *mut c_void) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmStreamOpen")] fn sndstream_w_acmStreamOpen(out: *mut Handle, had: Handle, src: *mut WaveFormatEx, dst: *mut WaveFormatEx,
                                     filter: *mut c_void, cb: usize, inst: usize, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmStreamClose")] fn sndstream_w_acmStreamClose(s: Handle, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmStreamPrepareHeader")] fn sndstream_w_acmStreamPrepareHeader(s: Handle, h: *mut AcmStreamHeader, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmStreamConvert")] fn sndstream_w_acmStreamConvert(s: Handle, h: *mut AcmStreamHeader, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmStreamUnprepareHeader")] fn sndstream_w_acmStreamUnprepareHeader(s: Handle, h: *mut AcmStreamHeader, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmStreamSize")] fn sndstream_w_acmStreamSize(s: Handle, n: u32, out: *mut u32, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmGetVersion")] fn sndstream_w_acmGetVersion() -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmDriverEnum")] fn sndstream_w_acmDriverEnum(cb: EnumProc, inst: usize, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmDriverOpen")] fn sndstream_w_acmDriverOpen(out: *mut Handle, id: Handle, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmDriverPriority")] fn sndstream_w_acmDriverPriority(id: Handle, prio: u32, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "ds_shim_acmDriverClose")] fn sndstream_w_acmDriverClose(had: Handle, flags: u32) -> u32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "EnterCriticalSection")] fn sndstream_w_EnterCriticalSection(cs: *mut u8);
        #[cfg_attr(feature = "retired_sndstream", link_name = "LeaveCriticalSection")] fn sndstream_w_LeaveCriticalSection(cs: *mut u8);
        #[cfg_attr(feature = "retired_sndstream", link_name = "InitializeCriticalSection")] fn sndstream_w_InitializeCriticalSection(cs: *mut u8);
        #[cfg_attr(feature = "retired_sndstream", link_name = "DeleteCriticalSection")] fn sndstream_w_DeleteCriticalSection(cs: *mut u8);
        #[cfg_attr(feature = "retired_sndstream", link_name = "LoadLibraryA")] fn sndstream_w_LoadLibraryA(name: *const c_char) -> Handle;
        #[cfg_attr(feature = "retired_sndstream", link_name = "FreeLibrary")] fn sndstream_w_FreeLibrary(h: Handle) -> i32;
        #[cfg_attr(feature = "retired_sndstream", link_name = "malloc")] fn sndstream_w_malloc(n: usize) -> *mut c_void;
        #[cfg_attr(feature = "retired_sndstream", link_name = "free")] fn sndstream_w_free(p: *mut c_void);
    }

    // ---- element access (no index check, as the C++'s array indexing) ----
    #[inline]
    unsafe fn slot(i: i32) -> *mut SndStreamSlot {
        (addr_of_mut!(snd_streams) as *mut SndStreamSlot).offset(i as isize)
    }
    #[inline]
    unsafe fn buf(i: i32) -> *mut DsBuffer {
        (addr_of_mut!(ds_buffers) as *mut DsBuffer).offset(i as isize)
    }
    #[inline]
    unsafe fn chan(i: i32) -> *mut DsChannel {
        (addr_of_mut!(ds_channels) as *mut DsChannel).offset(i as isize)
    }
    #[inline]
    unsafe fn lock_ptr() -> *mut u8 {
        addr_of_mut!(snd_stream_lock) as *mut u8
    }
    #[inline]
    unsafe fn src_buf() -> *mut u8 {
        addr_of_mut!(ds_stream_src_buffer) as *mut u8
    }
    #[inline]
    unsafe fn out_buf() -> *mut u8 {
        addr_of_mut!(snd_acm_out_buf) as *mut u8
    }

    // ---- 0x566560 snd_start_timer ----
    unsafe fn start_timer(delay: i32, stream: i32) -> u32 {
        count(F_START_TIMER);
        let cb = core::ptr::read(addr_of!(sndstream_cb_timer_proc));
        let res = (delay as u32).wrapping_add((rs_sndstream_plant_fault & PLANT_TIMER) as u32);
        sndstream_w_timeSetEvent(delay as u32, res, cb, stream as isize as usize, TIME_PERIODIC)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_start_timer(delay: i32, stream: i32) -> u32 {
        start_timer(delay, stream)
    }

    // ---- 0x566580 snd_timer_proc ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_timer_proc(_id: u32, _msg: u32, user: usize, _dw1: usize, _dw2: usize) {
        count(F_TIMER_PROC);
        sndstream_w_EnterCriticalSection(lock_ptr());
        service(user as i32);
        sndstream_w_LeaveCriticalSection(lock_ptr());
    }

    // ---- 0x5665b0 snd_stream_kill_timer ----
    unsafe fn kill_timer(s: *mut SndStreamSlot) {
        count(F_KILL_TIMER);
        if (*s).timer != 0 {
            sndstream_w_timeKillEvent((*s).timer);
            (*s).timer = 0;
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_kill_timer(s: *mut SndStreamSlot) {
        kill_timer(s)
    }

    // ---- 0x5665d0 snd_stream_get_writable ----
    unsafe fn get_writable(stream: i32) -> u32 {
        count(F_GET_WRITABLE);
        let s = slot(stream);
        let mut play: u32 = 0;
        let mut write: u32 = 0;
        if sndstream_w_dsb_get_current_position((*chan((*s).channel)).pdsb, &mut play, &mut write) < 0 {
            return 0;
        }
        writable((*s).write_pos, play, (*s).ring_size)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_get_writable(stream: i32) -> u32 {
        get_writable(stream)
    }

    // ---- 0x566630 snd_stream_fill_acm ----
    unsafe fn fill_acm(stream: i32, bytes: u32, written: *mut u32) -> i32 {
        count(F_FILL_ACM);
        let s = slot(stream);
        let b = buf((*s).buffer);
        let pdsb = (*chan((*s).channel)).pdsb;
        let mut got: u32 = 0;
        let mut p1: *mut u8 = null_mut();
        let mut p2: *mut u8 = null_mut();
        let mut n1: u32 = 0;
        let mut n2: u32 = 0;
        let mut dst_used: u32 = 0;
        let mut src_used: u32 = 0;
        let mut rc = 0;
        *written = 0;
        'body: {
            if sndstream_w_dsb_lock(pdsb, (*s).write_pos, bytes, &mut p1, &mut n1, &mut p2, &mut n2, 0) < 0 {
                rc = -1;
                break 'body;
            }
            let src_size = acm_size((*b).acm_stream, n1.wrapping_add(n2));
            if src_size <= 0 {
                rc = -1;
                break 'body;
            }
            if wav_read_impl((*b).hmmio, src_size as u32, src_buf(), addr_of_mut!((*b).data_ck), &mut got) != 0 {
                rc = -1;
                break 'body;
            }
            if got > 0 {
                if convert((*b).acm_stream, src_buf() as *mut c_void, got, out_buf() as *mut c_void, SND_ACM_OUT_SIZE as u32,
                           &mut dst_used, &mut src_used) == -1 {
                    rc = -1;
                    break 'body;
                }
                if src_used < got {
                    sndstream_w_mmioSeek((*b).hmmio, src_used.wrapping_sub(got) as i32, SEEK_CUR);
                }
                if dst_used > n1 {
                    core::ptr::copy_nonoverlapping(out_buf(), p1, n1 as usize);
                    core::ptr::copy_nonoverlapping(out_buf().add(n1 as usize), p2, dst_used.wrapping_sub(n1) as usize);
                } else {
                    core::ptr::copy_nonoverlapping(out_buf(), p1, dst_used as usize);
                }
                if rs_sndstream_plant_fault & PLANT_ACM != 0 && dst_used > 0 {
                    *p1 = (*p1).wrapping_add(1);
                }
                *written = (*written).wrapping_add(dst_used);
            } else {
                (*s).flags |= SND_STREAM_ENDED;
            }
            (*s).write_pos = ring_advance((*s).write_pos, *written, (*s).ring_size);
        }
        sndstream_w_dsb_unlock(pdsb, p1, n1, p2, n2);
        rc
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_fill_acm(stream: i32, bytes: u32, written: *mut u32) -> i32 {
        fill_acm(stream, bytes, written)
    }

    // ---- 0x566820 snd_stream_fill_pcm ----
    unsafe fn fill_pcm(stream: i32, bytes: u32, written: *mut u32) -> i32 {
        count(F_FILL_PCM);
        let s = slot(stream);
        *written = 0;
        let b = buf((*s).buffer);
        let pdsb = (*chan((*s).channel)).pdsb;
        let mut got: u32 = 0;
        let mut p1: *mut u8 = null_mut();
        let mut p2: *mut u8 = null_mut();
        let mut n1: u32 = 0;
        let mut n2: u32 = 0;
        let mut rc = 0;
        'body: {
            if sndstream_w_dsb_lock(pdsb, (*s).write_pos, bytes, &mut p1, &mut n1, &mut p2, &mut n2, 0) < 0 {
                rc = -1;
                break 'body;
            }
            if !p1.is_null() && wav_read_impl((*b).hmmio, n1, p1, addr_of_mut!((*b).data_ck), &mut got) != 0 {
                rc = -1;
                break 'body;
            }
            *written = (*written).wrapping_add(got);
            got = 0;
            if !p2.is_null() && wav_read_impl((*b).hmmio, n2, p2, addr_of_mut!((*b).data_ck), &mut got) != 0 {
                rc = -1;
                break 'body;
            }
            *written = (*written).wrapping_add(got);
            (*s).write_pos = ring_advance((*s).write_pos, *written, (*s).ring_size);
            if *written < bytes {
                (*s).flags |= SND_STREAM_ENDED;
            }
        }
        sndstream_w_dsb_unlock(pdsb, p1, n1, p2, n2);
        rc
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_fill_pcm(stream: i32, bytes: u32, written: *mut u32) -> i32 {
        fill_pcm(stream, bytes, written)
    }

    // ---- 0x566970 snd_stream_fill_silence ----
    unsafe fn fill_silence(stream: i32, bytes: u32) -> i32 {
        count(F_FILL_SILENCE);
        let s = slot(stream);
        let mut p1: *mut u8 = null_mut();
        let mut p2: *mut u8 = null_mut();
        let mut n1: u32 = 0;
        let mut n2: u32 = 0;
        let mut fill: u8 = 0x80;
        if (*(*buf((*s).buffer)).pcm_format).bits_per_sample == 16 {
            fill = 0;
        }
        if sndstream_w_dsb_lock((*chan((*s).channel)).pdsb, (*s).write_pos, bytes, &mut p1, &mut n1, &mut p2, &mut n2, 0) < 0 {
            return -1;
        }
        let mut extra: u32 = 0;
        core::ptr::write_bytes(p1, fill, n1 as usize);
        if !p2.is_null() {
            core::ptr::write_bytes(p2, fill, n2 as usize);
            extra = n2;
        }
        (*s).write_pos = ring_advance((*s).write_pos, n1.wrapping_add(extra), (*s).ring_size);
        sndstream_w_dsb_unlock((*chan((*s).channel)).pdsb, p1, n1, p2, n2);
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_fill_silence(stream: i32, bytes: u32) -> i32 {
        fill_silence(stream, bytes)
    }

    // ---- 0x566ab0 snd_stream_stop ----
    unsafe fn stop(stream: i32) {
        count(F_STOP);
        let s = slot(stream);
        if (*s).channel >= 0 {
            let pdsb = (*chan((*s).channel)).pdsb;
            if !pdsb.is_null() {
                sndstream_w_dsb_stop(pdsb);
            }
            (*s).channel = -1;
        }
        kill_timer(s);
        (*s).flags = 0;
        (*s).buffer = -1;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_stop(stream: i32) {
        stop(stream)
    }

    // ---- 0x566b10 snd_stream_rewind ----
    unsafe fn rewind(stream: i32) -> i32 {
        count(F_REWIND);
        let b = buf((*slot(stream)).buffer);
        if descend_data(addr_of_mut!((*b).hmmio), addr_of_mut!((*b).data_ck), addr_of_mut!((*b).riff_ck)) != 0 {
            return -1;
        }
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_rewind(stream: i32) -> i32 {
        rewind(stream)
    }

    // ---- 0x566b60 snd_stream_service ----
    unsafe fn service(stream: i32) {
        count(F_SERVICE);
        let s = slot(stream);
        let mut written: u32 = 0;
        if (*s).flags & SND_STREAM_USED == 0 {
            return;
        }
        let mut n = get_writable(stream);
        if n == 0 {
            return;
        }
        if (*(*buf((*s).buffer)).format).tag == WAVE_FORMAT_ADPCM {
            fill_acm(stream, n, &mut written);
        } else {
            fill_pcm(stream, n, &mut written);
        }
        if (*s).flags & SND_STREAM_ENDED == 0 {
            return;
        }
        n = n.wrapping_sub(written);
        (*s).flags &= !SND_STREAM_ENDED;
        if (*s).flags & SND_STREAM_LOOPING != 0 {
            rewind(stream);
        }
        (*s).silence = (*s).silence.wrapping_add(n);
        if fill_silence(stream, n) != 0 {
            return;
        }
        if (*s).flags & SND_STREAM_LOOPING != 0 {
            return;
        }
        if (*s).silence >= (*s).ring_size.wrapping_mul(4) {
            (*s).silence = 0;
            stop(stream);
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_service(stream: i32) {
        service(stream)
    }

    // ---- 0x566c30 snd_stream_find_free ----
    unsafe fn find_free() -> i32 {
        count(F_FIND_FREE);
        let mut i = 0i32;
        while (i as usize) < SND_MAX_STREAMS {
            if (*slot(i)).flags & SND_STREAM_USED == 0 {
                break;
            }
            i += 1;
        }
        if i as usize >= SND_MAX_STREAMS {
            return -1;
        }
        i
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_find_free() -> i32 {
        find_free()
    }

    // ---- 0x566c60 snd_stream_start ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_start(buffer: i32, channel: i32, looping: bool) -> i32 {
        count(F_START);
        let i = find_free();
        if i < 0 {
            return -1;
        }
        let s = slot(i);
        (*s).flags = SND_STREAM_USED;
        (*s).buffer = buffer;
        (*s).channel = channel;
        (*s).write_pos = 0;
        (*s).ring_size = (*(*buf(buffer)).pcm_format).avg_bytes_per_sec.wrapping_mul(2);
        if looping {
            (*s).flags |= SND_STREAM_LOOPING;
        }
        (*s).timer = start_timer(250, i);
        if (*s).timer == 0 {
            (*s).flags = 0;
            return -1;
        }
        i
    }

    // ---- 0x566cf0 snd_stream_init ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_init() {
        count(F_INIT);
        sndstream_w_InitializeCriticalSection(lock_ptr());
        sndstream_w_timeBeginPeriod(1);
        for i in 0..SND_MAX_STREAMS as i32 {
            let s = slot(i);
            (*s).timer = 0;
            (*s).silence = 0;
            (*s).write_pos = 0;
            (*s).channel = -1;
            (*s).buffer = -1;
        }
    }

    // ---- 0x566d30 snd_stream_close_all ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_snd_stream_close_all() {
        count(F_CLOSE_ALL);
        for i in 0..SND_MAX_STREAMS as i32 {
            if (*slot(i)).flags & SND_STREAM_USED != 0 {
                stop(i);
            }
        }
        sndstream_w_timeEndPeriod(1);
        sndstream_w_DeleteCriticalSection(lock_ptr());
    }

    // ---- 0x566d70 acm_driver_enum_callback ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_driver_enum_callback(id: Handle, _instance: usize, support: u32) -> i32 {
        count(F_ENUM_CALLBACK);
        let mut dd: AcmDriverDetails = core::mem::zeroed();
        dd.cb_struct = core::mem::size_of::<AcmDriverDetails>() as u32;
        if sndstream_w_acmDriverDetailsA(id, &mut dd, 0) != 0 {
            dd.short_name[..5].copy_from_slice(b"????\0");
            dd.long_name[..5].copy_from_slice(b"????\0");
        }
        let mut priority: u32 = u32::MAX;
        sndstream_w_acmMetrics(id, ACM_METRIC_DRIVER_PRIORITY, &mut priority as *mut u32 as *mut c_void);
        let name = dd.short_name;
        if stricmp_eq(b"MS-ADPCM\0", &name) {
            acm_driver_id = if support & ACMDRIVERDETAILS_SUPPORTF_DISABLED != 0 { null_mut() } else { id };
            return 0;
        }
        1
    }

    // ---- 0x566e20 acm_stream_open ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_stream_open(src: *mut WaveFormatEx, dst: *mut WaveFormatEx, out: *mut Handle,
                                                          bits: i32) -> i32 {
        count(F_ACM_OPEN);
        if acm_initialized == 0 && acm_init_impl() != 0 {
            return -1;
        }
        let rate = (*src).samples_per_sec;
        (*dst).bits_per_sample = bits as u16;
        (*dst).channels = (*src).channels;
        (*dst).block_align = block_align(bits as u16, (*dst).channels);
        (*dst).avg_bytes_per_sec = ((*dst).block_align as u32).wrapping_mul(rate);
        (*dst).tag = WAVE_FORMAT_PCM;
        (*dst).samples_per_sec = rate;
        (*dst).cb_size = 0;
        if sndstream_w_acmStreamOpen(out, acm_driver_handle, src, dst, null_mut(), 0, 0, ACM_STREAMOPENF_NONREALTIME) != 0 {
            -1
        } else {
            0
        }
    }

    // ---- 0x566eb0 acm_stream_close ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_stream_close(s: Handle) -> i32 {
        count(F_ACM_CLOSE_STREAM);
        if sndstream_w_acmStreamClose(s, 0) != 0 {
            -1
        } else {
            0
        }
    }

    // ---- 0x566ed0 acm_convert ----
    unsafe fn convert(s: Handle, src: *mut c_void, src_len: u32, dst: *mut c_void, dst_len: u32, dst_used: *mut u32,
                      src_used: *mut u32) -> i32 {
        count(F_ACM_CONVERT);
        if acm_initialized == 0 {
            return -1;
        }
        let mut h: AcmStreamHeader = core::mem::zeroed();
        h.pb_src = src as *mut u8;
        h.cb_src_length = src_len;
        h.cb_struct = core::mem::size_of::<AcmStreamHeader>() as u32;
        h.pb_dst = dst as *mut u8;
        h.cb_dst_length = dst_len;
        if sndstream_w_acmStreamPrepareHeader(s, &mut h, 0) != 0 {
            return -1;
        }
        if sndstream_w_acmStreamConvert(s, &mut h, 0) != 0 {
            return -1;
        }
        *dst_used = h.cb_dst_length_used;
        *src_used = h.cb_src_length_used;
        if sndstream_w_acmStreamUnprepareHeader(s, &mut h, 0) != 0 {
            -1
        } else {
            0
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_convert(s: Handle, src: *mut c_void, src_len: u32, dst: *mut c_void, dst_len: u32,
                                                      dst_used: *mut u32, src_used: *mut u32) -> i32 {
        convert(s, src, src_len, dst, dst_len, dst_used, src_used)
    }

    // ---- 0x566f80 acm_stream_size ----
    unsafe fn acm_size(s: Handle, dst_bytes: u32) -> i32 {
        count(F_ACM_SIZE);
        let mut n: u32 = 0;
        if sndstream_w_acmStreamSize(s, dst_bytes, &mut n, ACM_STREAMSIZEF_DESTINATION) != 0 {
            return -1;
        }
        n as i32
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_stream_size(s: Handle, dst_bytes: u32) -> i32 {
        acm_size(s, dst_bytes)
    }

    // ---- 0x566fb0 acm_stream_size_b ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_stream_size_b(s: Handle, src_bytes: u32) -> i32 {
        count(F_ACM_SIZE_B);
        let mut n: u32 = 0;
        if sndstream_w_acmStreamSize(s, src_bytes, &mut n, ACM_STREAMSIZEF_SOURCE) != 0 {
            return -1;
        }
        n as i32
    }

    // ---- 0x566fe0 acm_init ----
    unsafe fn acm_init_impl() -> i32 {
        count(F_ACM_INIT);
        if acm_initialized != 0 {
            return 0;
        }
        acm_dll = sndstream_w_LoadLibraryA(b"msacm32.dll\0".as_ptr() as *const c_char);
        if acm_dll.is_null() {
            return -1;
        }
        sndstream_w_FreeLibrary(acm_dll);
        if (sndstream_w_acmGetVersion() as i32) < 0x0332_0000 {
            return -1;
        }
        let cb = core::ptr::read(addr_of!(sndstream_cb_enum));
        if sndstream_w_acmDriverEnum(cb, 0, ACM_DRIVERENUMF_DISABLED) != 0 {
            return -1;
        }
        if acm_driver_id.is_null() {
            return -1;
        }
        if sndstream_w_acmDriverOpen(addr_of_mut!(acm_driver_handle), acm_driver_id, 0) != 0 {
            return -1;
        }
        if sndstream_w_acmDriverPriority(acm_driver_id, 0, 0) != 0 {
            return -1;
        }
        acm_initialized = 1;
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_init() -> i32 {
        acm_init_impl()
    }

    // ---- 0x567080 acm_close ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_acm_close() {
        count(F_ACM_CLOSE);
        if acm_initialized != 0 {
            sndstream_w_acmDriverClose(acm_driver_handle, 0);
            acm_initialized = 0;
        }
    }

    // ---- 0x5670a0 wav_open ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_wav_open(path: *const c_char, offset: i32, out: *mut Handle,
                                                   fmt: *mut *mut WaveFormatEx, pcm: *mut *mut WaveFormatEx,
                                                   riff: *mut MmCkInfo) -> i32 {
        count(F_WAV_OPEN);
        let mut ck: MmCkInfo = core::mem::zeroed();
        let mut pcmwf = [0u8; 16];
        let mut extra: u16 = 0;
        let mut rc = 0;
        *pcm = null_mut();
        let mut h = sndstream_w_mmioOpenA(path as *mut c_char, null_mut(), MMIO_ALLOCBUF);
        'ok: {
            'fail: {
                if h.is_null() {
                    break 'fail;
                }
                if offset != 0 {
                    sndstream_w_mmioSeek(h, offset, SEEK_SET);
                }
                if sndstream_w_mmioDescend(h, riff, core::ptr::null(), 0) != 0 {
                    break 'fail;
                }
                if (*riff).ckid != FOURCC_RIFF || (*riff).fcc_type != FOURCC_WAVE {
                    break 'fail;
                }
                ck.ckid = FOURCC_FMT;
                if sndstream_w_mmioDescend(h, &mut ck, riff, MMIO_FINDCHUNK) != 0 {
                    break 'fail;
                }
                if ck.cksize < PCMWAVEFORMAT_SIZE {
                    break 'fail;
                }
                if sndstream_w_mmioRead(h, pcmwf.as_mut_ptr(), 16) != 16 {
                    break 'fail;
                }
                let tag = u16::from_le_bytes([pcmwf[0], pcmwf[1]]);
                if tag == WAVE_FORMAT_PCM {
                    extra = 0;
                } else if sndstream_w_mmioRead(h, &mut extra as *mut u16 as *mut u8, 2) != 2 {
                    break 'fail;
                }
                *pcm = sndstream_w_malloc(18 + extra as usize) as *mut WaveFormatEx;
                if (*pcm).is_null() {
                    break 'fail;
                }
                *fmt = sndstream_w_malloc(18 + extra as usize) as *mut WaveFormatEx;
                if (*fmt).is_null() {
                    break 'fail;
                }
                core::ptr::copy_nonoverlapping(pcmwf.as_ptr(), *fmt as *mut u8, 16);
                (**fmt).cb_size = extra;
                if extra != 0 && sndstream_w_mmioRead(h, (*fmt as *mut u8).add(18), extra as i32) != extra as i32 {
                    break 'fail;
                }
                match (**fmt).tag {
                    WAVE_FORMAT_PCM => (**pcm).bits_per_sample = (**fmt).bits_per_sample,
                    WAVE_FORMAT_ADPCM => (**pcm).bits_per_sample = 16,
                    _ => break 'fail,
                }
                let p = *pcm;
                (*p).tag = WAVE_FORMAT_PCM;
                (*p).channels = (**fmt).channels;
                (*p).samples_per_sec = (**fmt).samples_per_sec;
                (*p).cb_size = 0;
                (*p).block_align = block_align((*p).bits_per_sample, (*p).channels);
                (*p).avg_bytes_per_sec = ((*p).block_align as u32).wrapping_mul((*p).samples_per_sec);
                if sndstream_w_mmioAscend(h, &mut ck, 0) != 0 {
                    break 'fail;
                }
                break 'ok;
            }
            rc = -1;
            if !(*pcm).is_null() {
                sndstream_w_free(*pcm as *mut c_void);
                *pcm = null_mut();
            }
            if !(*fmt).is_null() {
                sndstream_w_free(*fmt as *mut c_void);
                *fmt = null_mut();
            }
            if !h.is_null() {
                sndstream_w_mmioClose(h, 0);
                h = null_mut();
            }
        }
        *out = h;
        rc
    }

    // ---- 0x567300 wav_descend_data ----
    unsafe fn descend_data(h: *mut Handle, data: *mut MmCkInfo, riff: *mut MmCkInfo) -> i32 {
        count(F_WAV_DESCEND);
        if sndstream_w_mmioSeek(*h, (*riff).data_offset.wrapping_add(4) as i32, SEEK_SET) == -1 {
            return -1;
        }
        (*data).ckid = FOURCC_DATA;
        if sndstream_w_mmioDescend(*h, data, riff, MMIO_FINDCHUNK) != 0 {
            -1
        } else {
            0
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_wav_descend_data(h: *mut Handle, data: *mut MmCkInfo, riff: *mut MmCkInfo) -> i32 {
        descend_data(h, data, riff)
    }

    // ---- 0x567350 wav_read ----
    unsafe fn wav_read_impl(h: Handle, bytes: u32, dest: *mut u8, ck: *mut MmCkInfo, read: *mut u32) -> i32 {
        count(F_WAV_READ);
        let mut info: MmioInfo = core::mem::zeroed();
        let mut bytes = bytes;
        let mut i: u32 = 0;
        'fail: {
            if sndstream_w_mmioGetInfo(h, &mut info, 0) != 0 {
                break 'fail;
            }
            if bytes > (*ck).cksize {
                bytes = (*ck).cksize;
            }
            (*ck).cksize = (*ck).cksize.wrapping_sub(bytes);
            while i < bytes {
                if info.pch_next == info.pch_end_read {
                    if sndstream_w_mmioAdvance(h, &mut info, MMIO_READ) != 0 {
                        break 'fail;
                    }
                    if info.pch_next == info.pch_end_read {
                        break 'fail;
                    }
                }
                let p = info.pch_next;
                *dest.add(i as usize) = *p;
                info.pch_next = p.add(1);
                i += 1;
            }
            if sndstream_w_mmioSetInfo(h, &info, 0) != 0 {
                break 'fail;
            }
            *read = i;
            return 0;
        }
        *read = 0;
        -1
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_wav_read(h: Handle, bytes: u32, dest: *mut u8, ck: *mut MmCkInfo, read: *mut u32) -> i32 {
        wav_read_impl(h, bytes, dest, ck, read)
    }

    // ---- 0x567410 wav_close ----
    #[no_mangle]
    pub unsafe extern "C" fn rs_sndstream_wav_close(h: *mut Handle) {
        count(F_WAV_CLOSE);
        if !(*h).is_null() {
            sndstream_w_mmioClose(*h, 0);
            *h = null_mut();
        }
    }

    // The planted faults of the acceptance runs (set by the glue, never in a normal build):
    // - PLANT_TIMER (`--define SNDSTREAM_PLANT_FAULT`): snd_start_timer asks for a resolution one millisecond coarser
    //   (a main-thread call, so DsTrace's timeSetEvent line differs at the same place in every run);
    // - PLANT_ACM (`--define SNDSTREAM_PLANT_FAULT_ACM`): the first byte of every converted ACM chunk copied to the ring
    //   is off by one (snd_stream_fill_acm on the timer thread: a different Unlock hash, but on lines whose sizes follow
    //   real time).
    pub const PLANT_TIMER: i32 = 1;
    pub const PLANT_ACM: i32 = 2;
    #[no_mangle]
    pub static mut rs_sndstream_plant_fault: i32 = 0;
}
