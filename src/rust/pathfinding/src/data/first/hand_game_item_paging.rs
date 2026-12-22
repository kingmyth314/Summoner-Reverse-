//! The data of game/item_paging.cpp that tools/data-to-rust.mjs could not move alone (round 13, src/rust/notes/data-move.md). The tool wrote this first
//! version and does not touch it again: a line marked BY HAND is a placeholder with a zero start value until its lane has done it.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports, improper_ctypes, clippy::all)]

use super::super::{Al2, Al4, Al8, Al16, Al32, Al64, Al128, Al256, Al512, Al1024, Al2048, Al4096, S};

extern "C" {
    #[link_name = "game_item_paging$_ZL18ip_general_buffers"] static mut x_ip_general_buffers: [[u8; 32768]; 19];
    #[link_name = "game_item_paging$_ZL15ip_level_buffer"] static mut x_ip_level_buffer: [u8; 229376];
    #[link_name = "game_item_paging$_ZL20ip_info_popup_buffer"] static mut x_ip_info_popup_buffer: [u8; 98304];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mempool {
    pub destination: *mut core::ffi::c_void,
    pub size: u32,
    pub offset: u32,
    pub name: [u8; 16],
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 32);

// By hand (data_a, 2026-12-21; start-up): constant start value: Mempool(buffer, size, name) (Mempool::Copy: name, destination, size, offset 0).
#[export_name = "ip_general_mempool"]
pub static mut ip_general_mempool: Al16<[Mempool; 19]> = Al16([Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(0 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(1 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(2 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(3 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(4 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(5 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(6 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(7 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(8 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(9 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(10 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(11 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(12 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(13 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(14 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(15 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: (&raw mut x_ip_general_buffers as *mut u8).wrapping_add(16 * 0x8000) as *mut core::ffi::c_void, size: 0x8000, offset: 0, name: [73, 80, 32, 103, 101, 110, 101, 114, 97, 108, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: &raw mut x_ip_level_buffer as *mut core::ffi::c_void, size: 0x38000, offset: 0, name: [73, 80, 32, 108, 101, 118, 101, 108, 0, 0, 0, 0, 0, 0, 0, 0] },
    Mempool { destination: &raw mut x_ip_info_popup_buffer as *mut core::ffi::c_void, size: 0x18000, offset: 0, name: [73, 80, 32, 105, 110, 102, 111, 32, 112, 111, 112, 117, 112, 0, 0, 0] }]);

