//! The callbacks of modern/rust_tables_game.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_tables_game`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `int rs_tables_game_cb_tf_parse_int_list(TextFile *tf, int *list, int max) { return tf->ParseIntList(list, max, 0); }`: argument 4 = 0.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_tf_parse_int_list(a0: *mut u8, a1: *mut u8, a2: i32) -> i32 {
    extern "C" { fn rs_parse_strings_ParseIntList(a0: *mut u8, a1: *mut u8, a2: i32, a3: *mut u8) -> i32; }
    rs_parse_strings_ParseIntList(a0, a1, a2, core::ptr::null_mut())
}

/// `Mempool *rs_tables_game_cb_level_mempool() { return &level_mempool; }`
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_level_mempool() -> *mut u8 {
    extern "C" { static mut level_mempool: u8; }
    (&raw const level_mempool as i64) as *mut u8
}

/// `int rs_tables_game_cb_savegame_used() { return savegame_state.used; }`
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_savegame_used() -> i32 {
    extern "C" { static mut savegame_state: u8; }
    ((((&raw const savegame_state as i64) + 0xc) as *const u32).read() as i64) as i32
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `return new char[n];`
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_new_chars(n: usize) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    rs_allocators_new(n as u64)
}

/// `snd_init_sounds();` (by its C++ name: the sound library's own entry, which records the main thread first).
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_snd_init_sounds() {
    extern "C" { #[link_name = "rs_sound_lib_snd_init_sounds"] fn snd_init_sounds(); }
    snd_init_sounds()
}

/// `switch (kind) { case 0: t->push_add_topic(r); break; case 1: t->push_remove_topic(r); break; ... }`, in the C++'s order.
#[no_mangle]
pub unsafe extern "C" fn rs_tables_game_cb_topic_push(t: *mut u8, kind: i32, r: *mut u8) {
    extern "C" {
        fn rs_dialogue_push_add_topic(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_remove_topic(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_add_initial_topic(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_remove_initial_topic(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_hide_topic(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_unhide_topic(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_hide_quest(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_unhide_quest(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_set_important(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_clear_important(t: *mut u8, r: *mut u8);
        fn rs_dialogue_push_set_hail_topic(t: *mut u8, r: *mut u8);
    }
    match kind {
        0 => rs_dialogue_push_add_topic(t, r),
        1 => rs_dialogue_push_remove_topic(t, r),
        2 => rs_dialogue_push_add_initial_topic(t, r),
        3 => rs_dialogue_push_remove_initial_topic(t, r),
        4 => rs_dialogue_push_hide_topic(t, r),
        5 => rs_dialogue_push_unhide_topic(t, r),
        6 => rs_dialogue_push_hide_quest(t, r),
        7 => rs_dialogue_push_unhide_quest(t, r),
        8 => rs_dialogue_push_set_important(t, r),
        9 => rs_dialogue_push_clear_important(t, r),
        10 => rs_dialogue_push_set_hail_topic(t, r),
        _ => {}
    }
}
