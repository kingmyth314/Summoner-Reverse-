//! game/spells.cpp's start-up objects (round 13 stage 2, data_a; src/rust/notes/data-hand-data_a.md): the spell string pool (it allocates) and one console command, in the unit's definition order.
//! Called from the unit's STARTUP_SLOT under RUST_DATA_<GROUP>_HAND. Not original code.
use super::*;

extern "C" {
    static mut spell_string_pool: [u64; 3];
    static mut ccmd_summon: ConsoleCommand;
    #[link_name = "rs_spells_cmd_summon"]
    fn cmd_summon();
}

#[no_mangle]
pub unsafe extern "C" fn rs_startup_spells() {
    startup_c_string_pool_size(&raw mut spell_string_pool as *mut c_void, 0x3000); // StringPool(0x3000)
    console_command(&raw mut ccmd_summon, c"summon", c"Summon a creature", cmd_summon);
}
