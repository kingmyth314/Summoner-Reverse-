//! Round 9 of the parallel Rust port (2026-12-17): the module ds_layer, the DirectSound layer under the sound library,
//! as the 64-bit experimental build compiles it (the FIXED_BUILD branches C1 NoSoundGuard and C2 PrimarySoundBuffer
//! included): vsdk/unnamed_ds_0x55bf90.cpp (the buffers loaded from wave files, the 32 channels, the streamed plays,
//! the fades, the EAX helper buffer) and vsdk/unnamed_ds3d_0x55ddb0.cpp (the 3D listener and buffer updates).
//!
//! The data stays the C++'s (the units' .bss: `ds_buffers`, `ds_channels`, the volume table, the device pointers; the
//! layouts are asserted here and in engine/rust/ds_layer_rust.h). The device is reached through helper_sound's shims
//! (`ds_shim_*`, modern/ds_shims.cpp: proxy objects whose methods log to DsTrace and record or replay in check mode);
//! every call out of the two units into another module or the CRT's heap goes through the glue's `ds_layer_w_*`
//! (modern/rust_ds_layer.cpp), which records the C++'s calls and replays them to this Rust in check mode, so no sound
//! plays twice and no buffer is created twice. Floats follow `-ffp-eval-method=double`: products and quotients in f64,
//! rounded to f32 at stores, arguments and returns. Notes: src/rust/notes/ds_layer.md.
// Out of cargo test: the module is all C globals and shims, which the test binary does not link (the difftest is its test).
#![cfg(not(test))]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(clippy::missing_safety_doc)]

use crate::glue::cvtt;
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- Counters (the glue's report) ------------------------------------------------------------------------------------
pub const F_IS_3D_BUFFER: usize = 0;
pub const F_DUPLICATE_BUFFER: usize = 1;
pub const F_EAX_INIT: usize = 2;
pub const F_INIT: usize = 3;
pub const F_INIT_BUFFERS: usize = 4;
pub const F_INIT_CHANNELS: usize = 5;
pub const F_CHANNEL_INIT: usize = 6;
pub const F_INIT_VOLUME_TABLE: usize = 7;
pub const F_CLOSE: usize = 8;
pub const F_CLOSE_CHANNELS: usize = 9;
pub const F_CHANNEL_RELEASE: usize = 10;
pub const F_CLOSE_BUFFERS: usize = 11;
pub const F_SOUND_RELEASE: usize = 12;
pub const F_LOAD_BUFFER: usize = 13;
pub const F_LOAD_BUFFER_DATA: usize = 14;
pub const F_CREATE_BUFFER: usize = 15;
pub const F_FILL_BUFFER: usize = 16;
pub const F_GET_3D_INTERFACE: usize = 17;
pub const F_LOAD_BUFFER_ACM: usize = 18;
pub const F_WAV_OPEN: usize = 19;
pub const F_FIND_FREE_BUFFER: usize = 20;
pub const F_FIND_BUFFER: usize = 21;
pub const F_UNLOAD_BUFFER: usize = 22;
pub const F_PLAY_3D: usize = 23;
pub const F_VOLUME_TO_ATTENUATION: usize = 24;
pub const F_FIND_FREE_CHANNEL: usize = 25;
pub const F_PLAY: usize = 26;
pub const F_PLAY_STREAMED: usize = 27;
pub const F_STREAM_OPEN: usize = 28;
pub const F_STREAM_READ_CHUNK: usize = 29;
pub const F_STOP: usize = 30;
pub const F_STOP_FADE: usize = 31;
pub const F_DO_FRAME: usize = 32;
pub const F_CHANNEL_UPDATE_FADE: usize = 33;
pub const F_CHANNEL_IS_PLAYING: usize = 34;
pub const F_PAUSE_ALL: usize = 35;
pub const F_CHANNEL_UNPAUSE: usize = 36;
pub const F_UNPAUSE_ALL: usize = 37;
pub const F_STOP_ALL: usize = 38;
pub const F_SET_VOLUME: usize = 39;
pub const F_SET_PAN: usize = 40;
pub const F_SET_FREQUENCY: usize = 41;
pub const F_IS_PLAYING: usize = 42;
pub const F_GET_FORMAT: usize = 43;
pub const F_GET_FREQUENCY: usize = 44;
pub const F_GET_CHANNEL: usize = 45;
pub const F_GET_NUM_PLAYING: usize = 46;
pub const F_GET_PRIMARY_BUFFER: usize = 47;
pub const F_GET_EAX_PROPERTY_SET: usize = 48;
pub const F_ERROR_STRING: usize = 49;
pub const F_IS_DS3D_ENABLED: usize = 50;
pub const F_IS_EAX_ENABLED: usize = 51;
pub const F_DISABLE_EAX: usize = 52;
pub const F_SET_GROUP_VOLUME: usize = 53;
pub const F_ESTIMATE_DURATION: usize = 54;
pub const F_SET_EAX_ENVIRONMENT: usize = 55;
pub const F_DS3D_UPDATE_BUFFER: usize = 56;
pub const F_DS3D_UPDATE_LISTENER: usize = 57;
pub const F_DS3D_CLOSE: usize = 58;
pub const F_DS3D_RELEASE_LISTENER: usize = 59;
pub const F_DS3D_INIT: usize = 60;
pub const F_DS3D_INIT_LISTENER: usize = 61;
pub const F_COUNT: usize = 62;
/// Event: ds_set_frequency with no channel for the signature (the C++ reads ds_channels[-1]; the Rust does the same).
pub const E_SETFREQ_NO_CHANNEL: usize = 62;
pub const C_COUNT: usize = 63;
rs_counters!(rs_ds_layer_counters, DsLayerCounters, C_COUNT);


// ---- The C++'s records (layouts asserted; engine/rust/ds_layer_rust.h asserts the same offsets) -------------------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mmckinfo {
    pub ckid: u32,
    pub cksize: u32,
    pub fcc_type: u32,
    pub data_offset: u32,
    pub flags: u32,
}
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct WaveFormatEx {
    pub format_tag: u16,
    pub channels: u16,
    pub samples_per_sec: u32,
    pub avg_bytes_per_sec: u32,
    pub block_align: u16,
    pub bits_per_sample: u16,
    pub cb_size: u16,
}
#[repr(C)]
pub struct DsBuffer {
    pub name: [u8; 256],
    pub path: [u8; 256],
    pub offset: i32,
    pub hash: i32,
    pub group: i32,
    pub pdsb: *mut c_void,
    pub pds3db: *mut c_void,
    pub format: *mut WaveFormatEx,
    pub pcm_format: *mut WaveFormatEx,
    pub acm_stream: *mut c_void,
    pub hmmio: *mut c_void,
    pub data_ck: Mmckinfo,
    pub riff_ck: Mmckinfo,
    pub ref_count: i32,
}
#[repr(C)]
pub struct DsChannel {
    pub pdsb: *mut c_void,
    pub pds3db: *mut c_void,
    pub buffer: i32,
    pub stream: i32,
    pub signature: i32,
    pub volume: f32,
    pub group: i32,
    pub unk1c: i32,
    pub fade_step: f32,
    pub fade_timer: i32, // RealtimeTimer { int value; }
    pub flags: u32,
}
#[repr(C)]
pub struct SndStreamSlot {
    pub buffer: i32,
    pub channel: i32,
    pub ring_size: u32,
    pub write_pos: u32,
    pub timer: u32,
    pub silence: u32,
    pub flags: u32,
}
#[repr(C)]
pub struct DsBufferDesc {
    pub size: u32,
    pub flags: u32,
    pub buffer_bytes: u32,
    pub reserved: u32,
    pub wfx: *mut WaveFormatEx,
    pub guid_3d_algorithm: [u32; 4],
}
#[repr(C)]
pub struct DsbCaps {
    pub size: u32,
    pub flags: u32,
    pub buffer_bytes: u32,
    pub unlock_transfer_rate: u32,
    pub play_cpu_overhead: u32,
}
#[repr(C)]
pub struct Guid {
    pub d: [u32; 4],
}
#[repr(C)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
pub struct Matrix {
    pub rvec: Vector3,
    pub uvec: Vector3,
    pub fvec: Vector3,
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(core::mem::size_of::<Mmckinfo>() == 20);
    assert!(core::mem::size_of::<WaveFormatEx>() == 18);
    assert!(core::mem::size_of::<DsBuffer>() == 624);
    assert!(core::mem::offset_of!(DsBuffer, offset) == 512);
    assert!(core::mem::offset_of!(DsBuffer, pdsb) == 528);
    assert!(core::mem::offset_of!(DsBuffer, hmmio) == 568);
    assert!(core::mem::offset_of!(DsBuffer, data_ck) == 576);
    assert!(core::mem::offset_of!(DsBuffer, riff_ck) == 596);
    assert!(core::mem::offset_of!(DsBuffer, ref_count) == 616);
    assert!(core::mem::size_of::<DsChannel>() == 56);
    assert!(core::mem::offset_of!(DsChannel, buffer) == 16);
    assert!(core::mem::offset_of!(DsChannel, fade_timer) == 44);
    assert!(core::mem::offset_of!(DsChannel, flags) == 48);
    assert!(core::mem::size_of::<SndStreamSlot>() == 28);
    assert!(core::mem::size_of::<DsBufferDesc>() == 40);
    assert!(core::mem::size_of::<DsbCaps>() == 20);
    assert!(core::mem::size_of::<Matrix>() == 36);
};

pub const DS_MAX_BUFFERS: i32 = 256;
pub const DS_MAX_CHANNELS: i32 = 32;
pub const SND_MAX_STREAMS: i32 = 16;
pub const DS_STREAM_SRC_SIZE: usize = 44100 * 2 + 100;

const DSSCL_EXCLUSIVE: u32 = 3;
const DSBCAPS_PRIMARYBUFFER: u32 = 0x1;
const DSBCAPS_STATIC: u32 = 0x2;
const DSBCAPS_LOCSOFTWARE: u32 = 0x8;
const DSBCAPS_CTRL3D: u32 = 0x10;
const DSBCAPS_CTRLPAN: u32 = 0x40;
const DSBCAPS_CTRLVOLUME: u32 = 0x80;
const DSBCAPS_MUTE3DATMAXDISTANCE: u32 = 0x20000;
const DSBPLAY_LOOPING: u32 = 1;
const DSBSTATUS_PLAYING: u32 = 1;
const DS3DMODE_NORMAL: u32 = 0;
const DS3DMODE_DISABLE: u32 = 2;
const DS3D_IMMEDIATE: u32 = 0;
const DS3D_DEFERRED: u32 = 1;
const WAVE_FORMAT_PCM: u16 = 1;
const WAVE_FORMAT_ADPCM: u16 = 2;
const KSPROPERTY_SUPPORT_GET: u32 = 1;
const KSPROPERTY_SUPPORT_SET: u32 = 2;
const SEEK_CUR: i32 = 1;

const DS_CHANNEL_LOOPING: u32 = 0x1;
const DS_CHANNEL_PAUSED: u32 = 0x2;
const DS_CHANNEL_STREAMED: u32 = 0x4;
const DS_CHANNEL_FADING: u32 = 0x8;
const SND_STREAM_USED: u32 = 0x1;

type Hr = i32;

extern "C" {
    // the units' data (C++ globals at namespace scope: not mangled)
    static mut ds_buffers: [DsBuffer; 256];
    static mut ds_channels: [DsChannel; 32];
    static mut ds_volume_table: [i32; 101];
    static mut ds_eax_enabled: u8;
    static mut ds_com_initialized: u8;
    static mut ds_primary_buffer: *mut c_void;
    static mut ds_direct_sound: *mut c_void;
    static mut ds_stream_src_buffer: [u8; DS_STREAM_SRC_SIZE];
    static mut ds3d_enabled: u8;
    static mut ds_eax_property_set: *mut c_void;
    static mut ds_eax_buffer: *mut c_void;
    static mut ds_eax_buffer3d: *mut c_void;
    static mut ds_initialized: u8;
    static mut ds_next_signature: i32;
    static mut ds3d_listener: *mut c_void;
    static mut ds3d_initialized: u8;
    static DSPROPSETID_EAX_ReverbProperties: Guid;
    // sndstream's data (read only)
    static snd_streams: [SndStreamSlot; 16];
    // dxguid (C names)
    static IID_IKsPropertySet: Guid;
    static IID_IDirectSound3DBuffer: Guid;
    static IID_IDirectSound3DListener: Guid;

    // the device: helper_sound's shims (modern/ds_shims.cpp); objects are the shims' proxies
    fn ds_shim_DirectSoundCreate(guid: *const Guid, out: *mut *mut c_void, outer: *mut c_void) -> Hr;
    fn ds_shim_EAXDirectSoundCreate(guid: *const Guid, out: *mut *mut c_void, outer: *mut c_void) -> Hr;
    fn ds_shim_CoUninitialize();
    fn ds_shim_mmioSeek(h: *mut c_void, off: i32, origin: i32) -> i32;
    fn ds_shim_ds_create_sound_buffer(s: *mut c_void, desc: *const DsBufferDesc, out: *mut *mut c_void, outer: *mut c_void) -> Hr;
    fn ds_shim_ds_duplicate_sound_buffer(s: *mut c_void, src: *mut c_void, out: *mut *mut c_void) -> Hr;
    fn ds_shim_ds_set_cooperative_level(s: *mut c_void, hwnd: *mut c_void, level: u32) -> Hr;
    fn ds_shim_dsb_get_caps(s: *mut c_void, caps: *mut DsbCaps) -> Hr;
    fn ds_shim_dsb_get_frequency(s: *mut c_void, f: *mut u32) -> Hr;
    fn ds_shim_dsb_get_status(s: *mut c_void, st: *mut u32) -> Hr;
    fn ds_shim_dsb_lock(s: *mut c_void, off: u32, bytes: u32, p1: *mut *mut c_void, n1: *mut u32, p2: *mut *mut c_void,
                        n2: *mut u32, flags: u32) -> Hr;
    fn ds_shim_dsb_unlock(s: *mut c_void, p1: *mut c_void, n1: u32, p2: *mut c_void, n2: u32) -> Hr;
    fn ds_shim_dsb_play(s: *mut c_void, r1: u32, prio: u32, flags: u32) -> Hr;
    fn ds_shim_dsb_stop(s: *mut c_void) -> Hr;
    fn ds_shim_dsb_set_format(s: *mut c_void, wfx: *const WaveFormatEx) -> Hr;
    fn ds_shim_dsb_set_volume(s: *mut c_void, v: i32) -> Hr;
    fn ds_shim_dsb_set_pan(s: *mut c_void, p: i32) -> Hr;
    fn ds_shim_dsb_set_frequency(s: *mut c_void, f: u32) -> Hr;
    fn ds_shim_ds3db_set_position(s: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> Hr;
    fn ds_shim_ds3db_set_velocity(s: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> Hr;
    fn ds_shim_ds3db_set_min_distance(s: *mut c_void, d: f32, apply: u32) -> Hr;
    fn ds_shim_ds3db_set_max_distance(s: *mut c_void, d: f32, apply: u32) -> Hr;
    fn ds_shim_ds3db_set_mode(s: *mut c_void, mode: u32, apply: u32) -> Hr;
    fn ds_shim_ds3dl_set_position(s: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> Hr;
    fn ds_shim_ds3dl_set_velocity(s: *mut c_void, x: f32, y: f32, z: f32, apply: u32) -> Hr;
    fn ds_shim_ds3dl_set_orientation(s: *mut c_void, fx: f32, fy: f32, fz: f32, tx: f32, ty: f32, tz: f32, apply: u32) -> Hr;
    fn ds_shim_ds3dl_set_rolloff_factor(s: *mut c_void, f: f32, apply: u32) -> Hr;
    fn ds_shim_ds3dl_set_doppler_factor(s: *mut c_void, f: f32, apply: u32) -> Hr;
    fn ds_shim_ds3dl_commit_deferred_settings(s: *mut c_void) -> Hr;
    fn ds_shim_ksps_set(s: *mut c_void, set: *const Guid, id: u32, inst: *mut c_void, inst_len: u32, data: *mut c_void,
                        len: u32) -> Hr;
    fn ds_shim_ksps_query_support(s: *mut c_void, set: *const Guid, id: u32, support: *mut u32) -> Hr;
    fn ds_shim_query_interface(s: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> Hr;
    fn ds_shim_release(s: *mut c_void) -> u32;

    // the world outside the two units (modern/rust_ds_layer.cpp: recorded / replayed in check mode)
    fn ds_layer_w_load_dsound() -> *mut c_void;
    #[link_name = "FreeLibrary"] fn ds_layer_w_free_library(h: *mut c_void);
    #[link_name = "malloc"] fn ds_layer_w_malloc(n: usize) -> *mut c_void;
    #[link_name = "free"] fn ds_layer_w_free(p: *mut c_void);
    #[link_name = "rs_sndstream_wav_open"] fn ds_layer_w_wav_open(path: *const u8, offset: i32, out: *mut *mut c_void, fmt: *mut *mut WaveFormatEx,
                           pcm: *mut *mut WaveFormatEx, riff: *mut Mmckinfo) -> i32;
    #[link_name = "rs_sndstream_wav_descend_data"] fn ds_layer_w_wav_descend_data(h: *mut *mut c_void, data: *mut Mmckinfo, riff: *mut Mmckinfo) -> i32;
    #[link_name = "rs_sndstream_wav_read"] fn ds_layer_w_wav_read(h: *mut c_void, bytes: u32, dest: *mut u8, ck: *mut Mmckinfo, read: *mut u32) -> i32;
    #[link_name = "rs_sndstream_wav_close"] fn ds_layer_w_wav_close(h: *mut *mut c_void);
    #[link_name = "rs_sndstream_acm_stream_open"] fn ds_layer_w_acm_stream_open(src: *mut WaveFormatEx, dst: *mut WaveFormatEx, out: *mut *mut c_void, bits: i32) -> i32;
    #[link_name = "rs_sndstream_acm_stream_close"] fn ds_layer_w_acm_stream_close(s: *mut c_void) -> i32;
    #[link_name = "rs_sndstream_acm_stream_size"] fn ds_layer_w_acm_stream_size(s: *mut c_void, dst_bytes: u32) -> i32;
    #[link_name = "rs_sndstream_acm_stream_size_b"] fn ds_layer_w_acm_stream_size_b(s: *mut c_void, src_bytes: u32) -> i32;
    #[link_name = "rs_sndstream_acm_convert"] fn ds_layer_w_acm_convert(s: *mut c_void, src: *mut c_void, src_len: u32, dst: *mut c_void, dst_len: u32,
                              dst_used: *mut u32, src_used: *mut u32) -> i32;
    #[link_name = "rs_sndstream_acm_close"] fn ds_layer_w_acm_close();
    #[link_name = "rs_sndstream_snd_stream_init"] fn ds_layer_w_snd_stream_init();
    #[link_name = "rs_sndstream_snd_stream_close_all"] fn ds_layer_w_snd_stream_close_all();
    #[link_name = "rs_sndstream_snd_stream_stop"] fn ds_layer_w_snd_stream_stop(stream: i32);
    #[link_name = "rs_sndstream_snd_stream_start"] fn ds_layer_w_snd_stream_start(buffer: i32, channel: i32, looping: bool) -> i32;
    #[link_name = "rs_sound_lib_eax_init"] fn ds_layer_w_eax_init() -> i32;
    #[link_name = "rs_sound_lib_eax_close"] fn ds_layer_w_eax_close();
    #[link_name = "rs_sound_lib_eax_buffer_init"] fn ds_layer_w_eax_buffer_init(buffer: *mut c_void);
    #[link_name = "rs_sound_lib_eax_set_environment_by_name"] fn ds_layer_w_eax_set_environment_by_name(name: *const c_char) -> i32;
    // not world calls (the same on both sides): the stream lock, the real-time timer, the CRT's math and compare
    fn ds_layer_lock();
    fn ds_layer_unlock();
    #[link_name = "rs_mem_time_rt_SetTimeout"] fn ds_layer_rt_set_timeout(t: *mut i32, ms: i32);
    fn log(x: f64) -> f64;
    fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
}
#[inline(always)]
unsafe fn ds_layer_rt_elapsed(t: *mut i32) -> bool { crate::mem_time::rs_mem_time_rt_elapsed(t.cast_const()) }

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
unsafe fn buf(i: i32) -> *mut DsBuffer {
    (addr_of_mut!(ds_buffers) as *mut DsBuffer).wrapping_offset(i as isize)
}
#[inline(always)]
unsafe fn chan(i: i32) -> *mut DsChannel {
    (addr_of_mut!(ds_channels) as *mut DsChannel).wrapping_offset(i as isize)
}
#[inline(always)]
unsafe fn strcpy(d: *mut u8, s: *const u8) {
    let mut i = 0isize;
    loop {
        let c = *s.offset(i);
        *d.offset(i) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
}
/// The Release retry loop: up to ten tries while Release reports an error (the ULONG read as an HRESULT).
#[inline(always)]
unsafe fn release_retry(p: *mut c_void) {
    let mut tries = 1;
    loop {
        let hr = ds_shim_release(p) as i32;
        if hr >= 0 {
            break;
        }
        rs_ds_layer_ds_error_string(hr);
        let t = tries;
        tries += 1;
        if t >= 10 {
            break;
        }
    }
}
#[inline(always)]
unsafe fn next_signature(c: *mut DsChannel) -> i32 {
    (*c).signature = ds_next_signature;
    ds_next_signature = ds_next_signature.wrapping_add(1);
    if ds_next_signature < 0 {
        ds_next_signature = 0;
    }
    (*c).signature
}
#[inline(always)]
unsafe fn buffer_flags() -> u32 {
    if ds3d_enabled == 1 {
        0x200d2
    } else {
        0xca
    }
}

// ---- vsdk/unnamed_ds_0x55bf90.cpp ------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_is_3d_buffer(b: *mut c_void) -> bool {
    count(F_IS_3D_BUFFER);
    let mut caps: DsbCaps = core::mem::zeroed();
    caps.size = core::mem::size_of::<DsbCaps>() as u32;
    if ds_shim_dsb_get_caps(b, &mut caps) >= 0 {
        return caps.flags & DSBCAPS_CTRL3D != 0;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_duplicate_buffer(src: *mut c_void, channel: i32) -> i32 {
    count(F_DUPLICATE_BUFFER);
    let c = chan(channel);
    let hr = ds_shim_ds_duplicate_sound_buffer(ds_direct_sound, src, addr_of_mut!((*c).pdsb));
    if hr < 0 {
        rs_ds_layer_ds_error_string(hr);
        (*c).pdsb = null_mut();
        (*c).pds3db = null_mut();
        return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_eax_init() -> i32 {
    count(F_EAX_INIT);
    let mut wfx: WaveFormatEx = core::mem::zeroed();
    let mut desc: DsBufferDesc = core::mem::zeroed();
    wfx.format_tag = WAVE_FORMAT_PCM;
    wfx.channels = 1;
    wfx.samples_per_sec = 22050;
    wfx.bits_per_sample = 16;
    wfx.cb_size = 0;
    wfx.block_align = 2;
    wfx.avg_bytes_per_sec = 44100;
    desc.wfx = addr_of_mut!(wfx);
    desc.size = core::mem::size_of::<DsBufferDesc>() as u32;
    desc.flags = DSBCAPS_MUTE3DATMAXDISTANCE | DSBCAPS_CTRLVOLUME | DSBCAPS_CTRLPAN | DSBCAPS_CTRL3D | DSBCAPS_STATIC;
    desc.buffer_bytes = 32;
    if ds_shim_ds_create_sound_buffer(ds_direct_sound, &desc, addr_of_mut!(ds_eax_buffer), null_mut()) < 0 {
        ds_eax_property_set = null_mut();
        return -1;
    }
    if ds_shim_query_interface(ds_eax_buffer, addr_of!(IID_IDirectSound3DBuffer), addr_of_mut!(ds_eax_buffer3d)) < 0 {
        ds_eax_buffer3d = null_mut();
        return -1;
    }
    let hr = ds_shim_query_interface(ds_eax_buffer3d, addr_of!(IID_IKsPropertySet), addr_of_mut!(ds_eax_property_set));
    if hr >= 0 && !ds_eax_property_set.is_null() {
        return 0;
    }
    rs_ds_layer_ds_error_string(hr);
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_init(hwnd: *mut c_void, rate: i32, bits: i32, channels: i32, use_ds3d: bool,
                                             use_eax: bool, dsinit: bool) -> i32 {
    count(F_INIT);
    if ds_initialized == 1 {
        return 0;
    }
    ds_com_initialized = 0;
    let dll = ds_layer_w_load_dsound();
    if dll.is_null() {
        return -1;
    }
    ds_layer_w_free_library(dll);
    ds3d_enabled = use_ds3d as u8;
    ds_eax_enabled = use_eax as u8;
    if use_eax {
        ds3d_enabled = 1;
    }
    let hr = if !dsinit {
        ds_shim_EAXDirectSoundCreate(core::ptr::null(), addr_of_mut!(ds_direct_sound), null_mut())
    } else {
        ds_shim_DirectSoundCreate(core::ptr::null(), addr_of_mut!(ds_direct_sound), null_mut())
    };
    if hr < 0 {
        rs_ds_layer_ds_error_string(hr);
        return -1;
    }
    let hr = ds_shim_ds_set_cooperative_level(ds_direct_sound, hwnd, DSSCL_EXCLUSIVE);
    if hr < 0 {
        ds_direct_sound = null_mut();
        rs_ds_layer_ds_error_string(hr);
        return -1;
    }
    let mut desc: DsBufferDesc = core::mem::zeroed();
    desc.size = core::mem::size_of::<DsBufferDesc>() as u32;
    desc.flags = if ds3d_enabled == 1 { DSBCAPS_PRIMARYBUFFER | DSBCAPS_CTRL3D } else { DSBCAPS_PRIMARYBUFFER };
    if ds_shim_ds_create_sound_buffer(ds_direct_sound, &desc, addr_of_mut!(ds_primary_buffer), null_mut()) < 0 {
        // FIXED_BUILD: C2 PrimarySoundBuffer (retry without 3D on the same object; else release it, no sound)
        let mut created = false;
        if ds3d_enabled == 1 {
            desc.flags = DSBCAPS_PRIMARYBUFFER;
            ds3d_enabled = 0;
            ds_eax_enabled = 0;
            created = ds_shim_ds_create_sound_buffer(ds_direct_sound, &desc, addr_of_mut!(ds_primary_buffer), null_mut()) >= 0;
        }
        if !created {
            ds_shim_release(ds_direct_sound);
            ds_direct_sound = null_mut();
            return -1;
        }
    }
    let mut wfx: WaveFormatEx = core::mem::zeroed();
    wfx.format_tag = WAVE_FORMAT_PCM;
    wfx.channels = channels as u16;
    wfx.samples_per_sec = rate as u32;
    wfx.bits_per_sample = bits as u16;
    // (WORD)(wBitsPerSample / 8 * nChannels): int arithmetic on the promoted WORDs
    wfx.block_align = ((wfx.bits_per_sample as i32 / 8) * wfx.channels as i32) as u16;
    wfx.avg_bytes_per_sec = wfx.samples_per_sec.wrapping_mul(wfx.block_align as u32);
    wfx.cb_size = 0;
    ds_shim_dsb_set_format(ds_primary_buffer, &wfx);
    rs_ds_layer_ds_init_buffers();
    rs_ds_layer_ds_init_channels();
    ds_layer_w_snd_stream_init();
    if ds3d_enabled == 1 {
        rs_ds_layer_ds_eax_init();
        if rs_ds_layer_ds3d_init(true) != 0 {
            ds3d_enabled = 0;
            ds_eax_enabled = 0;
        }
    }
    if ds_eax_enabled == 1 {
        ds_layer_w_eax_init();
    }
    rs_ds_layer_ds_init_volume_table();
    ds_initialized = 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_init_buffers() {
    count(F_INIT_BUFFERS);
    for i in 0..DS_MAX_BUFFERS {
        let b = buf(i);
        (*b).pdsb = null_mut();
        (*b).pds3db = null_mut();
        (*b).pcm_format = null_mut();
        (*b).hmmio = null_mut();
        (*b).name[0] = 0;
        (*b).path[0] = 0;
        (*b).hash = -1;
        (*b).ref_count = 0;
        (*b).offset = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_init_channels() {
    count(F_INIT_CHANNELS);
    for i in 0..DS_MAX_CHANNELS {
        rs_ds_layer_ds_channel_init(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_channel_init(channel: i32) {
    count(F_CHANNEL_INIT);
    let c = chan(channel);
    (*c).pdsb = null_mut();
    (*c).pds3db = null_mut();
    (*c).stream = -1;
    (*c).buffer = -1;
    (*c).signature = -1;
    (*c).flags = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_init_volume_table() {
    count(F_INIT_VOLUME_TABLE);
    let t = addr_of_mut!(ds_volume_table) as *mut i32;
    *t = -10000;
    for i in 1..=100i32 {
        // (int)(log(i * 0.01f) / log(2.0) * 1000.0): the product in double, the CRT's log
        *t.offset(i as isize) = cvtt(log(i as f64 * w(0.01f32)) / log(2.0) * 1000.0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_close() {
    count(F_CLOSE);
    if ds_initialized == 0 {
        return;
    }
    rs_ds_layer_ds_close_channels();
    rs_ds_layer_ds_close_buffers();
    ds_layer_w_snd_stream_close_all();
    ds_layer_w_eax_close();
    rs_ds_layer_ds3d_close();
    if !ds_eax_property_set.is_null() {
        ds_shim_release(ds_eax_property_set);
        ds_eax_property_set = null_mut();
    }
    if !ds_eax_buffer.is_null() {
        ds_shim_release(ds_eax_buffer);
        ds_eax_buffer = null_mut();
    }
    if !ds_eax_buffer3d.is_null() {
        ds_shim_release(ds_eax_buffer3d);
        ds_eax_buffer3d = null_mut();
    }
    if !ds_primary_buffer.is_null() {
        ds_shim_release(ds_primary_buffer);
        ds_primary_buffer = null_mut();
    }
    if !ds_direct_sound.is_null() {
        ds_shim_release(ds_direct_sound);
        ds_direct_sound = null_mut();
    }
    ds_layer_w_acm_close();
    if ds_com_initialized == 1 {
        ds_shim_CoUninitialize();
    }
    ds_initialized = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_close_channels() {
    count(F_CLOSE_CHANNELS);
    for i in 0..DS_MAX_CHANNELS {
        rs_ds_layer_ds_channel_release(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_channel_release(channel: i32) {
    count(F_CHANNEL_RELEASE);
    let c = chan(channel);
    if (*c).flags & DS_CHANNEL_FADING != 0 {
        return;
    }
    // FIXED_BUILD: C1 NoSoundGuard (the stream only once ds_init finished)
    if ds_initialized != 0 && (*c).stream >= 0 {
        ds_layer_lock();
        ds_layer_w_snd_stream_stop((*c).stream);
        ds_layer_unlock();
    }
    if !(*c).pdsb.is_null() {
        let hr = ds_shim_dsb_stop((*c).pdsb);
        if hr < 0 {
            rs_ds_layer_ds_error_string(hr);
        }
        if !(*c).pds3db.is_null() {
            release_retry((*c).pds3db);
        }
        release_retry((*c).pdsb);
    }
    rs_ds_layer_ds_channel_init(channel);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_close_buffers() {
    count(F_CLOSE_BUFFERS);
    for i in 0..DS_MAX_BUFFERS {
        rs_ds_layer_ds_sound_release(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_sound_release(buffer: i32) {
    count(F_SOUND_RELEASE);
    if buffer < 0 {
        return;
    }
    let b = buf(buffer);
    let streams = addr_of!(snd_streams) as *const SndStreamSlot;
    for i in 0..SND_MAX_STREAMS {
        let s = streams.offset(i as isize);
        if (*s).flags & SND_STREAM_USED != 0 && (*s).buffer == buffer {
            ds_layer_lock();
            ds_layer_w_snd_stream_stop(i);
            ds_layer_unlock();
        }
    }
    if !(*b).pcm_format.is_null() {
        ds_layer_w_free((*b).pcm_format as *mut c_void);
        (*b).pcm_format = null_mut();
    }
    if !(*b).format.is_null() {
        ds_layer_w_free((*b).format as *mut c_void);
        (*b).format = null_mut();
    }
    if !(*b).hmmio.is_null() {
        ds_layer_w_wav_close(addr_of_mut!((*b).hmmio));
    }
    if !(*b).pdsb.is_null() {
        let hr = ds_shim_dsb_stop((*b).pdsb);
        if hr < 0 {
            rs_ds_layer_ds_error_string(hr);
        }
        if !(*b).pds3db.is_null() {
            release_retry((*b).pds3db);
            (*b).pds3db = null_mut();
        }
        if !(*b).pdsb.is_null() {
            release_retry((*b).pdsb);
            (*b).pdsb = null_mut();
        }
    }
    (*b).name[0] = 0;
    (*b).path[0] = 0;
    (*b).hash = -1;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_load_buffer(name: *const c_char, path: *const c_char, offset: i32, group: i32,
                                                    streamed: bool) -> i32 {
    count(F_LOAD_BUFFER);
    let i = rs_ds_layer_ds_find_buffer(name);
    if i >= 0 && (*buf(i)).hash != -1 {
        (*buf(i)).ref_count = (*buf(i)).ref_count.wrapping_add(1);
        return i;
    }
    if i == -1 {
        return -1;
    }
    let b = buf(i);
    strcpy((*b).name.as_mut_ptr(), name as *const u8);
    strcpy((*b).path.as_mut_ptr(), path as *const u8);
    (*b).offset = offset;
    (*b).group = group;
    if rs_ds_layer_ds_load_buffer_data(i, streamed) == -1 {
        (*b).name[0] = 0;
        (*b).path[0] = 0;
        return -1;
    }
    (*b).hash = rs_ds_layer_ds_find_free_buffer(name);
    (*b).ref_count = (*b).ref_count.wrapping_add(1);
    i
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_load_buffer_data(buffer: i32, streamed: bool) -> i32 {
    count(F_LOAD_BUFFER_DATA);
    if rs_ds_layer_ds_wav_open(buffer) != 0 {
        return -1;
    }
    if streamed {
        return 0;
    }
    let b = buf(buffer);
    let r = match (*(*b).format).format_tag {
        WAVE_FORMAT_ADPCM => {
            if rs_ds_layer_ds_load_buffer_acm(buffer) != 0 {
                -1
            } else {
                0
            }
        }
        WAVE_FORMAT_PCM => {
            if rs_ds_layer_ds_create_buffer(buffer) == 0 {
                0
            } else {
                -1
            }
        }
        _ => -1,
    };
    ds_layer_w_wav_close(addr_of_mut!((*b).hmmio));
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_create_buffer(buffer: i32) -> i32 {
    count(F_CREATE_BUFFER);
    let b = buf(buffer);
    let mut desc: DsBufferDesc = core::mem::zeroed();
    let mut r = 0;
    desc.size = core::mem::size_of::<DsBufferDesc>() as u32;
    desc.flags = buffer_flags();
    desc.buffer_bytes = (*b).data_ck.cksize;
    desc.wfx = (*b).pcm_format;
    if ds_shim_ds_create_sound_buffer(ds_direct_sound, &desc, addr_of_mut!((*b).pdsb), null_mut()) < 0
        || (*b).pdsb.is_null()
        || rs_ds_layer_ds_fill_buffer((*b).hmmio, addr_of_mut!((*b).data_ck), (*b).pdsb, (*b).data_ck.cksize) != 0
    {
        r = -1;
    }
    if ds3d_enabled == 1 {
        rs_ds_layer_ds_get_3d_interface((*b).pdsb, addr_of_mut!((*b).pds3db));
    }
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_fill_buffer(h: *mut c_void, ck: *mut Mmckinfo, b: *mut c_void, size: u32) -> i32 {
    count(F_FILL_BUFFER);
    let mut p1: *mut c_void = null_mut();
    let mut n1: u32 = 0;
    let mut r = 0;
    if ds_shim_dsb_lock(b, 0, size, &mut p1, &mut n1, null_mut(), null_mut(), 0) >= 0 {
        let mut got: u32 = 0;
        if ds_layer_w_wav_read(h, n1, p1 as *mut u8, ck, &mut got) != 0 {
            r = -1;
        }
        ds_shim_dsb_unlock(b, p1, n1, null_mut(), 0);
        return r;
    }
    ds_shim_release(b);
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_3d_interface(b: *mut c_void, out: *mut *mut c_void) -> i32 {
    count(F_GET_3D_INTERFACE);
    let mut caps: DsbCaps = core::mem::zeroed();
    caps.size = core::mem::size_of::<DsbCaps>() as u32;
    let mut hr = ds_shim_dsb_get_caps(b, &mut caps);
    if hr >= 0 && caps.flags & DSBCAPS_CTRL3D != 0 {
        hr = ds_shim_query_interface(b, addr_of!(IID_IDirectSound3DBuffer), out);
        if hr >= 0 {
            return 0;
        }
    }
    rs_ds_layer_ds_error_string(hr);
    *out = null_mut();
    -1
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_load_buffer_acm(buffer: i32) -> i32 {
    count(F_LOAD_BUFFER_ACM);
    let b = buf(buffer);
    let mut stream: *mut c_void = null_mut();
    let mut pcm: WaveFormatEx = core::mem::zeroed();
    let mut desc: DsBufferDesc;
    let mut got: u32 = 0;
    let mut p1: *mut c_void = null_mut();
    let mut n1: u32 = 0;
    let mut dst_used: u32 = 0;
    let mut src_used: u32 = 0;
    let mut rc = 0;
    let size = (*b).data_ck.cksize;
    let src = ds_layer_w_malloc(size as usize);
    'fail: {
        if src.is_null() {
            break 'fail;
        }
        if ds_layer_w_wav_read((*b).hmmio, size, src as *mut u8, addr_of_mut!((*b).data_ck), &mut got) != 0 {
            break 'fail;
        }
        if ds_layer_w_acm_stream_open((*b).format, &mut pcm, &mut stream, 16) != 0 {
            break 'fail;
        }
        let dst_size = ds_layer_w_acm_stream_size_b(stream, size) as u32;
        desc = core::mem::zeroed();
        desc.wfx = &mut pcm;
        desc.size = core::mem::size_of::<DsBufferDesc>() as u32;
        desc.flags = buffer_flags();
        desc.buffer_bytes = dst_size;
        if ds_shim_ds_create_sound_buffer(ds_direct_sound, &desc, addr_of_mut!((*b).pdsb), null_mut()) < 0 {
            break 'fail;
        }
        if ds_shim_dsb_lock((*b).pdsb, 0, dst_size, &mut p1, &mut n1, null_mut(), null_mut(), 0) < 0
            || ds_layer_w_acm_convert(stream, src, size, p1, dst_size, &mut dst_used, &mut src_used) != 0
        {
            ds_shim_release((*b).pdsb);
            break 'fail;
        }
        ds_shim_dsb_unlock((*b).pdsb, p1, n1, null_mut(), 0);
        ds_layer_w_acm_stream_close(stream);
        // done (stream = NULL: nothing left to close)
        if !src.is_null() {
            ds_layer_w_free(src);
        }
        return rc;
    }
    rc = -1;
    if !src.is_null() {
        ds_layer_w_free(src);
    }
    if !stream.is_null() {
        ds_layer_w_acm_stream_close(stream);
    }
    rc
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_wav_open(buffer: i32) -> i32 {
    count(F_WAV_OPEN);
    if ds_initialized == 0 {
        return -1;
    }
    if buffer < 0 {
        return -1;
    }
    let b = buf(buffer);
    if ds_layer_w_wav_open((*b).path.as_ptr(), (*b).offset, addr_of_mut!((*b).hmmio), addr_of_mut!((*b).format),
                           addr_of_mut!((*b).pcm_format), addr_of_mut!((*b).riff_ck)) != 0
    {
        ds_layer_w_wav_close(addr_of_mut!((*b).hmmio));
        return -1;
    }
    if ds_layer_w_wav_descend_data(addr_of_mut!((*b).hmmio), addr_of_mut!((*b).data_ck), addr_of_mut!((*b).riff_ck)) != 0 {
        ds_layer_w_wav_close(addr_of_mut!((*b).hmmio));
        return -1;
    }
    0
}

/// sum.symbols' ds_find_free_buffer: the name hash (rol 6, xor the signed char), -1 for NULL.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_find_free_buffer(name: *const c_char) -> i32 {
    count(F_FIND_FREE_BUFFER);
    if name.is_null() {
        return -1;
    }
    let mut h: u32 = 0;
    let mut p = name as *const i8;
    while *p != 0 {
        h = h.rotate_left(6) ^ (*p as i32 as u32);
        p = p.add(1);
    }
    h as i32
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_find_buffer(name: *const c_char) -> i32 {
    count(F_FIND_BUFFER);
    let mut free_index = -1;
    let hash = rs_ds_layer_ds_find_free_buffer(name);
    for i in 0..DS_MAX_BUFFERS {
        let b = buf(i);
        if (*b).hash == hash && _stricmp((*b).name.as_ptr() as *const c_char, name) == 0 {
            return i;
        }
        if free_index == -1 && (*b).hash == -1 {
            free_index = i;
        }
    }
    free_index
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_unload_buffer(buffer: i32) {
    count(F_UNLOAD_BUFFER);
    if buffer < 0 {
        return;
    }
    let b = buf(buffer);
    (*b).ref_count = (*b).ref_count.wrapping_sub(1);
    if (*b).ref_count == 0 {
        rs_ds_layer_ds_sound_release(buffer);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_play_3d(buffer: i32, pos: *const Vector3, vel: *const Vector3, min_range: f32,
                                                max_range: f32, volume: f32, looping: bool, a: i32) -> i32 {
    count(F_PLAY_3D);
    if ds_initialized == 0 {
        return -1;
    }
    if buffer < 0 {
        return -1;
    }
    let ch = rs_ds_layer_ds_find_free_channel(a);
    if ch == -1 {
        return -1;
    }
    let b = buf(buffer);
    let c = chan(ch);
    if rs_ds_layer_ds_duplicate_buffer((*b).pdsb, ch) != 0 {
        return -1;
    }
    if !rs_ds_layer_ds_is_3d_buffer((*c).pdsb) {
        return -1;
    }
    rs_ds_layer_ds_get_3d_interface((*c).pdsb, addr_of_mut!((*c).pds3db));
    if (*c).pds3db.is_null() {
        return -1;
    }
    (*c).group = (*b).group;
    ds_shim_dsb_set_volume((*c).pdsb, rs_ds_layer_ds_volume_to_attenuation(volume));
    ds_shim_ds3db_set_mode((*c).pds3db, DS3DMODE_NORMAL, DS3D_IMMEDIATE);
    rs_ds_layer_ds3d_update_buffer(ch, min_range, max_range, pos, vel);
    if looping {
        (*c).flags |= DS_CHANNEL_LOOPING;
    }
    (*c).volume = volume;
    (*c).buffer = buffer;
    let play_flags = if looping { DSBPLAY_LOOPING } else { 0 };
    if ds_shim_dsb_play((*c).pdsb, 0, 0, play_flags) < 0 {
        rs_ds_layer_ds_channel_release(ch);
        return -1;
    }
    next_signature(c)
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_volume_to_attenuation(volume: f32) -> i32 {
    count(F_VOLUME_TO_ATTENUATION);
    let mut v = cvtt(w(volume) * 100.0);
    if v > 100 {
        v = 100;
    } else if v < 0 {
        v = 0;
    }
    *(addr_of!(ds_volume_table) as *const i32).offset(v as isize)
}

/// A channel without a buffer, or a stopped one that is neither looping nor streamed (released first). The argument
/// is not read.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_find_free_channel(_priority: i32) -> i32 {
    count(F_FIND_FREE_CHANNEL);
    let mut free_channel = -1;
    for i in 0..DS_MAX_CHANNELS {
        let c = chan(i);
        if (*c).pdsb.is_null() {
            free_channel = i;
            break;
        }
        if (*c).flags & (DS_CHANNEL_LOOPING | DS_CHANNEL_STREAMED) == 0 {
            let mut status: u32 = 0;
            if ds_shim_dsb_get_status((*c).pdsb, &mut status) < 0 {
                return -1;
            }
            if status & DSBSTATUS_PLAYING == 0 {
                free_channel = i;
                // RUST_FIX: K294. A sound that ended while it faded: its fade flag kept ds_channel_release from freeing the
                // buffer and went on to the next sound, which was faded out in its place.
                if (*c).flags & DS_CHANNEL_FADING != 0 {
                    end_fade(i);
                } else {
                    rs_ds_layer_ds_channel_release(i);
                }
                break;
            }
        }
    }
    free_channel
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_play(buffer: i32, volume: f32, pan: f32, looping: i32, a: i32) -> i32 {
    count(F_PLAY);
    if ds_initialized == 0 {
        return -1;
    }
    if buffer < 0 {
        return -1;
    }
    let ch = rs_ds_layer_ds_find_free_channel(a);
    if ch == -1 {
        return -1;
    }
    let b = buf(buffer);
    let c = chan(ch);
    if rs_ds_layer_ds_duplicate_buffer((*b).pdsb, ch) != 0 {
        return -1;
    }
    if rs_ds_layer_ds_is_3d_buffer((*c).pdsb) {
        rs_ds_layer_ds_get_3d_interface((*c).pdsb, addr_of_mut!((*c).pds3db));
        if !(*c).pds3db.is_null() {
            ds_shim_ds3db_set_mode((*c).pds3db, DS3DMODE_DISABLE, DS3D_IMMEDIATE);
        }
        if ds_eax_enabled != 0 {
            ds_layer_w_eax_buffer_init((*c).pdsb);
        }
    }
    if looping as u8 == 1 {
        (*c).flags |= DS_CHANNEL_LOOPING;
    }
    ds_shim_dsb_set_volume((*c).pdsb, rs_ds_layer_ds_volume_to_attenuation(volume));
    (*c).volume = volume;
    (*c).group = (*b).group;
    ds_shim_dsb_set_pan((*c).pdsb, cvtt(w(pan) * 1000.0));
    (*c).buffer = buffer;
    let flags = if looping as u8 != 0 { DSBPLAY_LOOPING } else { 0 };
    if ds_shim_dsb_play((*c).pdsb, 0, 0, flags) < 0 {
        rs_ds_layer_ds_channel_release(ch);
        return -1;
    }
    next_signature(c)
}

/// Always played looping: the stream refills the ring buffer. The priority's float bits go to
/// ds_find_free_channel unconverted.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_play_streamed(buffer: i32, volume: f32, pan: f32, looping: bool, priority: f32) -> i32 {
    count(F_PLAY_STREAMED);
    if ds_initialized == 0 {
        return -1;
    }
    if buffer < 0 {
        return -1;
    }
    let ch = rs_ds_layer_ds_find_free_channel(priority.to_bits() as i32);
    if ch == -1 {
        return -1;
    }
    if rs_ds_layer_ds_stream_open(buffer, ch) != 0 {
        return -1;
    }
    let c = chan(ch);
    (*c).group = (*buf(buffer)).group;
    (*c).flags |= DS_CHANNEL_STREAMED;
    ds_shim_dsb_set_volume((*c).pdsb, rs_ds_layer_ds_volume_to_attenuation(volume));
    (*c).volume = volume;
    ds_shim_dsb_set_pan((*c).pdsb, cvtt(w(pan) * 1000.0));
    (*c).buffer = buffer;
    (*c).stream = ds_layer_w_snd_stream_start(buffer, ch, looping);
    if (*c).stream < 0 {
        rs_ds_layer_ds_channel_release(ch);
        return -1;
    }
    if ds_shim_dsb_play((*c).pdsb, 0, 0, DSBPLAY_LOOPING) < 0 {
        rs_ds_layer_ds_channel_release(ch);
        return -1;
    }
    next_signature(c)
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_stream_open(buffer: i32, channel: i32) -> i32 {
    count(F_STREAM_OPEN);
    let b = buf(buffer);
    let c = chan(channel);
    let mut desc: DsBufferDesc = core::mem::zeroed();
    desc.size = core::mem::size_of::<DsBufferDesc>() as u32;
    desc.flags = DSBCAPS_CTRLVOLUME | DSBCAPS_CTRLPAN | DSBCAPS_LOCSOFTWARE;
    desc.buffer_bytes = (*(*b).pcm_format).avg_bytes_per_sec.wrapping_mul(2);
    desc.wfx = (*b).pcm_format;
    if ds_shim_ds_create_sound_buffer(ds_direct_sound, &desc, addr_of_mut!((*c).pdsb), null_mut()) < 0 || (*c).pdsb.is_null() {
        return -1;
    }
    ds_layer_w_wav_descend_data(addr_of_mut!((*b).hmmio), addr_of_mut!((*b).data_ck), addr_of_mut!((*b).riff_ck));
    if (*(*b).format).format_tag == WAVE_FORMAT_ADPCM {
        if ds_layer_w_acm_stream_open((*b).format, (*b).pcm_format, addr_of_mut!((*b).acm_stream),
                                      (*(*b).pcm_format).bits_per_sample as i32) != 0
        {
            return -1;
        }
        if rs_ds_layer_ds_stream_read_chunk((*b).hmmio, addr_of_mut!((*b).data_ck), (*b).acm_stream, (*c).pdsb,
                                            desc.buffer_bytes) != 0
        {
            return -1;
        }
    } else if rs_ds_layer_ds_fill_buffer((*b).hmmio, addr_of_mut!((*b).data_ck), (*c).pdsb, desc.buffer_bytes) != 0 {
        return -1;
    }
    0
}

/// A failed conversion returns with the buffer still locked (as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_stream_read_chunk(h: *mut c_void, ck: *mut Mmckinfo, s: *mut c_void, b: *mut c_void,
                                                          size: u32) -> i32 {
    count(F_STREAM_READ_CHUNK);
    let mut p1: *mut c_void = null_mut();
    let mut n1: u32 = 0;
    let mut got: u32 = 0;
    let mut dst_used: u32 = 0;
    let mut src_used: u32 = 0;
    let mut r = 0;
    if ds_shim_dsb_lock(b, 0, size, &mut p1, &mut n1, null_mut(), null_mut(), 0) >= 0 {
        let want = ds_layer_w_acm_stream_size(s, n1) as u32;
        let src = addr_of_mut!(ds_stream_src_buffer) as *mut u8;
        if ds_layer_w_wav_read(h, want, src, ck, &mut got) != 0 {
            r = -1;
        }
        if got > 0 {
            if ds_layer_w_acm_convert(s, src as *mut c_void, got, p1, n1, &mut dst_used, &mut src_used) == -1 {
                return -1;
            }
            if src_used < got {
                ds_shim_mmioSeek(h, src_used.wrapping_sub(got) as i32, SEEK_CUR);
            }
        }
        ds_shim_dsb_unlock(b, p1, n1, null_mut(), 0);
    } else {
        ds_shim_release(b);
        r = -1;
    }
    r
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_stop(sig: i32) {
    count(F_STOP);
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch >= 0 {
        rs_ds_layer_ds_channel_release(ch);
    }
}

/// Below 75 ms the sound stops at once; else the volume drops every 75 ms by volume / (ms / 75).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_stop_fade(sig: i32, ms: i32) {
    count(F_STOP_FADE);
    if ms < 75 {
        rs_ds_layer_ds_stop(sig);
        return;
    }
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch < 0 {
        return;
    }
    let c = chan(ch);
    (*c).flags |= DS_CHANNEL_FADING;
    ds_layer_rt_set_timeout(addr_of_mut!((*c).fade_timer), 0);
    (*c).fade_step = (w((*c).volume) / (ms / 75) as f64) as f32;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_do_frame() {
    count(F_DO_FRAME);
    for i in 0..DS_MAX_CHANNELS {
        if (*chan(i)).flags & DS_CHANNEL_FADING != 0 {
            rs_ds_layer_ds_channel_update_fade(i);
        }
    }
}

/// Frees a fading channel whose sound has ended (RUST_FIX K294). A stream that ends stops itself on the timer thread
/// (snd_stream_service) and leaves its slot's number here; a stream started since may use that slot, and
/// ds_channel_release would stop it, so the number is dropped unless the slot still plays into this channel.
unsafe fn end_fade(channel: i32) {
    let c = chan(channel);
    (*c).flags &= !DS_CHANNEL_FADING;
    if (*c).stream >= 0 {
        ds_layer_lock();
        let s = (addr_of!(snd_streams) as *const SndStreamSlot).offset((*c).stream as isize);
        if core::ptr::read_volatile(addr_of!((*s).channel)) != channel {
            (*c).stream = -1;
        }
        ds_layer_unlock();
    }
    rs_ds_layer_ds_channel_release(channel);
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_channel_update_fade(channel: i32) {
    count(F_CHANNEL_UPDATE_FADE);
    let c = chan(channel);
    if rs_ds_layer_ds_channel_is_playing(channel) == 0 {
        // RUST_FIX: K294. The sound ended before its fade did: the channel is freed here. The original left the fade flag, and
        // a streamed sound (a cutscene's soundtrack) then kept its channel for good. A paused sound goes on fading later.
        if (*c).flags & DS_CHANNEL_PAUSED == 0 {
            end_fade(channel);
        }
        return;
    }
    if ds_layer_rt_elapsed(addr_of_mut!((*c).fade_timer)) {
        ds_layer_rt_set_timeout(addr_of_mut!((*c).fade_timer), 75);
        let v = (w((*c).volume) - w((*c).fade_step)) as f32;
        (*c).volume = v;
        if v <= 0.0 {
            (*c).flags &= !DS_CHANNEL_FADING;
            rs_ds_layer_ds_channel_release(channel);
            return;
        }
        ds_shim_dsb_set_volume((*c).pdsb, rs_ds_layer_ds_volume_to_attenuation(v));
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_channel_is_playing(channel: i32) -> i32 {
    count(F_CHANNEL_IS_PLAYING);
    let b = (*chan(channel)).pdsb;
    if b.is_null() {
        return 0;
    }
    let mut status: u32 = 0;
    if ds_shim_dsb_get_status(b, &mut status) < 0 {
        return 0;
    }
    (status & DSBSTATUS_PLAYING) as i32
}

/// The argument is tested as a byte (a bool in the original).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_pause_all(all: i32) {
    count(F_PAUSE_ALL);
    for i in 0..DS_MAX_CHANNELS {
        if rs_ds_layer_ds_channel_is_playing(i) != 0 {
            let c = chan(i);
            if all as u8 != 0 || (*c).flags & DS_CHANNEL_STREAMED == 0 {
                ds_shim_dsb_stop((*c).pdsb);
                (*c).flags |= DS_CHANNEL_PAUSED;
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_channel_unpause(channel: i32) {
    count(F_CHANNEL_UNPAUSE);
    let c = chan(channel);
    let play_flags = if (*c).flags & (DS_CHANNEL_LOOPING | DS_CHANNEL_STREAMED) != 0 { DSBPLAY_LOOPING } else { 0 };
    ds_shim_dsb_play((*c).pdsb, 0, 0, play_flags);
    (*c).flags &= !DS_CHANNEL_PAUSED;
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_unpause_all() {
    count(F_UNPAUSE_ALL);
    for i in 0..DS_MAX_CHANNELS {
        if (*chan(i)).flags & DS_CHANNEL_PAUSED != 0 {
            rs_ds_layer_ds_channel_unpause(i);
        }
    }
}

/// The photo mode: stops what sounds, music and speech too, and says which channels these are (not those the game had stopped itself).
pub unsafe fn stop_sounds() -> alloc::vec::Vec<i32> {
    let stopped = |i: &i32| (*chan(*i)).flags & DS_CHANNEL_PAUSED != 0;
    let before: alloc::vec::Vec<i32> = (0..DS_MAX_CHANNELS).filter(stopped).collect();
    if ds_initialized != 0 {
        rs_ds_layer_ds_pause_all(1);
    }
    (0..DS_MAX_CHANNELS).filter(|i| stopped(i) && !before.contains(i)).collect()
}
pub unsafe fn go_on(channels: &[i32]) {
    for &i in channels {
        rs_ds_layer_ds_channel_unpause(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_stop_all() {
    count(F_STOP_ALL);
    for i in 0..DS_MAX_CHANNELS {
        rs_ds_layer_ds_channel_release(i);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_set_volume(sig: i32, volume: f32) {
    count(F_SET_VOLUME);
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch >= 0 && !(*chan(ch)).pdsb.is_null() {
        ds_shim_dsb_set_volume((*chan(ch)).pdsb, rs_ds_layer_ds_volume_to_attenuation(volume));
        (*chan(ch)).volume = volume;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_set_pan(sig: i32, pan: f32) {
    count(F_SET_PAN);
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch >= 0 && !(*chan(ch)).pdsb.is_null() {
        ds_shim_dsb_set_pan((*chan(ch)).pdsb, cvtt(w(pan) * 1000.0));
    }
}

/// The channel index is not checked: for a sound that is no longer playing it is -1 and the buffer pointer is read
/// from before ds_channels, as the C++ does (counted: E_SETFREQ_NO_CHANNEL).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_set_frequency(sig: i32, freq: u32) {
    count(F_SET_FREQUENCY);
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch < 0 {
        count(E_SETFREQ_NO_CHANNEL);
    }
    let c = chan(ch);
    let mut status: u32 = 0;
    let hr = ds_shim_dsb_get_status((*c).pdsb, &mut status);
    if hr < 0 {
        rs_ds_layer_ds_error_string(hr);
        return;
    }
    if status & DSBSTATUS_PLAYING != 0 {
        ds_shim_dsb_set_frequency((*c).pdsb, freq);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_is_playing(sig: i32) -> bool {
    count(F_IS_PLAYING);
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch < 0 {
        return false;
    }
    rs_ds_layer_ds_channel_is_playing(ch) != 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_format(buffer: i32, rate: *mut i32, bits: *mut i32, channels: *mut i32) {
    count(F_GET_FORMAT);
    let f = (*buf(buffer)).pcm_format;
    if !rate.is_null() {
        *rate = (*f).samples_per_sec as i32;
    }
    if !bits.is_null() {
        *bits = (*f).bits_per_sample as i32;
    }
    if !channels.is_null() {
        *channels = (*f).channels as i32;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_frequency(sig: i32, freq: *mut u32) -> i32 {
    count(F_GET_FREQUENCY);
    let ch = rs_ds_layer_ds_get_channel(sig);
    if ch < 0 {
        return -1;
    }
    if ds_shim_dsb_get_frequency((*chan(ch)).pdsb, freq) >= 0 {
        0
    } else {
        -1
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_channel(sig: i32) -> i32 {
    count(F_GET_CHANNEL);
    if sig < 0 {
        return -1;
    }
    let mut i = 0;
    while i < DS_MAX_CHANNELS {
        if (*chan(i)).signature == sig {
            break;
        }
        i += 1;
    }
    if i == DS_MAX_CHANNELS {
        return -1;
    }
    i
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_num_playing_channels() -> i32 {
    count(F_GET_NUM_PLAYING);
    let mut n = 0;
    for i in 0..DS_MAX_CHANNELS {
        if rs_ds_layer_ds_channel_is_playing(i) > 0 {
            n += 1;
        }
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_primary_buffer() -> *mut c_void {
    count(F_GET_PRIMARY_BUFFER);
    ds_primary_buffer
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_get_eax_property_set() -> *mut c_void {
    count(F_GET_EAX_PROPERTY_SET);
    ds_eax_property_set
}

/// The error names. DSERR_INVALIDPARAM falls through to "DSERR_NOAGGREGATION" (the original's missing break).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_error_string(hr: i32) -> *const c_char {
    count(F_ERROR_STRING);
    let s: &'static [u8] = match hr as u32 {
        0 => b"DS_OK\0",
        0x8878000a => b"DSERR_ALLOCATED\0",
        0x88780082 => b"DSERR_ALREADYINITIALIZED\0",
        0x88780064 => b"DSERR_BADFORMAT\0",
        0x88780096 => b"DSERR_BUFFERLOST\0",
        0x8878001e => b"DSERR_CONTROLUNAVAIL\0",
        0x80004005 => b"DSERR_GENERIC\0",
        0x88780032 => b"DSERR_INVALIDCALL\0",
        0x80070057 | 0x80040110 => b"DSERR_NOAGGREGATION\0",
        0x88780078 => b"DSERR_NODRIVER\0",
        0x8007000e => b"DSERR_OUTOFMEMORY\0",
        0x887800a0 => b"DSERR_OTHERAPPHASPRIO\0",
        0x88780046 => b"DSERR_PRIOLEVELNEEDED\0",
        0x887800aa => b"DSERR_UNINITIALIZED\0",
        0x80004001 => b"DSERR_UNSUPPORTED\0",
        _ => b"unknown\0",
    };
    s.as_ptr() as *const c_char
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_is_ds3d_enabled() -> bool {
    count(F_IS_DS3D_ENABLED);
    ds3d_enabled != 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_is_eax_enabled() -> bool {
    count(F_IS_EAX_ENABLED);
    ds_eax_enabled != 0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_disable_eax() {
    count(F_DISABLE_EAX);
    ds_eax_enabled = 0;
}

/// Every channel of the group gets the group volume itself (the sounds' own volumes are lost).
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_set_group_volume(group: i32, volume: f32) {
    count(F_SET_GROUP_VOLUME);
    // clamp_float(&volume, 0.0f, 1.0f) (vector.h's inline)
    let mut volume = volume;
    if volume < 0.0 {
        volume = 0.0;
    } else if volume > 1.0 {
        volume = 1.0;
    }
    for i in 0..DS_MAX_CHANNELS {
        let c = chan(i);
        if !(*c).pdsb.is_null() && ((*c).group == group || group == -1) {
            ds_shim_dsb_set_volume((*c).pdsb, rs_ds_layer_ds_volume_to_attenuation(volume));
            (*c).volume = volume;
        }
    }
}

/// The RIFF chunk size over bytes per sample and the rate: the channel count is left out. The integers go straight
/// to double (cvtsi2sd), the quotients unrounded, the f32 at the return.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_estimate_duration(buffer: i32) -> f32 {
    count(F_ESTIMATE_DURATION);
    if buffer < 0 || buffer >= DS_MAX_BUFFERS {
        return 0.0;
    }
    let b = buf(buffer);
    let f = (*b).pcm_format;
    ((*b).riff_ck.cksize as f64 / ((*f).bits_per_sample as f64 * w(0.125)) / (*f).samples_per_sec as f64) as f32
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds_set_eax_environment(name: *const c_char) {
    count(F_SET_EAX_ENVIRONMENT);
    if ds_eax_enabled != 0 {
        ds_layer_w_eax_set_environment_by_name(name);
    }
}

// ---- vsdk/unnamed_ds3d_0x55ddb0.cpp -----------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds3d_update_buffer(channel: i32, min_range: f32, max_range: f32, pos: *const Vector3,
                                                        vel: *const Vector3) -> i32 {
    count(F_DS3D_UPDATE_BUFFER);
    if channel == -1 {
        return 0;
    }
    let b = (*chan(channel)).pds3db;
    ds_shim_ds3db_set_position(b, (*pos).x, (*pos).y, (*pos).z, DS3D_DEFERRED);
    ds_shim_ds3db_set_velocity(b, (*vel).x, (*vel).y, (*vel).z, DS3D_DEFERRED);
    ds_shim_ds3db_set_min_distance(b, min_range, DS3D_DEFERRED);
    ds_shim_ds3db_set_max_distance(b, max_range, DS3D_DEFERRED);
    ds_shim_ds3dl_commit_deferred_settings(ds3d_listener);
    0
}

/// Roll-off factor 2, Doppler factor 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds3d_update_listener(pos: *const Vector3, vel: *const Vector3, orient: *const Matrix) -> i32 {
    count(F_DS3D_UPDATE_LISTENER);
    if ds3d_initialized == 0 {
        return -1;
    }
    if ds3d_listener.is_null() {
        return -1;
    }
    let l = ds3d_listener;
    ds_shim_ds3dl_set_position(l, (*pos).x, (*pos).y, (*pos).z, DS3D_DEFERRED);
    ds_shim_ds3dl_set_velocity(l, (*vel).x, (*vel).y, (*vel).z, DS3D_DEFERRED);
    let o = &*orient;
    ds_shim_ds3dl_set_orientation(l, o.fvec.x, o.fvec.y, o.fvec.z, o.uvec.x, o.uvec.y, o.uvec.z, DS3D_DEFERRED);
    ds_shim_ds3dl_set_rolloff_factor(l, 2.0, DS3D_DEFERRED);
    ds_shim_ds3dl_set_doppler_factor(l, 1.0, DS3D_DEFERRED);
    if ds_shim_ds3dl_commit_deferred_settings(l) >= 0 {
        0
    } else {
        -1
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds3d_close() {
    count(F_DS3D_CLOSE);
    if ds3d_initialized != 0 {
        rs_ds_layer_ds3d_release_listener();
        ds3d_initialized = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds3d_release_listener() {
    count(F_DS3D_RELEASE_LISTENER);
    if !ds3d_listener.is_null() {
        ds_shim_release(ds3d_listener);
        ds3d_listener = null_mut();
    }
}

/// With EAX the card must support the EAX 1.0 reverb set: `(support & SET | GET) != 3` (the OR binds last), so only
/// the SET bit is tested; then property 0 is set to 1.
#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds3d_init(eax: bool) -> i32 {
    count(F_DS3D_INIT);
    if ds3d_initialized == 1 {
        return 0;
    }
    if eax {
        let ps = rs_ds_layer_ds_get_eax_property_set();
        if ps.is_null() {
            return -1;
        }
        let mut support: u32 = 0;
        if ds_shim_ksps_query_support(ps, addr_of!(DSPROPSETID_EAX_ReverbProperties), 0, &mut support) < 0 {
            return -1;
        }
        if (support & KSPROPERTY_SUPPORT_SET) | KSPROPERTY_SUPPORT_GET != 3 {
            return -1;
        }
        let mut value: u32 = 1;
        if ds_shim_ksps_set(ps, addr_of!(DSPROPSETID_EAX_ReverbProperties), 0, null_mut(), 0,
                            &mut value as *mut u32 as *mut c_void, 4) < 0
        {
            return -1;
        }
    }
    if rs_ds_layer_ds3d_init_listener() != 0 {
        return -1;
    }
    ds3d_initialized = 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn rs_ds_layer_ds3d_init_listener() -> i32 {
    count(F_DS3D_INIT_LISTENER);
    if ds3d_listener.is_null() {
        let pb = rs_ds_layer_ds_get_primary_buffer();
        let hr = ds_shim_query_interface(pb, addr_of!(IID_IDirectSound3DListener), addr_of_mut!(ds3d_listener));
        if hr < 0 {
            rs_ds_layer_ds_error_string(hr);
            ds3d_listener = null_mut();
            return -1;
        }
    }
    0
}
