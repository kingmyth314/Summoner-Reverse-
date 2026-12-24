//! What the callbacks of several world modules share in the builds that retire them (round 15 stage 2, 2026-12-23): the two multiplayer tests, which
//! were macros in the C++ (MP_IS_HOST and MP_IS_CLIENT): game_flags bit 2 set, a local player, and its flags bit 1 (+0x18) set for the host.

unsafe fn local_flags() -> Option<i32> {
    extern "C" {
        static mut game_flags: i32;
        static mut mp_local_player: *mut u8;
    }
    if game_flags & 2 == 0 || mp_local_player.is_null() {
        return None;
    }
    Some(mp_local_player.wrapping_offset(0x18).cast::<i32>().read())
}

/// `MP_IS_HOST()`
pub unsafe fn mp_is_host() -> bool {
    matches!(local_flags(), Some(f) if f & 1 != 0)
}

/// `MP_IS_CLIENT()`
pub unsafe fn mp_is_client() -> bool {
    matches!(local_flags(), Some(f) if f & 1 == 0)
}
