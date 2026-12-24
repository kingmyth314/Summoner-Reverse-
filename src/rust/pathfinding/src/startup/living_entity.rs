//! game/living_entity.cpp's start-up objects (round 13, data_c), in the unit's definition order: the two list heads (Characters,
//! built by their C++ constructor: a virtual table), then six console commands. spell_cooldowns and spell_global_timers have a constant
//! start value (data/party/hand_game_living_entity.rs).
use super::*;

extern "C" {
    #[link_name = "rs_ctor_Character"] fn startup_c_character(p: *mut core::ffi::c_void);
    static mut living_list: [u8; 2088];
    static mut living_list_inactive: [u8; 2088];
    static mut ccmd_immortal: ConsoleCommand;
    static mut ccmd_health: ConsoleCommand;
    static mut ccmd_chance_gold: ConsoleCommand;
    static mut ccmd_kill_summon: ConsoleCommand;
    static mut ccmd_no_resist: ConsoleCommand;
    static mut ccmd_Spell_ap: ConsoleCommand;
    #[link_name = "rs_char_harm_cmd_immortal"]
    fn cmd_immortal();
    #[link_name = "rs_char_harm_cmd_health"]
    fn cmd_health();
    #[link_name = "rs_char_records_cmd_chance_gold"]
    fn cmd_chance_gold();
    #[link_name = "rs_char_harm_cmd_kill_summon"]
    fn cmd_kill_summon();
    #[link_name = "rs_char_harm_cmd_no_resist"]
    fn cmd_no_resist();
    #[link_name = "rs_char_harm_cmd_Spell_ap"]
    fn cmd_Spell_ap();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_living_entity() {
    startup_c_character((&raw mut living_list) as *mut core::ffi::c_void);
    startup_c_character((&raw mut living_list_inactive) as *mut core::ffi::c_void);
    console_command(&raw mut ccmd_immortal, c"immortal", c"Toggles Players_immortal", cmd_immortal);
    console_command(&raw mut ccmd_health, c"health", c"Sets the percentage health for the debug object", cmd_health);
    console_command(&raw mut ccmd_chance_gold, c"chance_gold", c"Sets Chance_to_drop_gold", cmd_chance_gold);
    console_command(&raw mut ccmd_kill_summon, c"kill_summon", c"kills off friendly summoned creature", cmd_kill_summon);
    console_command(&raw mut ccmd_no_resist, c"no_resist", c"Toggles No_resist", cmd_no_resist);
    console_command(&raw mut ccmd_Spell_ap, c"Spell_ap", c"Toggles Use_spell_ap", cmd_Spell_ap);
}

/// The character pool (living_entity_pool, 0x8ed980): its records in index order, as the C++ array's initialiser does. Its own slot,
/// before rs_startup_living_entity, only under link-build --retire characters (round 15, 2026-12-23); without it the C++ object
/// characters_pool_lifetime does this at the same place.
#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn rs_startup_living_entity_pool() {
    use crate::characters::{living_entity_pool, CHAR_SIZE, MAX_LIVING_ENTITIES};
    let pool = (&raw mut living_entity_pool) as *mut u8;
    for i in 0..MAX_LIVING_ENTITIES {
        startup_c_character(pool.add(i * CHAR_SIZE) as *mut core::ffi::c_void);
    }
}
