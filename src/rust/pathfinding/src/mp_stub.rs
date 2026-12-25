//! Round 15 (2026-12-23): multiplayer is a placeholder in the Rust game (owner). Compiled only with `--retire mp_stub` (feature
//! retired_mp_stub): the 36 C++ units of the multiplayer game are then left out of the exe, and this module gives the rest of the
//! game the names it still refers to (measured with llvm-nm on the --retire 80 objects: 114 functions, 13 data objects), under
//! their C++ names. Which function is what, with the proof: src/rust/notes/mp_shared.md.
//!
//! - What a single-player game really runs is ported, in mp_shared.rs (the start-up bitmaps, multi.cfg, four console commands).
//! - Network start-up reads the player's connection speed as before but never starts WinSock, so no port is opened.
//! - Everything else is behind a network game: game_flags bit 2 and mp_local_player, which only mp_local_player_create set, from
//!   game states 11 and 12, which only the multiplayer screens (states 10 to 14) lead to. Those states return to the menu here.
//!   Such a stub logs once if it is ever reached and answers what a single-player game would see.
//!
//! The arguments of the logging stubs are not declared: the x64 callee may ignore them.
use core::ffi::{c_char, c_void};
use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicBool, Ordering};

#[path = "mp_stub/data.rs"]
pub mod data;
use data::*;

extern "C" {
    fn mp_shared_cb_log(text: *const c_char);
    fn mp_stub_cb_registry_read(name: *const c_char, out: *mut u8) -> i32;
    #[link_name = "rs_game_misc_gameseq_set_state"] fn mp_stub_cb_gameseq_set_state(state: i32);
}
#[inline(always)]
unsafe fn mp_shared_cb_print_to_console(text: *const c_char, flags: i32) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast(), flags) }

macro_rules! log_once {
    ($what:expr) => {{
        static TOLD: AtomicBool = AtomicBool::new(false);
        if !TOLD.swap(true, Ordering::Relaxed) {
            mp_shared_cb_log(concat!("multiplayer is not in this game: ", $what, "\0").as_ptr() as *const c_char);
        }
    }};
}

// ---- The Multiplayer menu --------------------------------------------------------------------------------------------------------

/// The box the Multiplayer button (or M) opens instead of the network screens (owner, 2026-12-24: multiplayer is not ported; tell the
/// player): title and text. Writable arrays, because the game's own strings are and the box takes `char *`.
pub unsafe fn multiplayer_menu_message() -> (*mut c_char, *mut c_char) {
    static mut TITLE: [u8; 12] = *b"Multiplayer\0";
    static mut TEXT: [u8; 98] = *b"Multiplayer is not part of this version of Summoner. Only the single-player game has been ported.\0";
    (addr_of_mut!(TITLE) as *mut c_char, addr_of_mut!(TEXT) as *mut c_char)
}

macro_rules! menu_states {
    ($($f:ident $sym:literal $name:literal;)*) => { $(
        #[export_name = $sym]
        pub unsafe extern "C" fn $f() {
            log_once!(concat!($name, ": back to the main menu"));
            mp_stub_cb_gameseq_set_state(1);
        }
    )* };
}
// The enter functions of game states 6 and 10 to 14 (gameseq_state_table). GameTick switches again at once, so their frame
// functions do not run; those and the leave functions do nothing.
menu_states! {
    state_mp_charselect_enter "_Z25state_mp_charselect_enterv" "state_mp_charselect_enter";
    state_mp_lobby_enter "_Z20state_mp_lobby_enterv" "state_mp_lobby_enter";
    state6_enter "_Z12state6_enterv" "state6_enter";
    state_mp_gamecreate_enter "_Z25state_mp_gamecreate_enterv" "state_mp_gamecreate_enter";
    state_mp_gamelist_enter "_Z23state_mp_gamelist_enterv" "state_mp_gamelist_enter";
    state14_enter "_Z13state14_enterv" "state14_enter";
}
macro_rules! nothing {
    ($($f:ident $sym:literal $name:literal;)*) => { $( #[export_name = $sym] pub unsafe extern "C" fn $f() {} )* };
}
nothing! {
    state_mp_lobby_frame "_Z20state_mp_lobby_framev" "state_mp_lobby_frame";
    state_mp_lobby_leave "_Z20state_mp_lobby_leavev" "state_mp_lobby_leave";
    state6_frame "_Z12state6_framev" "state6_frame";
    state6_leave "_Z12state6_leavev" "state6_leave";
    state_mp_gamelist_frame "_Z23state_mp_gamelist_framev" "state_mp_gamelist_frame";
    state_mp_gamelist_leave "_Z23state_mp_gamelist_leavev" "state_mp_gamelist_leave";
    state_mp_menu_frame "_Z19state_mp_menu_framev" "state_mp_menu_frame";
    state14_frame "_Z13state14_framev" "state14_frame";
    state14_leave "_Z13state14_leavev" "state14_leave";
}

// ---- Network start-up ----------------------------------------------------------------------------------------------------------------

/// 0x5188d0 nw_init_networking: the connection speed ("slow", "56k", "fast"; anything else counts as none) and its number for the
/// menu, as the C++. Not done: the dial-up test, WSAStartup, the socket. nw_networking_ok and nw_winsock_started stay 0.
#[export_name = "_Z18nw_init_networkingt"]
pub unsafe extern "C" fn nw_init_networking(_port: u16) {
    let speed = addr_of_mut!(nw_connection_speed) as *mut u8;
    for (i, &c) in b"None\0".iter().enumerate() {
        *speed.add(i) = c;
    }
    mp_stub_cb_registry_read(c"ConnectionSpeed".as_ptr(), speed);
    nw_network_status = speed_status(core::ffi::CStr::from_ptr(speed as *const c_char).to_bytes());
    if nw_network_status != 0 {
        log_once!("a connection speed is set, the network is not started");
    }
}
pub fn speed_status(speed: &[u8]) -> i32 {
    [(1, "slow"), (2, "56k"), (3, "fast")].iter().find(|(_, n)| speed.eq_ignore_ascii_case(n.as_bytes())).map_or(0, |s| s.0)
}

/// 0x441560: GameInit reads multi.cfg (the file is still opened, the server names are kept, nobody uses them).
#[export_name = "_Z21pxo_read_config_thunkv"]
pub unsafe extern "C" fn pxo_read_config_thunk() {
    crate::mp_shared::rs_mp_shared_pxo_read_config();
}

// ---- Reached in a single-player game, and doing nothing there -------------------------------------------------------------------

/// 0x4412a0 mp_game_frame (every frame of state 4): returns at its first test, a network game.
#[export_name = "_Z13mp_game_framev"]
pub unsafe extern "C" fn mp_game_frame() {}
/// 0x40acc0: a bare ret, a debug hook left empty.
#[export_name = "_Z23empty_frame_hook_40acc0v"]
pub unsafe extern "C" fn empty_frame_hook_40acc0() {}
/// 0x442380 cmd_disp_rate: refuses everything in a single-player game, its help too.
#[export_name = "_Z13cmd_disp_ratev"]
pub unsafe extern "C" fn cmd_disp_rate() {
    mp_shared_cb_print_to_console(c"This function cannot be used in single player mode.".as_ptr(), 0);
}

// ---- Behind a network game: with a result -----------------------------------------------------------------------------------------

/// 0x519370: 0 when the addresses (and, asked for, the ports) are equal, else -1. net_addr is {ip, port}.
#[export_name = "_Z13nw_addr_equalPKvS0_b"]
pub unsafe extern "C" fn nw_addr_equal(a: *const u32, b: *const u32, check_port: bool) -> i32 {
    if *a == *b && (!check_port || *(a.add(1) as *const u16) == *(b.add(1) as *const u16)) { 0 } else { -1 }
}
/// The claim of the one summon: always ours.
#[export_name = "_Z19mp_summon_try_claimv"]
pub unsafe extern "C" fn mp_summon_try_claim() -> i32 {
    log_once!("mp_summon_try_claim");
    1
}
/// The width of the trade panel's background.
#[export_name = "_Z25itemtrade_get_panel_widthv"]
pub unsafe extern "C" fn itemtrade_get_panel_width() -> i32 {
    (*addr_of_mut!(itemtrade_buttons)).0[0].w
}
macro_rules! key_frames {
    ($($f:ident $sym:literal $name:literal;)*) => { $(
        /// A screen's frame: the key goes on unused.
        #[export_name = $sym]
        pub unsafe extern "C" fn $f(key: i32) -> i32 {
            log_once!($name);
            key
        }
    )* };
}
key_frames! {
    chat_input_frame "_Z16chat_input_framei" "chat_input_frame";
    pxochat_frame "_Z13pxochat_framei" "pxochat_frame";
    gamelist_frame "_Z14gamelist_framei" "gamelist_frame";
    mp_charselect_frame "_Z19mp_charselect_framei" "mp_charselect_frame";
    gamecreate_frame "_Z16gamecreate_framei" "gamecreate_frame";
    mp_levelselect_frame "_Z20mp_levelselect_framei" "mp_levelselect_frame";
    itemtrade_frame "_Z15itemtrade_framei" "itemtrade_frame";
}
macro_rules! whole_screen {
    ($($f:ident $sym:literal $name:literal;)*) => { $(
        /// The C++ returns true: the screen covers everything.
        #[export_name = $sym]
        pub unsafe extern "C" fn $f(_x: i32, _y: i32) -> bool {
            true
        }
    )* };
}
whole_screen! {
    charselect_mouse_in_panel "_Z25charselect_mouse_in_panelii" "charselect_mouse_in_panel";
    gamecreate_mouse_in_panel "_Z25gamecreate_mouse_in_panelii" "gamecreate_mouse_in_panel";
    gamelist_mouse_in_panel "_Z23gamelist_mouse_in_panelii" "gamelist_mouse_in_panel";
    levelselect_mouse_in_panel "_Z26levelselect_mouse_in_panelii" "levelselect_mouse_in_panel";
    pxochat_mouse_in_panel "_Z22pxochat_mouse_in_panelii" "pxochat_mouse_in_panel";
}

// ---- Behind a network game: nothing to answer (0) ----------------------------------------------------------------------------------

// Each with the arguments and the result of the C++ function it stands for (2026-12-25; before, all of them took nothing and returned a usize).
macro_rules! network_only {
    ($($f:ident $sym:literal $name:literal ($($t:ty),*) $(-> $r:ty = $v:expr)?;)*) => { $(
        #[export_name = $sym]
        pub unsafe extern "C" fn $f($(_: $t),*) $(-> $r)? {
            log_once!($name);
            $($v)?
        }
    )* };
}
network_only! {
    door_find_by_mesh "_Z17door_find_by_meshiii" "door_find_by_mesh" (i32, i32, i32);
    door_pick_by_mesh "_Z17door_pick_by_meshii" "door_pick_by_mesh" (i32, i32);
    container_lockpick "_Z18container_lockpickii" "container_lockpick" (i32, i32);
    container_request_open "_Z22container_request_openii" "container_request_open" (i32, i32);
    container_spawn_loot "_Z20container_spawn_lootiPP8item_objifPK7vector3" "container_spawn_loot" (i32, *mut *mut c_void, i32, f32, *const c_void);
    container_take_gold_server "_Z26container_take_gold_serverii" "container_take_gold_server" (i32, i32);
    mp_broadcast_container_gold "_Z27mp_broadcast_container_goldii" "mp_broadcast_container_gold" (i32, i32);
    mp_send_container_close "_Z23mp_send_container_closeiiiPP8item_objPb" "mp_send_container_close" (i32, i32, i32, *mut *mut c_void, *mut bool);
    mp_send_container_open "_Z22mp_send_container_openii" "mp_send_container_open" (i32, i32);
    mp_player_disconnected "_Z22mp_player_disconnectedib" "mp_player_disconnected" (i32, bool);
    mp_player_file_load "_Z19mp_player_file_loadP9CharacterPKc" "mp_player_file_load" (*mut c_void, *const c_char) -> i32 = 0;
    mp_broadcast_summon_handle "_Z26mp_broadcast_summon_handlei" "mp_broadcast_summon_handle" (i32);
    mp_send_cast_anim "_Z17mp_send_cast_animP9Characterib" "mp_send_cast_anim" (*mut c_void, i32, bool);
    mp_send_summon_quick "_Z20mp_send_summon_quicki" "mp_send_summon_quick" (i32);
    mp_spell_cast_sync "_Z18mp_spell_cast_syncP18spell_cast_request" "mp_spell_cast_sync" (*mut c_void);
    mp_summon_claim_release "_Z23mp_summon_claim_releasev" "mp_summon_claim_release" ();
    mp_summon_map_handle "_Z20mp_summon_map_handlei" "mp_summon_map_handle" (i32);
    mp_send_it_rqst "_Z15mp_send_it_rqstP6Player" "mp_send_it_rqst" (*mut c_void);
    charselect_leave "_Z16charselect_leavev" "charselect_leave" ();
    mp_charselect_draw "_Z18mp_charselect_drawv" "mp_charselect_draw" ();
    mp_charselect_init "_Z18mp_charselect_initv" "mp_charselect_init" ();
    gamecreate_draw "_Z15gamecreate_drawv" "gamecreate_draw" ();
    gamecreate_init "_Z15gamecreate_initv" "gamecreate_init" ();
    gamecreate_leave "_Z16gamecreate_leavev" "gamecreate_leave" ();
    gamelist_draw "_Z13gamelist_drawv" "gamelist_draw" ();
    gamelist_init "_Z13gamelist_initv" "gamelist_init" ();
    gamelist_leave "_Z14gamelist_leavev" "gamelist_leave" ();
    itemtrade_draw "_Z14itemtrade_drawv" "itemtrade_draw" ();
    itemtrade_init "_Z14itemtrade_initv" "itemtrade_init" ();
    itemtrade_leave "_Z15itemtrade_leavev" "itemtrade_leave" ();
    itemtrade_mouse_in_panel "_Z24itemtrade_mouse_in_panelii" "itemtrade_mouse_in_panel" (i32, i32) -> bool = false;
    levelselect_leave "_Z17levelselect_leavev" "levelselect_leave" ();
    mp_levelselect_draw "_Z19mp_levelselect_drawv" "mp_levelselect_draw" ();
    mp_levelselect_init "_Z19mp_levelselect_initv" "mp_levelselect_init" ();
    elevator_popup_frame "_Z20elevator_popup_framev" "elevator_popup_frame" ();
    ui_screen_stop_player "_Z21ui_screen_stop_playerv" "ui_screen_stop_player" ();
    chat_draw "_Z9chat_drawv" "chat_draw" ();
    pxochat_draw "_Z12pxochat_drawv" "pxochat_draw" ();
    pxochat_init "_Z12pxochat_initv" "pxochat_init" ();
    pxochat_leave_thunk "_Z19pxochat_leave_thunkv" "pxochat_leave_thunk" ();
    mp_send_equip_item "_Z18mp_send_equip_itemP9Characterii" "mp_send_equip_item" (*mut c_void, i32, i32);
    mp_send_unequip_item "_Z20mp_send_unequip_itemP9Characteri" "mp_send_unequip_item" (*mut c_void, i32);
    mp_remove_player "_Z16mp_remove_playerP9mp_playeri" "mp_remove_player" (*mut c_void, i32);
    mp_change_level "_Z15mp_change_leveli" "mp_change_level" (i32);
    mp_broadcast_ai_disable "_Z23mp_broadcast_ai_disableP9Characterii" "mp_broadcast_ai_disable" (*mut c_void, i32, i32);
    mp_broadcast_ap "_Z15mp_broadcast_apP9Characters" "mp_broadcast_ap" (*mut c_void, i16);
    mp_broadcast_hp "_Z15mp_broadcast_hpP9Characteri" "mp_broadcast_hp" (*mut c_void, i32);
    mp_broadcast_status_add "_Z23mp_broadcast_status_addP9Characteriiifi" "mp_broadcast_status_add" (*mut c_void, i32, i32, i32, f32, i32);
    mp_broadcast_status_cure "_Z24mp_broadcast_status_cureP9Characterib" "mp_broadcast_status_cure" (*mut c_void, i32, bool);
    mp_broadcast_xp "_Z15mp_broadcast_xpP9Characteri" "mp_broadcast_xp" (*mut c_void, i32);
    mp_respawn_and_notify "_Z21mp_respawn_and_notifyi" "mp_respawn_and_notify" (i32);
    mp_send_character_skills "_Z24mp_send_character_skillsP9Character" "mp_send_character_skills" (*mut c_void);
    mp_send_new_path "_Z16mp_send_new_pathP9Character" "mp_send_new_path" (*mut c_void);
    mp_send_obj_update "_Z18mp_send_obj_updateP9Characteri" "mp_send_obj_update" (*mut c_void, i32);
    mp_broadcast_packet_buffered "_Z28mp_broadcast_packet_bufferedPhib" "mp_broadcast_packet_buffered" (*mut u8, i32, bool);
    mp_broadcast_packet "_Z19mp_broadcast_packetPhib" "mp_broadcast_packet" (*mut u8, i32, bool);
    mp_forward_cur_packet_buffered "_Z30mp_forward_cur_packet_bufferedPv" "mp_forward_cur_packet_buffered" (*mut c_void);
    multi_send_packet_buffered "_Z26multi_send_packet_bufferedPhiP9mp_playerb" "multi_send_packet_buffered" (*mut u8, i32, *mut c_void, bool);
    multi_send_packet "_Z17multi_send_packetPhiP9mp_playerb" "multi_send_packet" (*mut u8, i32, *mut c_void, bool);
    character_xp_death_penalty "_Z26character_xp_death_penaltyP9Character" "character_xp_death_penalty" (*mut c_void);
    mp_level_start "_Z14mp_level_startv" "mp_level_start" ();
    mp_set_local_status "_Z19mp_set_local_statusi" "mp_set_local_status" (i32);
    multi_do_frame "_Z14multi_do_framev" "multi_do_frame" ();
    multi_process_client_status "_Z27multi_process_client_statusP9mp_playerb" "multi_process_client_status" (*mut c_void, bool);
    multi_set_netgame_state "_Z23multi_set_netgame_stateb" "multi_set_netgame_state" (bool);
    mp_send_character_attack "_Z24mp_send_character_attackP9Character" "mp_send_character_attack" (*mut c_void);
    mp_send_character_walk "_Z22mp_send_character_walkP9Characterb" "mp_send_character_walk" (*mut c_void, bool);
    mp_send_swi_2dir "_Z16mp_send_swi_2dirv" "mp_send_swi_2dir" ();
    mp_send_swi_boss "_Z16mp_send_swi_bossP9Characterii" "mp_send_swi_boss" (*mut c_void, i32, i32);
    mp_send_swi_hide "_Z16mp_send_swi_hideP9Character" "mp_send_swi_hide" (*mut c_void);
    mp_send_swi_ndir "_Z16mp_send_swi_ndirv" "mp_send_swi_ndir" ();
    mp_send_swi_sneak "_Z17mp_send_swi_sneakP9Character" "mp_send_swi_sneak" (*mut c_void);
}

