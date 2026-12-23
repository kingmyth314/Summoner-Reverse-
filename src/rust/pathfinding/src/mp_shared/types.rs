//! The records of the multiplayer screens and the PXO settings, as the C++ lays them out (mp_shared.rs).
pub const CHARSELECT_NUM_BUTTONS: usize = 34;
pub const GAMECREATE_NUM_BUTTONS: usize = 23;
pub const GAMELIST_NUM_BUTTONS: usize = 18;
pub const LEVELSELECT_NUM_BUTTONS: usize = 15;
pub const PXOCHAT_NUM_BUTTONS: usize = 34;
pub const ITEMTRADE_NUM_BUTTONS: usize = 28;

/// ui_button_def (summoner/interface/interface.h): 0x40 bytes.
#[repr(C)]
pub struct ButtonDef {
    pub name: [u8; 0x24],
    pub pos: [[i32; 2]; 3],
    pub flags: i32,
}
/// ui_button_state: 0x18 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ButtonState {
    pub flags: i32,
    pub bitmap: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
/// pxo_config (summoner/multi/multisave.h).
#[repr(C)]
pub struct PxoConfig {
    pub flags: u32,
    pub port: u16,
    pub _pad006: u16,
    pub _unk008: i32,
    pub _unk00c: i32,
    pub utracker_server: [u8; 0x100],
    pub gtracker_server: [u8; 0x100],
    pub chat_server: [u8; 0x100],
    pub newaccount_url: [u8; 0x100],
    pub verify_url: [u8; 0x100],
    pub banners_url: [u8; 0x100],
}
const _: () = assert!(core::mem::size_of::<ButtonDef>() == 0x40 && core::mem::size_of::<ButtonState>() == 0x18);
const _: () = assert!(core::mem::size_of::<PxoConfig>() == 0x610 && core::mem::offset_of!(PxoConfig, utracker_server) == 0x10);
