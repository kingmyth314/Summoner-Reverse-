//! The crate root of `tools/rust-movies-difftest.mjs --planes` (round 15, notes/bink_decoder.md): the Rust Bink decoder alone
//! (bink_dec.rs, bink_rgb.rs, bink_audio.rs) with C exports for bink_planes_difftest.c, which decodes the same files with
//! FFmpeg (a black box) and compares every plane, both surface types and every audio sample. Not part of the game's library.
#![no_std]
#![allow(clippy::missing_safety_doc, static_mut_refs)]

#[macro_use]
#[path = "sys.rs"]
mod sys;
#[path = "bink_tables.rs"]
mod bink_tables;
#[path = "bink_dec.rs"]
pub mod bink_dec;
#[path = "bink_rgb_tables.rs"]
mod bink_rgb_tables;
#[path = "bink_rgb.rs"]
pub mod bink_rgb;
#[path = "bink_audio.rs"]
pub mod bink_audio;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

static mut FILE: &[u8] = &[];
static mut HD: Option<bink_dec::Header> = None;
static mut V: *mut bink_dec::Video = core::ptr::null_mut();

#[no_mangle]
pub unsafe extern "C" fn bp_open(p: *const u8, n: usize, fault: i32) -> i32 {
    FILE = core::slice::from_raw_parts(p, n);
    HD = bink_dec::parse_header(FILE);
    let Some(h) = HD.as_ref() else { return -1 };
    V = bink_dec::Video::new(h.width as usize, h.height as usize);
    (*V).fault = fault;
    h.frames as i32
}
#[no_mangle]
pub unsafe extern "C" fn bp_decode(n: u32) -> i32 {
    let h = HD.as_ref().unwrap();
    let Some((_, v)) = bink_dec::frame_parts(FILE, h, n) else { return -2 };
    match (*V).decode(v) {
        Ok(()) => 0,
        Err(bink_dec::Err::At(l)) => -(l as i32),
    }
}
#[no_mangle]
pub unsafe extern "C" fn bp_plane(p: i32, stride: *mut i32) -> *const u8 {
    *stride = (*V).stride(p as usize) as i32;
    (*V).cur[p as usize]
}
#[no_mangle]
pub unsafe extern "C" fn bp_rgb(rgb24: i32, dst: *mut u8, pitch: i32) {
    let v = &*V;
    let pl = [v.cur[0] as *const u8, v.cur[1] as *const u8, v.cur[2] as *const u8];
    let st = [v.stride(0), v.stride(1), v.stride(2)];
    if rgb24 != 0 {
        bink_rgb::to_bgr24(pl, st, v.width, v.height, dst, pitch as isize, v.height)
    } else {
        bink_rgb::to_565(pl, st, v.width, v.height, dst, pitch as isize, v.height)
    }
}
/// All audio of the file, 16-bit interleaved; block sizes (stereo samples) into `blocks`. Returns the values written.
#[no_mangle]
pub unsafe extern "C" fn bp_audio(out: *mut i16, cap: usize, blocks: *mut i32, bcap: usize, nblocks: *mut usize) -> usize {
    let h = HD.as_ref().unwrap();
    *nblocks = 0;
    let Some(mut a) = bink_audio::Audio::new(h.rate, h.aflags & 0x2000 != 0, h.aflags & 0x1000 != 0) else { return 0 };
    let (mut n, mut nb) = (0usize, 0usize);
    for f in 0..h.frames {
        let Some((au, _)) = bink_dec::frame_parts(FILE, h, f) else { break };
        if au.len() < 4 {
            continue;
        }
        let al = u32::from_le_bytes([au[0], au[1], au[2], au[3]]) as usize;
        if al == 0 || 4 + al > au.len() {
            continue;
        }
        bink_audio::packet_frames(&mut a, &au[4..4 + al], |blk| {
            if n + blk.len() <= cap {
                core::ptr::copy_nonoverlapping(blk.as_ptr(), out.add(n), blk.len());
                n += blk.len();
                if nb < bcap {
                    *blocks.add(nb) = (blk.len() / 2) as i32;
                    nb += 1;
                }
            }
        });
    }
    *nblocks = nb;
    n
}
