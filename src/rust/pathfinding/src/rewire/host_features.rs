//! The callbacks of modern/rust_host_features.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_host_features`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `void ft_conversation_save_state() { conversation_db.save_state(); }`: argument 1 = &conversation_db.
#[no_mangle]
pub unsafe extern "C" fn ft_conversation_save_state() {
    extern "C" { static mut conversation_db: u8; fn rs_conversation_save_state(a0: *mut u8); }
    rs_conversation_save_state(&raw mut conversation_db)
}

/// `int ft_cur_level_index() { return cur_level_index; }`
#[no_mangle]
pub unsafe extern "C" fn ft_cur_level_index() -> i32 {
    extern "C" { static mut cur_level_index: u8; }
    ((((&raw const cur_level_index as i64)) as *const u32).read() as i64) as i32
}

/// `int ft_experimental() { return 1; }`
#[no_mangle]
pub unsafe extern "C" fn ft_experimental() -> i32 {
    1 as i32
}

/// `const char *ft_font_filename(struct Font *f) { return f->filename; }`
#[no_mangle]
pub unsafe extern "C" fn ft_font_filename(a0: *mut u8) -> *mut u8 {
    (a0 as i64) as *mut u8
}

/// `float ft_fps() { return fps; }`
#[no_mangle]
pub unsafe extern "C" fn ft_fps() -> f32 {
    extern "C" { static mut fps: u8; }
    (((&raw const fps as i64)) as *const f32).read()
}

/// `int ft_game_flags() { return game_flags; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_flags() -> i32 {
    extern "C" { static mut game_flags: u8; }
    ((((&raw const game_flags as i64)) as *const u32).read() as i64) as i32
}

/// `int ft_game_frozen() { return game_frozen ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_frozen() -> i32 {
    extern "C" { static mut game_frozen: u8; }
    ((((&raw const game_frozen as i64)) as *const u8).read() as i64) as i32
}

/// `int *ft_game_mouse_x() { return &game_mouse_x; }`
#[no_mangle]
pub unsafe extern "C" fn ft_game_mouse_x() -> *mut u8 {
    extern "C" { static mut game_mouse_x: u8; }
    (&raw const game_mouse_x as i64) as *mut u8
}

/// `int ft_gameseq_state_cur() { return gameseq_state_cur; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gameseq_state_cur() -> i32 {
    extern "C" { static mut gameseq_state_cur: u8; }
    ((((&raw const gameseq_state_cur as i64)) as *const u32).read() as i64) as i32
}

/// `int ft_gameseq_state_pending() { return gameseq_state_pending ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gameseq_state_pending() -> i32 {
    extern "C" { static mut gameseq_state_pending: u8; }
    ((((&raw const gameseq_state_pending as i64)) as *const u8).read() as i64) as i32
}

/// `float *ft_gr_aspect() { return &gr_screen.aspect; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gr_aspect() -> *mut u8 {
    extern "C" { static mut gr_screen: u8; }
    ((&raw const gr_screen as i64) + 0x18) as *mut u8
}

/// `int ft_gr_mode() { return gr_screen.mode; }`
#[no_mangle]
pub unsafe extern "C" fn ft_gr_mode() -> i32 {
    extern "C" { static mut gr_screen: u8; }
    ((((&raw const gr_screen as i64) + 0xc) as *const u32).read() as i64) as i32
}

/// `int ft_interface_cur_screen() { return interface_cur_screen; }`
#[no_mangle]
pub unsafe extern "C" fn ft_interface_cur_screen() -> i32 {
    extern "C" { static mut interface_cur_screen: u8; }
    ((((&raw const interface_cur_screen as i64)) as *const u32).read() as i64) as i32
}

/// `float *ft_interface_view_fov() { return &interface_view_fov; }`
#[no_mangle]
pub unsafe extern "C" fn ft_interface_view_fov() -> *mut u8 {
    extern "C" { static mut interface_view_fov: u8; }
    (&raw const interface_view_fov as i64) as *mut u8
}

/// `const char *ft_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn ft_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `float ft_level_time() { return level_time; }`
#[no_mangle]
pub unsafe extern "C" fn ft_level_time() -> f32 {
    extern "C" { static mut level_time: u8; }
    (((&raw const level_time as i64)) as *const f32).read()
}

/// `int ft_levelrender_list_cap() { return levelrender_list_cap; }`
#[no_mangle]
pub unsafe extern "C" fn ft_levelrender_list_cap() -> i32 {
    extern "C" { static mut levelrender_list_cap: u8; }
    ((((&raw const levelrender_list_cap as i64)) as *const u32).read() as i64) as i32
}

/// `float ft_max_reported_frametime() { return max_reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ft_max_reported_frametime() -> f32 {
    extern "C" { static mut max_reported_frametime: u8; }
    (((&raw const max_reported_frametime as i64)) as *const f32).read()
}

/// `float *ft_min_reported_frametime() { return &min_reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ft_min_reported_frametime() -> *mut u8 {
    extern "C" { static mut min_reported_frametime: u8; }
    (&raw const min_reported_frametime as i64) as *mut u8
}

/// `int *ft_party_gold() { return &party_gold; }`
#[no_mangle]
pub unsafe extern "C" fn ft_party_gold() -> *mut u8 {
    extern "C" { static mut party_gold: u8; }
    (&raw const party_gold as i64) as *mut u8
}

/// `int ft_realtime_ticker() { return Timestamp_realtime_ticker; }`
#[no_mangle]
pub unsafe extern "C" fn ft_realtime_ticker() -> i32 {
    extern "C" { static mut Timestamp_realtime_ticker: u8; }
    ((((&raw const Timestamp_realtime_ticker as i64)) as *const u32).read() as i64) as i32
}

/// `float ft_reported_frametime() { return reported_frametime; }`
#[no_mangle]
pub unsafe extern "C" fn ft_reported_frametime() -> f32 {
    extern "C" { static mut reported_frametime: u8; }
    (((&raw const reported_frametime as i64)) as *const f32).read()
}

/// `int ft_resolution_height() { return resolution_table[resolution_index][1]; }`
#[no_mangle]
pub unsafe extern "C" fn ft_resolution_height() -> i32 {
    extern "C" { static mut resolution_index: u8; static mut resolution_table: u8; }
    ((((&raw const resolution_table as i64) + ((((&raw const resolution_index as i64)) as *const i32).read() as i64) * 8 + 0x4) as *const u32).read() as i64) as i32
}

/// `int ft_ui_input_locked() { return ui_input_locked ? 1 : 0; }`
#[no_mangle]
pub unsafe extern "C" fn ft_ui_input_locked() -> i32 {
    extern "C" { static mut ui_input_locked: u8; }
    ((((&raw const ui_input_locked as i64)) as *const u8).read() as i64) as i32
}
