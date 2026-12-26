//! Round 12 of the parallel Rust port (2026-12-20): the module console_saves: the console's machinery
//! (`process_command`, `execute_command_line`, `cmd_script`), the console commands that stayed C++ in their units
//! (ai, combat, pathfinding, the AI's movement, the camera, the cutscenes, character instances, 3D, movement,
//! characterinfo's `levelchars`), `level_create_world_effects`, and (with helper_a's devices) the savegame file
//! functions, the save slots and the automap labels. Notes: src/rust/notes/console_saves.md.
//!
//! Data stays C++'s: the console's globals and the commands' variables are read and written as the C++ globals;
//! console.cpp's tokenizer statics come through `console_saves_console_statics`. Calls out of the module go through the
//! glue's `console_saves_cb_*` shims (modern/rust_console_saves.cpp) or the C runtime.
//!
//! `execute_command_line` is split around its `setjmp`, which stays in the glue: `rs_console_saves_ecl_begin` is the
//! part before it, `rs_console_saves_ecl_run` the part after. `process_command`'s error exit is the glue's
//! `console_saves_cb_error_jump` (the CRT longjmp back to that setjmp): every Rust frame it unwinds owns nothing to drop.
#![cfg(not(test))] // it calls C names (cargo test links no C++: src/rust/notes/devices.md)
#![allow(non_upper_case_globals, non_snake_case, static_mut_refs, clippy::missing_safety_doc)]

use alloc::ffi::CString;
use core::ffi::{c_char, c_int, c_void, CStr};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileA, DeleteFileA, FlushFileBuffers, MoveFileExA, MOVEFILE_REPLACE_EXISTING, OPEN_EXISTING};
use windows_sys::Win32::System::Threading::Sleep;

// The functions, in the order of the glue's names (engine/rust/console_saves_rust.h, CS_*).
pub const F_PROCESS_COMMAND: usize = 0;
pub const F_EXECUTE_COMMAND_LINE: usize = 1;
pub const F_CMD_SCRIPT: usize = 5;
pub const F_CMD_AI_STATE: usize = 8;
pub const F_CMD_PAUSE_AI: usize = 9;
pub const F_CMD_AI_WANDER: usize = 10;
pub const F_CMD_AI_FRAME_UPDATE_RATE: usize = 11;
pub const F_CMD_SLOWDOWN_SCALER: usize = 12;
pub const F_CMD_ATTACK_POINT: usize = 13;
pub const F_CMD_OFFENSE_POINT: usize = 14;
pub const F_CMD_LEVELCHARS: usize = 15;
pub const F_CMD_BLOODSPOTS: usize = 16;
pub const F_CMD_DEATH: usize = 17;
pub const F_CMD_SUPER_POWER: usize = 18;
pub const F_CMD_PRECALC_VIS_METHOD: usize = 19;
pub const F_CMD_TURN_ANIMS: usize = 20;
pub const F_CMD_TURN_SCALER: usize = 21;
pub const F_CMD_GEOM_AVOID: usize = 22;
pub const F_CMD_MLOOK_SENSITIVITY: usize = 23;
pub const F_CMD_ZOOM_LIMIT: usize = 24;
pub const F_CMD_PLAY_CUTSCENE: usize = 25;
pub const F_CMD_PLAY_AND_LOAD_CUTSCENE: usize = 26;
pub const F_CMD_HIGH_LOD: usize = 27;
pub const F_CMD_FAR_MIN: usize = 28;
pub const F_CMD_FAR_MAX: usize = 29;
pub const F_CMD_ZMULT: usize = 30;
pub const F_CMD_ZMAX: usize = 31;
pub const F_CMD_MOVEMENT_VEL_CHANGE: usize = 32;
pub const F_LEVEL_CREATE_WORLD_EFFECTS: usize = 40;
pub const F_COUNT: usize = 45;

rs_counters!(rs_console_saves_counters, ConsoleSavesCounters, F_COUNT);


// vsdk/os/console.h
const ARG_NONE: u32 = 0x01;
const ARG_STRING: u32 = 0x02;
const ARG_QUOTED: u32 = 0x04;
const ARG_INT: u32 = 0x08;
const ARG_FLOAT: u32 = 0x10;
const ARG_HEX: u32 = 0x20;
const ARG_TRUE: u32 = 0x40;
const ARG_FALSE: u32 = 0x80;
const ARG_PLUS: u32 = 0x100;
const ARG_MINUS: u32 = 0x200;
const ARG_COMMA: u32 = 0x400;
const TOKEN_END: c_int = 0;
const TOKEN_WORD: c_int = 1;
const TOKEN_QUOTED: c_int = 3;
const CHAR_DIGIT: c_int = 4;
const NUM_AI_STATES: usize = 13;
const NUM_SPECIES_TABLE: c_int = 223;

/// console_command (vsdk/os/console.h; 0x18 bytes in the 64-bit build).
#[repr(C)]
pub struct console_command {
    pub name: *const c_char,
    pub description: *const c_char,
    pub callback: Option<unsafe extern "C" fn()>,
}
const _: () = assert!(core::mem::size_of::<console_command>() == 0x18);

/// level_effect (levelscripts/level_scripts.h; 0x28 bytes in both builds).
#[repr(C)]
pub struct level_effect {
    pub name: [c_char; 0x20],
    pub handle: c_int,
    pub flag: bool,
    pub _pad25: [u8; 3],
}
const _: () = assert!(core::mem::size_of::<level_effect>() == 0x28);

/// console.cpp's statics (engine/rust/console_saves_rust.h, console_saves_console_vars).
#[repr(C)]
pub struct ConsoleVars {
    pub command_line_cursor: *mut *const c_char,
    pub token: *mut c_char,
    pub token_write_ptr: *mut *mut c_char,
    pub token_type: *mut c_int,
    pub char_types: *mut c_int,
    pub current_char: *mut c_char,
    pub lowercase_token: *mut c_char,
    pub error_jmp: *mut c_void,
}

extern "C" {
    // vsdk/os/console.cpp
    static mut calling_a_command_function: c_int;
    static mut doing_help_for_comand: c_int;
    static mut checking_status_for_command: c_int;
    static mut debug_command_prefixed: c_int;
    static mut arg_type: u32;
    static mut next_arg: [c_char; 256];
    static mut original_arg: [c_char; 256];
    static mut command_argument_int: c_int;
    static mut command_argument_float: f32;
    static mut rest_of_command_line: *const c_char;
    static mut current_command_count: c_int;
    static mut Console_commands: [*mut console_command; 300];
    // game/unnamed_dialogue_table_0x4feb50.cpp
    static mut string_buffer: [c_char; 0x200];
    // The commands' variables.
    static mut ai_frame_update_rate: c_int;
    static mut slowdown_scaler: f32;
    static mut Ai_attack_point: c_int;
    static mut Ai_offense_point: c_int;
    static mut Ai_paused: u8;
    static mut Ai_path_wandering_enabled: u8;
    static ai_state_names: [*const c_char; NUM_AI_STATES];
    static mut world_mouse_target_handle: c_int;
    static mut Bloodspots: u8;
    static mut Debug_death: u8;
    static mut Super_power: u8;
    static mut Precalc_vis_method: u8;
    static mut Use_turn_anims: u8;
    static mut turn_scaler: f32;
    static mut camera_zoom_max: f32;
    static mut Camera_geometry_avoidance: u8;
    static mut mlook_sensitivity: f32;
    static mut High_lod: u8;
    static mut Gr_far_min: f32;
    static mut Gr_far_max: f32;
    static mut Gr_3d_zmult: f32;
    static mut Gr_3d_zmax: f32;
    static mut Allow_movement_vel_change: u8;
    static mut path_root: c_int;
    static mut level_effect_count: c_int;
    static mut level_effects: [level_effect; 1];

    // console.cpp's tokenizer (C names under RUST_CONSOLE_SAVES).
    fn console_saves_console_statics(v: *mut ConsoleVars);
    #[link_name = "rs_engine_misc_get_token"] fn console_saves_get_token();
    #[link_name = "rs_engine_misc_set_command_line"] fn console_saves_set_command_line(line: *mut c_char);

    // The shims (modern/rust_console_saves.cpp).
    #[link_name = "rs_console_saves_process_command"] fn console_saves_cb_process_command(arg_types: c_int);
    fn console_saves_cb_error_jump() -> !;
    #[link_name = "rs_engine_misc_load_script"] fn console_saves_cb_load_script(name: *const c_char);
    fn console_saves_cb_num_target_points(c: *mut c_void) -> c_int;
    fn console_saves_cb_set_mode(c: *mut c_void, mode: c_int, sub: c_int) -> c_int;
    #[link_name = "rs_cutscene_play"] fn console_saves_cb_cutscene_play(name: *const c_char);
    #[link_name = "rs_cutscene_change_level_for"] fn console_saves_cb_cutscene_change_level_for(name: *const c_char);
    fn console_saves_cb_level_filename() -> *const c_char;
    fn console_saves_cb_level_script_name() -> *const c_char;
    fn console_saves_cb_date_text() -> *const c_char;
    fn console_saves_cb_living_head() -> *mut c_void;
    fn console_saves_cb_living_next(c: *mut c_void) -> *mut c_void;
    fn console_saves_cb_char_species(c: *mut c_void) -> c_int;
    fn console_saves_cb_species_entry(i: c_int, name: *mut *const c_char) -> c_int;
    #[link_name = "rs_fx_fx_create_world"] fn console_saves_cb_fx_create_world(name: *const c_char, flag: bool) -> c_int;

    // The C runtime.
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> c_int;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strstr(s: *const c_char, t: *const c_char) -> *mut c_char;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn memmove(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;
}
#[inline(always)]
unsafe fn console_saves_cb_print_to_console(text: *const c_char, flags: c_int) { crate::engine_misc::console::rs_engine_misc_print_to_console(text.cast(), flags) }
#[inline(always)]
unsafe fn console_saves_cb_living_from_handle(h: c_int) -> *mut c_void { crate::objects::rs_living_from_handle(h).cast() }
#[inline(always)]
unsafe fn console_saves_cb_file_get_full_dir(path_id: c_int, out: *mut c_char) -> *mut c_char { crate::vfile::rs_vfile_file_get_full_dir(path_id, out.cast()).cast() }
use crate::glue::cfmt::{atof, atoi, fprintf, sprintf, strtol};

static mut CV: ConsoleVars = ConsoleVars {
    command_line_cursor: null_mut(),
    token: null_mut(),
    token_write_ptr: null_mut(),
    token_type: null_mut(),
    char_types: null_mut(),
    current_char: null_mut(),
    lowercase_token: null_mut(),
    error_jmp: null_mut(),
};
#[inline(always)]
unsafe fn cv() -> &'static ConsoleVars {
    if CV.token.is_null() {
        console_saves_console_statics(addr_of_mut!(CV));
    }
    &*addr_of!(CV)
}

#[inline(always)]
unsafe fn sb() -> *mut c_char {
    addr_of_mut!(string_buffer) as *mut c_char
}
#[inline(always)]
unsafe fn na() -> *mut c_char {
    addr_of_mut!(next_arg) as *mut c_char
}
#[inline(always)]
unsafe fn pr(s: *const c_char) {
    console_saves_cb_print_to_console(s, 0);
}
#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

// ---- process_command (0x50a5b0) ---------------------------------------------------------------------------------

/// Parses the next argument into original_arg / next_arg and sets arg_type; when none of arg_types' bits is set it
/// reports the error and jumps back into execute_command_line (the glue's setjmp).
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_process_command(arg_types: c_int) {
    count(F_PROCESS_COMMAND); { ARG_ERROR = false; }
    let v = cv();
    console_saves_get_token();
    rest_of_command_line = *v.command_line_cursor;
    strcpy(addr_of_mut!(original_arg) as *mut c_char, v.token);
    strcpy(na(), v.lowercase_token);
    if debug_command_prefixed != 0 {
        sprintf!(sb(), c"next arg is '%s', was originally '%s'\n".as_ptr(), na(), addr_of!(original_arg) as *const c_char);
        pr(sb());
        pr(c"Rest of the command line is ".as_ptr());
        pr(rest_of_command_line);
        pr(c"\n".as_ptr());
    }

    let tt = *v.token_type;
    arg_type = if tt == TOKEN_END {
        ARG_NONE
    } else if tt == TOKEN_WORD {
        ARG_STRING
    } else if tt == TOKEN_QUOTED {
        ARG_QUOTED
    } else {
        ARG_STRING
    };

    if arg_type & ARG_QUOTED != 0 {
        let len = strlen(na()) as c_int;
        memmove(na() as *mut c_void, na().add(1) as *const c_void, (len - 2) as isize as usize);
        *na().offset((len - 2) as isize) = 0;
        arg_type = ARG_STRING;
    }

    if arg_type & ARG_STRING != 0 {
        let len = strlen(na()) as c_int;
        let mut digits: c_int = 0;
        for i in 0..len {
            let ch = *na().offset(i as isize) as u8;
            if *v.char_types.add(ch as usize) == CHAR_DIGIT {
                digits += 1;
            }
        }
        if digits == len {
            arg_type |= ARG_FLOAT;
            command_argument_float = atof(na()) as f32;
            if strchr(na(), b'.' as c_int).is_null() {
                arg_type |= ARG_INT;
                command_argument_int = atoi(na());
            }
        } else if *na() == b'0' as c_char && *na().add(1) == b'x' as c_char {
            let mut end: *mut c_char = null_mut();
            let value = strtol(na(), &mut end, 0);
            if *end == 0 {
                arg_type |= ARG_HEX | ARG_INT;
                command_argument_int = value;
            }
        }

        if debug_command_prefixed != 0 {
            if arg_type & ARG_FLOAT != 0 {
                sprintf!(sb(), c"Found float number! %f\n".as_ptr(), w(command_argument_float));
                pr(sb());
            }
            if arg_type & ARG_INT != 0 {
                // MODERN_BUILD: the int as an int.
                sprintf!(sb(), c"Found int number! %d\n".as_ptr(), command_argument_int);
                pr(sb());
            }
            if arg_type & ARG_HEX != 0 {
                sprintf!(sb(), c"Found hex number! %x\n".as_ptr(), command_argument_int);
                pr(sb());
            }
        }

        if _stricmp(na(), c"on".as_ptr()) == 0 {
            arg_type |= ARG_TRUE;
        }
        if _stricmp(na(), c"true".as_ptr()) == 0 {
            arg_type |= ARG_TRUE;
        }
        if _stricmp(na(), c"off".as_ptr()) == 0 {
            arg_type |= ARG_FALSE;
        }
        if _stricmp(na(), c"false".as_ptr()) == 0 {
            arg_type |= ARG_FALSE;
        }
        if _stricmp(na(), c"+".as_ptr()) == 0 {
            arg_type |= ARG_PLUS;
        }
        if _stricmp(na(), c"-".as_ptr()) == 0 {
            arg_type |= ARG_MINUS;
        }
        if _stricmp(na(), c",".as_ptr()) == 0 {
            arg_type |= ARG_COMMA;
        }
    }

    if arg_type & ARG_INT != 0 {
        if command_argument_int != 0 {
            arg_type |= ARG_TRUE;
        } else {
            arg_type |= ARG_FALSE;
        }
    }

    if (arg_types as u32) & arg_type == 0 {
        if arg_type & ARG_NONE != 0 && (arg_types as u32) & ARG_NONE == 0 {
            pr(c"Error: Not enough parameters.\n".as_ptr());
        } else {
            sprintf!(sb(), c"Error: '%s' invalid type\n".as_ptr(), na());
            pr(sb());
        }
         { ARG_ERROR = true; }
    }
}

// ---- execute_command_line (0x50a210), split around the glue's setjmp ------------------------------------------------

/// The part before the setjmp: -1 for an empty or too long line, else 0 with the line copied into the glue's buffer
/// (which rest_of_command_line points into, as the original's local).
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_ecl_begin(line: *const c_char, buf: *mut c_char) -> c_int {
    count(F_EXECUTE_COMMAND_LINE);
    if strlen(line) < 1 || strlen(line) >= 255 {
        return -1;
    }
    strcpy(buf, line);
    debug_command_prefixed = 0;
    rest_of_command_line = buf;
    console_saves_set_command_line(buf);
    0
}

/// The part after the setjmp (mode 0 call, 1 "?" status, 2 help).
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_ecl_run() -> c_int {
    let mut mode = 0;
    console_saves_cb_process_command(-1);
    if _stricmp(na(), c"debug".as_ptr()) == 0 {
        debug_command_prefixed = 1;
        pr(c"Command line:".as_ptr());
        pr(rest_of_command_line);
        console_saves_cb_process_command(-1);
    }
    if _stricmp(na(), c"?".as_ptr()) == 0 {
        mode = 1;
        console_saves_cb_process_command(-1);
        if arg_type & ARG_NONE != 0 {
            return 0;
        }
    }
    if _stricmp(na(), c"help".as_ptr()) == 0 || _stricmp(na(), c"man".as_ptr()) == 0 {
        mode = 2;
        console_saves_cb_process_command(-1);
        if arg_type & ARG_NONE != 0 {
            return 0;
        }
    }
    if !strstr(rest_of_command_line, c"?".as_ptr()).is_null() {
        mode = 2;
    }

    if arg_type & ARG_STRING == 0 {
        sprintf!(sb(), c"Invalid keyword '%s'\n".as_ptr(), na());
        pr(sb());
        return -1;
    }
    if debug_command_prefixed != 0 {
        sprintf!(sb(), c"Searching for command '%s'\n".as_ptr(), na());
        pr(sb());
    }

    let mut i: c_int = 0;
    while i < current_command_count {
        let c = Console_commands[i as usize];
        if _stricmp(na(), (*c).name) == 0 {
            if mode == 0 {
                if debug_command_prefixed != 0 {
                    sprintf!(sb(), c"Calling function '%s'\n".as_ptr(), na());
                    pr(sb());
                }
                doing_help_for_comand = 0;
                calling_a_command_function = 1;
                checking_status_for_command = 1;
            } else if mode == 1 {
                if debug_command_prefixed != 0 {
                    sprintf!(sb(), c"Checking status for '%s'\n".as_ptr(), na());
                    pr(sb());
                }
                calling_a_command_function = 0;
                doing_help_for_comand = 0;
                checking_status_for_command = 1;
            } else {
                if debug_command_prefixed != 0 {
                    sprintf!(sb(), c"Doing help for '%s'\n".as_ptr(), na());
                    pr(sb());
                }
                calling_a_command_function = 0;
                doing_help_for_comand = 1;
                checking_status_for_command = 0;
            }

            if let Some(f) = (*Console_commands[i as usize]).callback {
                f(); if rs_console_saves_arg_error() { ARG_ERROR = false; return -1; }
            } else {
                // The C++ calls through a null pointer (no registered command has one).
                core::hint::black_box(0);
            }

            if mode == 0 {
                console_saves_cb_process_command(-1);
                if arg_type & ARG_NONE == 0 {
                    sprintf!(sb(), c"Ignoring the unused command line tail '%s %s'\n".as_ptr(),
                            addr_of!(original_arg) as *const c_char, rest_of_command_line);
                    pr(sb());
                }
            }
            return 0;
        }
        i += 1;
    }

    sprintf!(sb(), c"Unknown command '%s'\n".as_ptr(), na());
    pr(sb());
    -1
}

// ---- cmd_script (0x50ac60) --------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_script() {
    count(F_CMD_SCRIPT);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_STRING as c_int); console_stop!();
        if strlen(na()) != 0 {
            console_saves_cb_load_script(na());
        } else {
            doing_help_for_comand = 1;
            pr(c"Usage: script <scriptfilename>\n".as_ptr());
            return;
        }
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: script <scriptfilename>\n".as_ptr());
    }
}

// ---- The console's command macros ------------------------------------------------------------------------------

/// The bool command macro: help, then status.
unsafe fn bool_command(var: *mut u8, name: &core::ffi::CStr, var_name: &core::ffi::CStr) {
    if calling_a_command_function != 0 {
        console_saves_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as c_int); console_stop!();
        if arg_type & ARG_TRUE != 0 {
            *var = 1;
        } else if arg_type & ARG_FALSE != 0 {
            *var = 0;
        } else if arg_type & ARG_NONE != 0 {
            *var ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        sprintf!(sb(), c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(),
                name.as_ptr(), var_name.as_ptr());
        pr(sb());
    }
    if checking_status_for_command != 0 {
        let t = if *var != 0 { c"TRUE" } else { c"FALSE" };
        sprintf!(sb(), c"%s is %s\n".as_ptr(), name.as_ptr(), t.as_ptr());
        pr(sb());
    }
}

/// The float command macro of 3D (help, then status "%s is %f").
unsafe fn float_command(var: *mut f32, name: &core::ffi::CStr, var_name: &core::ffi::CStr) {
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_FLOAT as c_int); console_stop!();
        *var = command_argument_float;
    }
    if doing_help_for_comand != 0 {
        sprintf!(sb(), c"Usage: %s [float]\nSets %s to the specified value.\n".as_ptr(), name.as_ptr(), var_name.as_ptr());
        pr(sb());
    }
    if checking_status_for_command != 0 {
        sprintf!(sb(), c"%s is %f\n".as_ptr(), name.as_ptr(), w(*var));
        pr(sb());
    }
}

/// The hand-written float commands: status ("<fmt>" with the value), then the help line.
unsafe fn scaler_command(var: *mut f32, status_fmt: &core::ffi::CStr, help: &core::ffi::CStr) {
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_FLOAT as c_int); console_stop!();
        *var = command_argument_float;
    }
    if checking_status_for_command != 0 {
        sprintf!(sb(), status_fmt.as_ptr(), w(*var));
        pr(sb());
    }
    if doing_help_for_comand != 0 {
        pr(help.as_ptr());
    }
}

macro_rules! bool_cmd {
    ($fn:ident, $f:expr, $var:ident, $name:literal, $vname:literal) => {
        #[no_mangle]
        pub unsafe extern "C" fn $fn() {
            count($f);
            bool_command(addr_of_mut!($var), $name, $vname);
        }
    };
}
macro_rules! float_cmd {
    ($fn:ident, $f:expr, $var:ident, $name:literal, $vname:literal) => {
        #[no_mangle]
        pub unsafe extern "C" fn $fn() {
            count($f);
            float_command(addr_of_mut!($var), $name, $vname);
        }
    };
}

bool_cmd!(rs_console_saves_cmd_pause_ai, F_CMD_PAUSE_AI, Ai_paused, c"pause_ai", c"Ai_paused");
bool_cmd!(rs_console_saves_cmd_ai_wander, F_CMD_AI_WANDER, Ai_path_wandering_enabled, c"ai_wander", c"Ai_path_wandering_enabled");
bool_cmd!(rs_console_saves_cmd_bloodspots, F_CMD_BLOODSPOTS, Bloodspots, c"bloodspots", c"Bloodspots");
bool_cmd!(rs_console_saves_cmd_death, F_CMD_DEATH, Debug_death, c"death", c"Debug_death");
bool_cmd!(rs_console_saves_cmd_Super_power, F_CMD_SUPER_POWER, Super_power, c"Super_power", c"Super_power");
bool_cmd!(rs_console_saves_cmd_precalc_vis_method, F_CMD_PRECALC_VIS_METHOD, Precalc_vis_method, c"precalc_vis_method", c"Precalc_vis_method");
bool_cmd!(rs_console_saves_cmd_Turn_anims, F_CMD_TURN_ANIMS, Use_turn_anims, c"Turn_anims", c"Use_turn_anims");
bool_cmd!(rs_console_saves_cmd_geom_avoid, F_CMD_GEOM_AVOID, Camera_geometry_avoidance, c"geom_avoid", c"Camera_geometry_avoidance");
bool_cmd!(rs_console_saves_cmd_high_lod, F_CMD_HIGH_LOD, High_lod, c"high_lod", c"High_lod");
bool_cmd!(rs_console_saves_cmd_movement_vel_change, F_CMD_MOVEMENT_VEL_CHANGE, Allow_movement_vel_change, c"movement_vel_change", c"Allow_movement_vel_change");
float_cmd!(rs_console_saves_cmd_far_min, F_CMD_FAR_MIN, Gr_far_min, c"far_min", c"Gr_far_min");
float_cmd!(rs_console_saves_cmd_far_max, F_CMD_FAR_MAX, Gr_far_max, c"far_max", c"Gr_far_max");
float_cmd!(rs_console_saves_cmd_zmult, F_CMD_ZMULT, Gr_3d_zmult, c"zmult", c"Gr_3d_zmult");
float_cmd!(rs_console_saves_cmd_zmax, F_CMD_ZMAX, Gr_3d_zmax, c"zmax", c"Gr_3d_zmax");

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_slowdown_scaler() {
    count(F_CMD_SLOWDOWN_SCALER);
    scaler_command(addr_of_mut!(slowdown_scaler), c"Slowdown scaler is %.3f\n", c"Usage: slowdown_scaler <value>\n");
}
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_turn_scaler() {
    count(F_CMD_TURN_SCALER);
    scaler_command(addr_of_mut!(turn_scaler), c"Turn scaler is %.3f\n", c"Usage: turn_scaler <value>\n");
}
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_mlook_sensitivity() {
    count(F_CMD_MLOOK_SENSITIVITY);
    scaler_command(addr_of_mut!(mlook_sensitivity), c"Mouse look sensitivity is %.3f\n",
                   c"Sets the mouse look sensitivity.  Higher values cause higher sensitivity.\n");
}

// ---- ai.cpp's commands -------------------------------------------------------------------------------------------

/// 0x4720e0: status before help, a range test.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_ai_frame_update_rate() {
    count(F_CMD_AI_FRAME_UPDATE_RATE);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_INT as c_int); console_stop!();
        if command_argument_int >= 1 && command_argument_int <= 30 {
            ai_frame_update_rate = command_argument_int;
        } else {
            pr(c"Invalid range for value\n".as_ptr());
        }
    }
    if checking_status_for_command != 0 {
        sprintf!(sb(), c"Ai frame update rate is %d\n".as_ptr(), ai_frame_update_rate);
        pr(sb());
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: ai_frame_update_rate <value>\n".as_ptr());
    }
}

/// 0x473260: the upper test lets the index equal the point count.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_attack_point() {
    count(F_CMD_ATTACK_POINT);
    if calling_a_command_function == 0 {
        return;
    }
    let c = console_saves_cb_living_from_handle(world_mouse_target_handle);
    if c.is_null() {
        pr(c"Error: No study object selected\n".as_ptr());
        return;
    }
    console_saves_cb_process_command(ARG_INT as c_int); console_stop!();
    if command_argument_int < 0 || command_argument_int > console_saves_cb_num_target_points(c) {
        Ai_attack_point = -1;
    } else {
        Ai_attack_point = command_argument_int;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_offense_point() {
    count(F_CMD_OFFENSE_POINT);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_INT as c_int); console_stop!();
        Ai_offense_point = command_argument_int;
    }
}

/// 0x474d10: the name test compares the table's pointers with next_arg's address, so no name ever matches.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_ai_state() {
    count(F_CMD_AI_STATE);
    if calling_a_command_function != 0 {
        let c = console_saves_cb_living_from_handle(world_mouse_target_handle);
        if c.is_null() {
            pr(c"Error: No study object selected\n".as_ptr());
            return;
        }
        console_saves_cb_process_command(ARG_STRING as c_int); console_stop!();
        let mut i = 0usize;
        while i < NUM_AI_STATES {
            if core::ptr::eq(ai_state_names[i], na() as *const c_char) {
                break;
            }
            i += 1;
        }
        if i == NUM_AI_STATES {
            pr(c"Error: Invalid state name\n".as_ptr());
            return;
        }
        console_saves_cb_set_mode(c, i as c_int, -1);
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: ai_state <state name>\n\n".as_ptr());
        pr(c"The following states are available:\n\n".as_ptr());
        for i in 0..NUM_AI_STATES {
            sprintf!(sb(), c"%s\n".as_ptr(), ai_state_names[i]);
            pr(sb());
        }
    }
}

// ---- camera: zoom_limit (0x4778e0) ------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_zoom_limit() {
    count(F_CMD_ZOOM_LIMIT);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command((ARG_TRUE | ARG_FALSE) as c_int); console_stop!();
        camera_zoom_max = 1.0;
        if arg_type & ARG_TRUE == 0 {
            camera_zoom_max = 1000.0;
        }
    }
    if checking_status_for_command != 0 {
        if camera_zoom_max == 1.0 {
            pr(c"Camera zoom limit is on.".as_ptr());
        } else {
            pr(c"Camera zoom limit is off.".as_ptr());
        }
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: zoom_limit [on | off]".as_ptr());
    }
}

// ---- cutscenes (0x4374d0, 0x437590) ------------------------------------------------------------------------------
// The C++ constructs and destroys an unused File inside the calling block (helper_a's device: the same constructor and
// destructor calls; an argument error's jump skips the destructor, in the C++ too).

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_play_cutscene() {
    count(F_CMD_PLAY_CUTSCENE);
    if calling_a_command_function != 0 {
        let mut fs = core::mem::MaybeUninit::<FileStore>::uninit();
        let f = fs.as_mut_ptr();
        file_objects_File_ctor(f);
        console_saves_cb_process_command(ARG_STRING as c_int); console_stop!();
        console_saves_cb_cutscene_play(na());
        file_objects_File_dtor(f);
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: play_cutscene <cutscene name>".as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_play_and_load_cutscene() {
    count(F_CMD_PLAY_AND_LOAD_CUTSCENE);
    if calling_a_command_function != 0 {
        let mut fs = core::mem::MaybeUninit::<FileStore>::uninit();
        let f = fs.as_mut_ptr();
        file_objects_File_ctor(f);
        console_saves_cb_process_command(ARG_STRING as c_int); console_stop!();
        console_saves_cb_cutscene_change_level_for(na());
        file_objects_File_dtor(f);
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: play_cutscene <cutscene name>".as_ptr());
    }
}

// ---- characterinfo: levelchars (0x449c00) ------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_levelchars() {
    count(F_CMD_LEVELCHARS);
    let mut path = [0 as c_char; 0x100];
    let mut counts = [0 as c_int; 0xe2];
    console_saves_cb_file_get_full_dir(path_root, path.as_mut_ptr());
    strcat(path.as_mut_ptr(), c"\\levelchars.txt".as_ptr());
    let fp = fopen(path.as_ptr(), c"a+".as_ptr());
    if fp.is_null() {
        pr(c"Unable to open levelchars.txt for writing".as_ptr());
        return;
    }
    let date = console_saves_cb_date_text();
    fprintf!(fp, c"==============================\n".as_ptr());
    fprintf!(fp, c"\tCharacter count for level %s(%s)\n".as_ptr(), console_saves_cb_level_filename(),
            console_saves_cb_level_script_name());
    fprintf!(fp, c"\tDate: %s".as_ptr(), date);
    fprintf!(fp, c"==============================\n".as_ptr());
    memset(counts.as_mut_ptr() as *mut c_void, 0, core::mem::size_of_val(&counts));
    let mut total: c_int = 0;
    let head = console_saves_cb_living_head();
    let mut c = console_saves_cb_living_next(head);
    while c != head {
        let s = console_saves_cb_char_species(c);
        // The C++ indexes without a test (a species past 0xe1 would write past the array; none exists).
        *counts.as_mut_ptr().offset(s as isize) += 1;
        total += 1;
        c = console_saves_cb_living_next(c);
    }
    for i in 0..NUM_SPECIES_TABLE {
        let mut name: *const c_char = core::ptr::null();
        let s = console_saves_cb_species_entry(i, &mut name);
        if *counts.as_ptr().offset(s as isize) > 0 {
            fprintf!(fp, c"%s\t%d\n".as_ptr(), name, *counts.as_ptr().offset(s as isize));
        }
    }
    fprintf!(fp, c"Total number of chars:\t%d\n".as_ptr(), total);
    fprintf!(fp, c"\n\n".as_ptr());
    fclose(fp);
    pr(c"done dumping character information to levelchars.txt".as_ptr());
}

// ---- level_create_world_effects (0x4d54e0) -----------------------------------------------------------------------
// The C++'s unused File local is constructed and destroyed as in the C++ (see the cutscene commands).

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_level_create_world_effects() {
    count(F_LEVEL_CREATE_WORLD_EFFECTS);
    let mut fs = core::mem::MaybeUninit::<FileStore>::uninit();
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut i: c_int = 0;
    while i < level_effect_count {
        let e = (addr_of_mut!(level_effects) as *mut level_effect).offset(i as isize);
        (*e).handle = console_saves_cb_fx_create_world((*e).name.as_ptr(), (*e).flag);
        i += 1;
    }
    file_objects_File_dtor(f);
}

// =====================================================================================================================
// The functions with frame objects (helper_a's device 1: the C names file_objects_*; constructed in a MaybeUninit slot,
// destroyed explicitly on every return path, in the C++'s order) and the variadic console_printf (device 3).
// =====================================================================================================================

pub const F_CONSOLE_COMMAND_CTOR: usize = 2;
pub const F_CMD_PRINT_TO_FILE: usize = 3;
pub const F_CONSOLE_PRINTF: usize = 4;
pub const F_CMDLINEPARAM_CTOR: usize = 6;
pub const F_CMDLINEPARAM_DTOR: usize = 7;
pub const F_CMD_SYSINFO: usize = 33;
pub const F_SAVEGAME_READ: usize = 34;
pub const F_SAVEGAME_WRITE: usize = 35;
pub const F_SAVEGAME_BUILD_LAYOUT: usize = 36;
pub const F_SAVEGAME_READ_INFO: usize = 37;
pub const F_SAVEGAME_READ_THUMBNAIL_FILE: usize = 38;
pub const F_SAVEGAME_ALLOC: usize = 39;
pub const F_SAVEGAME_CTOR: usize = 41;
pub const F_SAVELOAD_SAVE_TO_SLOT: usize = 42;
pub const F_SAVELOAD_DELETE_SAVE: usize = 43;
pub const F_AUTOMAP_LABELS_SAVE: usize = 44;

/// File (vsdk/vfile/file.h): 0x118 bytes, 8-aligned in the 64-bit build (helper_a's devices.md; asserted by the glue).
#[repr(C, align(8))]
pub struct FileStore([u8; 0x118]);
/// TextFile (vsdk/parse/parse.h): 0x58 bytes.
#[repr(C, align(8))]
pub struct TextFileStore([u8; 0x58]);
/// TextBuffer (vsdk/os/vstring.h): 0x20 bytes.
#[repr(C, align(8))]
pub struct TextBufferStore([u8; 0x20]);

/// savegame (levelscripts/savegame.h), the fields this module reads (64-bit offsets, asserted by the glue).
#[repr(C)]
pub struct savegame_section {
    pub data: *mut u8,
    pub size: c_int,
}
#[repr(C)]
pub struct savegame_head {
    pub buffer: *mut u8,       // +0x00
    pub buffer_size: c_int,    // +0x08
    pub used: c_int,           // +0x0c
    pub header: savegame_section,    // +0x10
    pub thumbnail: savegame_section, // +0x20
}
const _: () = assert!(core::mem::size_of::<savegame_section>() == 0x10);

/// saveload_entry (game/new_saveload.cpp; 0x138 bytes in the 64-bit build).
#[repr(C)]
pub struct saveload_entry {
    pub filename: [c_char; 0x20],
    pub level: c_int,
    pub script: c_int,
    pub level_time: f32,
    pub time: i64,
    pub name: [c_char; 0x100],
}
const _: () = assert!(core::mem::size_of::<saveload_entry>() == 0x138);

/// automap_label (summoner/automap.h; 0x30 bytes).
#[repr(C)]
pub struct automap_label {
    pub type_: c_int,
    pub x: f32,
    pub z: f32,
    pub layer: c_int,
    pub text: [c_char; 0x20],
}
const _: () = assert!(core::mem::size_of::<automap_label>() == 0x30);

extern "C" {
    // helper_a's frame objects (module file_objects).
    #[link_name = "rs_file_objects_TextBuffer_ctor"] fn file_objects_TextBuffer_ctor(p: *mut TextBufferStore, buf: *mut c_char, size: c_int, max_lines: c_int);
    #[link_name = "rs_file_objects_TextBuffer_dtor"] fn file_objects_TextBuffer_dtor(p: *mut TextBufferStore);

    // The members of File, TextFile, TextBuffer and savegame the functions call (shims).
    #[link_name = "rs_parse_strings_TextBuffer_get_text"] fn console_saves_cb_TextBuffer_get_text(t: *mut TextBufferStore) -> *mut c_char;
    #[link_name = "rs_input_os_PrintSystemInfo"] fn console_saves_cb_PrintSystemInfo(t: *mut TextBufferStore, unused: c_int, test_ram: bool);
    #[link_name = "rs_ls_core_read_header"] fn console_saves_cb_sg_read_header(sg: *mut savegame_head, level_name: *mut c_char, script_name: *mut c_char,
                                       unk_a8: *mut c_int, level_time: *mut f32, description: *mut c_char,
                                       version: *mut c_int) -> c_int;
    /// The savegame member `which` with no argument but this (0 chunk_stub, 1 read_items, 2 read_inventory, 3 read_living,
    /// 4 read_camera, 5 read_item_objects, 6 read_level_items, 7 read_two_stage, 8 read_automap_labels, 9 write_thumbnail,
    /// 10 write_items, 11 write_inventory, 12 write_living, 13 write_camera, 14 write_item_objects, 15 clear_buffer,
    /// 16..29 layout_header .. layout_hot_buttons in savegame_build_layout's order).
    fn console_saves_cb_sg_member(sg: *mut savegame_head, which: c_int) -> c_int;
    #[link_name = "rs_ls_core_write_header"] fn console_saves_cb_sg_write_header(sg: *mut savegame_head, description: *const c_char) -> c_int;
    #[link_name = "rs_ls_core_init_buffer"] fn console_saves_cb_sg_init_buffer(sg: *mut savegame_head, buffer: *mut u8, size: c_int);
    #[link_name = "rs_console_saves_savegame_write"] fn console_saves_cb_sg_write(sg: *mut savegame_head, filename: *const c_char, unk: c_int, description: *const c_char) -> c_int;
    #[link_name = "rs_vfile_file_make_path_dirs"] fn console_saves_cb_file_make_path_dirs(path_id: c_int) -> c_int;
    #[link_name = "rs_gr2d_mark_texture_dirty"] fn console_saves_cb_gr_mark_texture_dirty(bm: c_int);
    #[link_name = "rs_tables_levels_events_parse_table"] fn console_saves_cb_events_parse_table();
    #[link_name = "rs_tables_levels_level_parse_automap_table"] fn console_saves_cb_level_parse_automap_table();
    #[link_name = "rs_console_saves_savegame_build_layout"] fn console_saves_cb_savegame_build_layout();
    #[link_name = "rs_characterinfo_chain_config_reset_defaults"] fn console_saves_cb_chain_config_reset_defaults();
    fn console_saves_cb_conversation_save_state();
    #[link_name = "rs_saveload_refresh"] fn console_saves_cb_saveload_refresh(save_mode: bool);
    fn console_saves_cb_xstr(id: c_int) -> *mut c_char;

    static mut path_savegame: c_int;
    static mut path_tables: c_int;
    static mut level_time: f32;
    static mut savegame_file_version: c_int;
    static mut savegame_state: savegame_head;
    static mut savegame_buffer: [u8; 0x4b000];
    static mut savegame_thumbnail_bm: c_int;
    static mut level_script_event_active: bool;
    static mut saveload_scroll_pos: c_int;
    static mut saveload_selected_row: c_int;
    static mut saveload_entries: [saveload_entry; 1];
    static mut saveload_name_input: [c_char; 256];
    static mut saveload_save_mode: bool;
    static mut cur_level_index: c_int;
    static mut automap_corners_found: c_int;
    static mut automap_num_labels: c_int;
    static mut automap_labels: [automap_label; 32];
    static automap_label_type_names: [*const c_char; 2];
    fn console_saves_cb_level_script_name_buf() -> *const c_char;

    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
}
#[inline(always)]
unsafe fn file_objects_File_ctor(p: *mut FileStore) { crate::file_objects::rs_file_objects_File_ctor(p.cast()) }
#[inline(always)]
unsafe fn file_objects_File_dtor(p: *mut FileStore) { crate::file_objects::rs_file_objects_File_dtor(p.cast()) }
#[inline(always)]
unsafe fn file_objects_TextFile_ctor(p: *mut TextFileStore) { crate::file_objects::rs_file_objects_TextFile_ctor(p.cast()) }
#[inline(always)]
unsafe fn file_objects_TextFile_dtor(p: *mut TextFileStore) { crate::file_objects::rs_file_objects_TextFile_dtor(p.cast()) }
#[inline(always)]
unsafe fn file_objects_TextFile_Open(p: *mut TextFileStore, name: *const c_char, path_id: c_int) -> c_int { crate::file_objects::rs_file_objects_TextFile_Open(p.cast(), name, path_id) }
#[inline(always)]
unsafe fn console_saves_cb_File_open(f: *mut FileStore, name: *const c_char, mode: c_int, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_open(f.cast(), name.cast(), mode, path_id) }
#[inline(always)]
unsafe fn console_saves_cb_File_read(f: *mut FileStore, buf: *mut c_void, len: c_int, min_ver: c_int, unused: c_int) -> c_int { crate::vfile::rs_vfile_File_read(f.cast(), buf, len, min_ver, unused) }
#[inline(always)]
unsafe fn console_saves_cb_File_write(f: *mut FileStore, buf: *const c_void, len: c_int) { crate::vfile::rs_vfile_File_write(f.cast(), buf, len) }
#[inline(always)]
unsafe fn console_saves_cb_File_write_line(f: *mut FileStore, text: *const c_char, len: c_int) { crate::vfile::rs_vfile_File_write_line(f.cast(), text.cast(), len) }
#[inline(always)]
unsafe fn console_saves_cb_File_close(f: *mut FileStore) -> c_int { crate::vfile::rs_vfile_File_close(f.cast()) }
#[inline(always)]
unsafe fn console_saves_cb_File_find(f: *mut FileStore, name: *const c_char, path_id: c_int) -> bool { crate::vfile::rs_vfile_File_find(f.cast(), name.cast(), path_id) }
#[inline(always)]
unsafe fn console_saves_cb_File_Delete(f: *mut FileStore, name: *const c_char, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_Delete(f.cast(), name.cast(), path_id) }
#[inline(always)]
unsafe fn console_saves_cb_File_make_backup(f: *mut FileStore, new_name: *const c_char, name: *const c_char, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_make_backup(f.cast(), new_name.cast(), name.cast(), path_id) }
#[inline(always)]
unsafe fn console_saves_cb_TextFile_ReadLine(t: *mut TextFileStore, dest: *mut c_char, size: c_int) -> bool { crate::parse_strings::rs_parse_strings_ReadLine(t.cast(), dest, size) }
#[inline(always)]
unsafe fn console_saves_cb_TextFile_SkipTo(t: *mut TextFileStore, s: *const c_char, stop: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_SkipTo(t.cast(), s, stop) }
#[inline(always)]
unsafe fn console_saves_cb_TextFile_SkipPast(t: *mut TextFileStore, s: *const c_char, stop: *const c_char) -> bool { crate::parse_strings::rs_parse_strings_SkipPast(t.cast(), s, stop) }
#[inline(always)]
unsafe fn console_saves_cb_TextFile_Expect(t: *mut TextFileStore, s: *const c_char) { crate::parse_strings::rs_parse_strings_Expect(t.cast(), s) }
#[inline(always)]
unsafe fn console_saves_cb_TextFile_ParseString(t: *mut TextFileStore, dest: *mut c_char, size: c_int, open: c_char, close: c_char) -> c_int { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest, size, open, close) }
#[inline(always)]
unsafe fn console_saves_cb_TextFile_Close(t: *mut TextFileStore) { crate::parse_strings::rs_parse_strings_Close(t.cast()) }
#[inline(always)]
unsafe fn console_saves_cb_sg_level_item_add(sg: *mut savegame_head, name: *const c_char) -> c_int { crate::ls_core::rs_ls_core_level_item_add(sg.cast(), name.cast()) }
#[inline(always)]
unsafe fn console_saves_cb_bm_create(format: c_int, w: c_int, h: c_int, data: *mut c_void, palette: *mut c_void, a6: c_int) -> c_int { crate::bitmaps::rs_bitmaps_create(format, w, h, data.cast(), palette.cast(), a6) }
#[inline(always)]
unsafe fn console_saves_cb_ui_message_box_show(title: *const c_char, text: *const c_char, x: c_int, y: c_int, n: c_int, buttons: *mut *mut c_char, cb: *mut c_void, a8: c_int) { crate::ui_core::rs_ui_core_ui_message_box_show(title, text, x, y, n, buttons, core::mem::transmute(cb), a8) }
use crate::glue::cfmt::printf;

macro_rules! slot {
    ($t:ty) => {
        core::mem::MaybeUninit::<$t>::uninit()
    };
}

// ---- console.cpp: cmd_print_to_file (0x50a030) ----------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_print_to_file() {
    count(F_CMD_PRINT_TO_FILE);
    if calling_a_command_function != 0 {
        let mut fs = slot!(FileStore);
        let f = fs.as_mut_ptr();
        file_objects_File_ctor(f);
        let mut line = [0 as c_char; 256];
        if console_saves_cb_File_open(f, c"console_commands.txt".as_ptr(), 0x80000002u32 as c_int, 9999999) != 0 {
            file_objects_File_dtor(f);
            return;
        }
        let mut i: c_int = 0;
        while i < current_command_count {
            let c = Console_commands[i as usize];
            if !c.is_null() {
                if !(*c).description.is_null() {
                    sprintf!(line.as_mut_ptr(), c"%s - %s".as_ptr(), (*c).name, (*c).description);
                } else {
                    strcpy(line.as_mut_ptr(), (*c).name);
                }
                console_saves_cb_File_write_line(f, line.as_ptr(), -1);
            }
            i += 1;
        }
        console_saves_cb_File_close(f);
        file_objects_File_dtor(f);
    }
    if doing_help_for_comand != 0 {
        pr(c"Print out console commands to the text file console.txt".as_ptr());
    }
}

// ---- console.cpp: console_printf (0x50aef0), the variadic (device 3) ---------------------------------------------------

use crate::glue::cfmt::vsprintf;
/// The 2 KB buffer is "" initialised (its first byte from a "" literal, then zeros), vsprintf, print_to_console.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_console_printf(fmt: *const c_char, args: ...) {
    count(F_CONSOLE_PRINTF);
    let mut buf = [0 as c_char; 2048];
    vsprintf(buf.as_mut_ptr(), fmt, args);
    pr(buf.as_ptr());
}

// ---- unnamed_os: cmd_sysinfo (0x531aa8) -----------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_sysinfo() {
    count(F_CMD_SYSINFO);
    if calling_a_command_function != 0 {
        let mut buffer = [0 as c_char; 0x800];
        let mut ts = slot!(TextBufferStore);
        let tb = ts.as_mut_ptr();
        file_objects_TextBuffer_ctor(tb, buffer.as_mut_ptr(), 0x800, 0);
        console_saves_cb_PrintSystemInfo(tb, 1, true);
        pr(console_saves_cb_TextBuffer_get_text(tb));
        file_objects_TextBuffer_dtor(tb);
    }
    if doing_help_for_comand != 0 {
        pr(c"Shows system info".as_ptr());
    }
}

// ---- level_scripts.cpp: the savegame file functions ------------------------------------------------------------------

/// savegame::write (0x4d1c40). unk is not read.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_write(sg: *mut savegame_head, filename: *const c_char, _unk: c_int,
                                                         description: *const c_char) -> c_int {
    count(F_SAVEGAME_WRITE);
    // Round 20 (src/rust/notes/r20-saves.md), always on, for every save (quicksave, Save screen, autosave, console, agent mode): it is written as
    // <name>.tmp and gets its name when it is complete. The original empties the old file, then writes: a full disk or a file in use left no save at
    // all. The other name is no *.sav: the game never lists one that a crash left, and the next save of that name writes over it.
    let Some(to) = savegame_path(CStr::from_ptr(filename), 4) else {
        return savegame_write_file(sg, filename, description);
    };
    let new = CString::new([to.as_bytes(), b".tmp"].concat()).unwrap_or_default();
    let ok = savegame_write_file(sg, new.as_ptr(), description) != 0 && flush(&new) && rename(&new, &to);
    if !ok {
        DeleteFileA(new.as_ptr().cast());
    }
    ok as c_int
}

/// A file of the save folder with its path, None when that and `more` characters are too long for the game's buffers.
pub unsafe fn savegame_path(name: &CStr, more: usize) -> Option<CString> {
    let mut out = [0u8; 1024];
    if crate::vfile::rs_vfile_file_make_path(path_savegame, name.as_ptr().cast(), out.as_mut_ptr()).is_null() {
        return None;
    }
    let p = CStr::from_bytes_until_nul(&out).ok()?;
    (p.count_bytes() + more < 256).then(|| p.into())
}

/// The new file's bytes reach the disk before it takes the old one's place: a power cut right after the rename would else leave neither.
unsafe fn flush(path: &CStr) -> bool {
    let h = CreateFileA(path.as_ptr().cast(), GENERIC_WRITE, 0, null(), OPEN_EXISTING, 0, null_mut());
    if h == INVALID_HANDLE_VALUE {
        return true; // a scanner has the complete file open: keep the save
    }
    let ok = FlushFileBuffers(h) != 0;
    CloseHandle(h);
    ok
}

/// A virus scanner or a backup program may hold the old file for a moment: up to a quarter of a second.
unsafe fn rename(from: &CStr, to: &CStr) -> bool {
    for _ in 0..6 {
        if MoveFileExA(from.as_ptr().cast(), to.as_ptr().cast(), MOVEFILE_REPLACE_EXISTING) != 0 {
            return true;
        }
        if !matches!(GetLastError(), ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION) {
            break;
        }
        Sleep(50);
    }
    false
}

/// Is an opened save shorter than this game's saves (their layout is fixed when the game starts)? Round 20: the original reads the header only, lists
/// such a file as a whole save, and loading it ends the running game on the main menu. The size is the open file's: nothing more is read.
unsafe fn cut_short(sg: *const savegame_head, f: *mut FileStore) -> bool {
    crate::vfile::rs_vfile_File_size(f.cast(), null(), 0) < (*sg).used
}

/// The original's savegame::write, into the file itself.
unsafe fn savegame_write_file(sg: *mut savegame_head, filename: *const c_char, description: *const c_char) -> c_int {
    if crate::skirmish::running() { return 0; } // round 19: the battle mode (savegame_location_allowed refuses first)
    if crate::editor_levels::visiting() { return 0; } // round 20: a level opened from the script editor (the same)
    if console_saves_cb_sg_write_header(sg, description) == 0 {
        return 0;
    }
    // write_thumbnail, two stubs, write_items, write_inventory, write_living, write_camera, write_item_objects, five stubs.
    const SEQ: [c_int; 13] = [9, 0, 0, 10, 11, 12, 13, 14, 0, 0, 0, 0, 0];
    for &m in SEQ.iter() {
        if console_saves_cb_sg_member(sg, m) == 0 {
            return 0;
        }
    }
    if console_saves_cb_file_make_path_dirs(path_savegame) != 0 {
        return 0;
    }
    let mut fs = slot!(FileStore);
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    if console_saves_cb_File_open(f, filename, 2, path_savegame) != 0 {
        file_objects_File_dtor(f);
        return 0;
    }
    console_saves_cb_File_write(f, (*sg).buffer as *const c_void, (*sg).used);
    let r = if console_saves_cb_File_close(f) != 0 { 0 } else { 1 };
    file_objects_File_dtor(f);
    r
}

/// savegame::read (0x4d25b0): the header, the thumbnail and the rest in three reads; a header result <= 0 ends it;
/// the first failing check prints its marker.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_read(sg: *mut savegame_head, filename: *const c_char, _unk: c_int) -> c_int {
    count(F_SAVEGAME_READ);
    let mut fs = slot!(FileStore);
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut unk_a8: c_int = 0;
    let mut script_name = [0 as c_char; 0x20];
    let mut level_name = [0 as c_char; 0x80];
    let mut description = [0 as c_char; 0x100];
    let r = 'body: {
        if console_saves_cb_File_open(f, filename, 1, path_savegame) != 0 {
            break 'body 0;
        }
        if cut_short(sg, f) {
            break 'body 0;
        }
        console_saves_cb_File_read(f, (*sg).buffer as *mut c_void, (*sg).header.size, 0, 0);
        let result = console_saves_cb_sg_read_header(sg, level_name.as_mut_ptr(), script_name.as_mut_ptr(), &mut unk_a8,
                                                     addr_of_mut!(level_time), description.as_mut_ptr(),
                                                     addr_of_mut!(savegame_file_version));
        if result <= 0 {
            break 'body 0; // round 20: the original's -1 (no save's header) counts as a loaded save in state_game_enter, without a party
        }
        // the thumbnail, then the rest (round 20: a save with other items is fitted to the game's)
        crate::mods::game::read_save(sg.cast(), &|to, n| {
            console_saves_cb_File_read(f, to as *mut c_void, n, 0, 0);
        });
        if console_saves_cb_File_close(f) != 0 {
            break 'body 0;
        }
        // chunk_stub x3, read_items, read_inventory, read_living, read_camera, read_item_objects, chunk_stub,
        // read_level_items, read_two_stage, read_automap_labels, chunk_stub; markers 1a, 3a .. 14a.
        const SEQ: [(c_int, &core::ffi::CStr); 13] = [
            (0, c"1a\n"), (0, c"3a\n"), (0, c"4a\n"), (1, c"5a\n"), (2, c"6a\n"), (3, c"7a\n"), (4, c"8a\n"),
            (5, c"9a\n"), (0, c"10a\n"), (6, c"11a\n"), (7, c"12a\n"), (8, c"13a\n"), (0, c"14a\n"),
        ];
        for &(m, marker) in SEQ.iter() {
            if console_saves_cb_sg_member(sg, m) == 0 {
                printf!(marker.as_ptr());
                break 'body 0;
            }
        }
        1
    };
    file_objects_File_dtor(f);
    r
}

/// savegame::read_info (0x4d2800): the header part only; read_header gets NULL for the version (D7504).
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_read_info(sg: *mut savegame_head, filename: *const c_char,
                                                             level_name: *mut c_char, script_name: *mut c_char,
                                                             unk_a8: *mut c_int, level_time_out: *mut f32,
                                                             description: *mut c_char, _version: *mut c_int) -> c_int {
    count(F_SAVEGAME_READ_INFO);
    let mut fs = slot!(FileStore);
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    let r = 'body: {
        if console_saves_cb_File_open(f, filename, 1, path_savegame) != 0 {
            break 'body 0;
        }
        let whole = !cut_short(sg, f);
        console_saves_cb_File_read(f, (*sg).buffer as *mut c_void, (*sg).header.size, 0, 0);
        if console_saves_cb_File_close(f) != 0 || !whole {
            break 'body 0;
        }
        // Round 20: read_header's -1 (no save's header) was "yes" to the callers, which then used names nobody had written: Sum.exe lists such a file
        // with the row of the save before it.
        (console_saves_cb_sg_read_header(sg, level_name, script_name, unk_a8, level_time_out, description, null_mut()) > 0) as c_int
    };
    file_objects_File_dtor(f);
    r
}

/// savegame::read_thumbnail_file (0x4d2910): the header and the thumbnail's size from the file's start.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_read_thumbnail_file(sg: *mut savegame_head, filename: *const c_char,
                                                                       _unk: c_int) -> c_int {
    count(F_SAVEGAME_READ_THUMBNAIL_FILE);
    let mut fs = slot!(FileStore);
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    let r = 'body: {
        if console_saves_cb_File_open(f, filename, 1, path_savegame) != 0 {
            break 'body 0;
        }
        console_saves_cb_File_read(f, (*sg).buffer as *mut c_void, (*sg).thumbnail.size + (*sg).header.size, 0, 0);
        console_saves_cb_gr_mark_texture_dirty(savegame_thumbnail_bm);
        if console_saves_cb_File_close(f) != 0 {
            break 'body 0;
        }
        1
    };
    file_objects_File_dtor(f);
    r
}

/// savegame_build_layout (0x4d4160): the buffer order is the call order; the level item list starts as every $Name: of
/// level_items.tbl.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_build_layout() {
    count(F_SAVEGAME_BUILD_LAYOUT);
    let mut ts = slot!(TextFileStore);
    let tf = ts.as_mut_ptr();
    file_objects_TextFile_ctor(tf);
    let mut buf = [0 as c_char; 0x100];
    let sg = addr_of_mut!(savegame_state);
    level_script_event_active = false;
    console_saves_cb_sg_member(sg, 15); // clear_buffer
    for m in 16..30 {
        console_saves_cb_sg_member(sg, m); // layout_header .. layout_hot_buttons
    }
    crate::mods::game::save_room((*sg).used, (*sg).buffer_size);
    console_saves_cb_chain_config_reset_defaults();
    if file_objects_TextFile_Open(tf, c"level_items.tbl".as_ptr(), path_tables) == 0 {
        console_saves_cb_TextFile_Expect(tf, c"#Level Items".as_ptr());
        while console_saves_cb_TextFile_SkipPast(tf, c"$Name:".as_ptr(), c"#End".as_ptr()) {
            console_saves_cb_TextFile_ParseString(tf, buf.as_mut_ptr(), 0x100, b'"' as c_char, b'"' as c_char);
            console_saves_cb_sg_level_item_add(sg, buf.as_ptr());
        }
        console_saves_cb_TextFile_Close(tf);
    }
    file_objects_TextFile_dtor(tf);
}

/// savegame_alloc (0x4d3920), from GameInit; the TextFile local is unused (constructed and destroyed as in the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_alloc() {
    count(F_SAVEGAME_ALLOC);
    let mut ts = slot!(TextFileStore);
    let tf = ts.as_mut_ptr();
    file_objects_TextFile_ctor(tf);
    let sg = addr_of_mut!(savegame_state);
    console_saves_cb_events_parse_table();
    console_saves_cb_level_parse_automap_table();
    console_saves_cb_sg_init_buffer(sg, addr_of_mut!(savegame_buffer) as *mut u8, 0x4b000);
    console_saves_cb_savegame_build_layout();
    printf!(c"SAVE GAME ALLOCATED : %d\n".as_ptr(), (*sg).used);
    savegame_thumbnail_bm = console_saves_cb_bm_create(3, 201, 151, (*sg).thumbnail.data as *mut c_void, null_mut(), -1);
    file_objects_TextFile_dtor(tf);
}

// ---- new_saveload.cpp: the save slots ---------------------------------------------------------------------------------

/// saveload_save_to_slot (0x426370): the new row gets the first unused summoner<n>.sav. 0 when the write succeeded.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_saveload_save_to_slot() -> c_int {
    count(F_SAVELOAD_SAVE_TO_SLOT);
    let mut fs = slot!(FileStore);
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut filename = [0 as c_char; 64];
    let index = saveload_scroll_pos + saveload_selected_row;
    let entries = addr_of_mut!(saveload_entries) as *mut saveload_entry;
    if index == 0 && (*entries).level == -1 {
        let mut i: c_int = 0;
        loop {
            sprintf!(filename.as_mut_ptr(), c"summoner%d%s".as_ptr(), i, c".sav".as_ptr());
            i += 1;
            if !console_saves_cb_File_find(f, filename.as_ptr(), path_savegame) {
                break;
            }
        }
    } else {
        strcpy(filename.as_mut_ptr(), (*entries.offset(index as isize)).filename.as_ptr());
    }
    console_saves_cb_conversation_save_state();
    let ok = console_saves_cb_sg_write(addr_of_mut!(savegame_state), filename.as_ptr(), 0,
                                       addr_of!(saveload_name_input) as *const c_char);
    file_objects_File_dtor(f);
    (ok == 0) as c_int
}

/// saveload_delete_save (0x426700), a message box callback; button 0 = Yes.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_saveload_delete_save(button: c_int) {
    count(F_SAVELOAD_DELETE_SAVE);
    let mut fs = slot!(FileStore);
    let f = fs.as_mut_ptr();
    file_objects_File_ctor(f);
    let mut buttons: [*mut c_char; 1] = [console_saves_cb_xstr(213)];
    if button == 0 {
        let entries = addr_of_mut!(saveload_entries) as *mut saveload_entry;
        let e = entries.offset((saveload_scroll_pos + saveload_selected_row) as isize);
        if console_saves_cb_File_Delete(f, (*e).filename.as_ptr(), path_savegame) != 0 {
            console_saves_cb_ui_message_box_show(console_saves_cb_xstr(715), console_saves_cb_xstr(716), -1, -1, 1,
                                                 buttons.as_mut_ptr(), null_mut(), 0);
        } else {
            console_saves_cb_saveload_refresh(saveload_save_mode);
        }
    }
    file_objects_File_dtor(f);
}

// ---- unnamed_worldmap_automap: automap_labels_save (0x430580) ----------------------------------------------------------

/// Copies automap_labels.tbl into automap_labels_temp.tbl up to this level's "#Script:" line (or up to "#End", where the
/// section is appended), writes the permanent labels, copies the rest (or writes "#End"), then replaces the table. The
/// first loop does not test ReadLine's result (as the C++). Locals in the C++'s order: tf, del, out; destroyed out, del,
/// tf.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_automap_labels_save() -> c_int {
    count(F_AUTOMAP_LABELS_SAVE);
    let mut ts = slot!(TextFileStore);
    let mut ds = slot!(FileStore);
    let mut os = slot!(FileStore);
    let tf = ts.as_mut_ptr();
    let del = ds.as_mut_ptr();
    let out = os.as_mut_ptr();
    file_objects_TextFile_ctor(tf);
    file_objects_File_ctor(del);
    file_objects_File_ctor(out);
    let mut line = [0 as c_char; 0x200];
    let mut header = [0 as c_char; 0x40];
    let r = 'body: {
        if cur_level_index == -1 {
            break 'body 1;
        }
        if automap_corners_found == 0 {
            break 'body 2;
        }
        if file_objects_TextFile_Open(tf, c"automap_labels.tbl".as_ptr(), path_tables) != 0 {
            break 'body 3;
        }
        if console_saves_cb_File_open(out, c"automap_labels_temp.tbl".as_ptr(), 0x80000002u32 as c_int, path_tables) != 0 {
            break 'body 4;
        }
        sprintf!(header.as_mut_ptr(), c"#Script: \"%s\"".as_ptr(), console_saves_cb_level_script_name_buf());
        let at_end: bool;
        loop {
            console_saves_cb_TextFile_ReadLine(tf, line.as_mut_ptr(), 0x200);
            if strncmp(line.as_ptr(), c"#End".as_ptr(), 4) != 0 {
                console_saves_cb_File_write_line(out, line.as_ptr(), -1);
                if strcmp(line.as_ptr(), header.as_ptr()) == 0 {
                    console_saves_cb_File_write_line(out, core::ptr::null(), -1);
                    at_end = !console_saves_cb_TextFile_SkipTo(tf, c"#Script:".as_ptr(), c"#End".as_ptr());
                    break;
                }
            } else {
                console_saves_cb_File_write_line(out, header.as_ptr(), -1);
                console_saves_cb_File_write_line(out, core::ptr::null(), -1);
                at_end = true;
                break;
            }
        }
        let labels = addr_of_mut!(automap_labels) as *mut automap_label;
        let mut i: c_int = 0;
        while i < automap_num_labels {
            let lab = labels.offset(i as isize);
            if (*lab).type_ == 0 {
                sprintf!(line.as_mut_ptr(), c"\t$Label:\t\"%s\"".as_ptr(), (*lab).text.as_ptr());
                console_saves_cb_File_write_line(out, line.as_ptr(), -1);
                sprintf!(line.as_mut_ptr(), c"\t$Type:\t\"%s\"".as_ptr(), automap_label_type_names[(*lab).type_ as usize]);
                console_saves_cb_File_write_line(out, line.as_ptr(), -1);
                sprintf!(line.as_mut_ptr(), c"\t$Pos:\t\t%f, %f".as_ptr(), w((*lab).x), w((*lab).z));
                console_saves_cb_File_write_line(out, line.as_ptr(), -1);
                sprintf!(line.as_mut_ptr(), c"\t$Layer:\t%d".as_ptr(), (*lab).layer);
                console_saves_cb_File_write_line(out, line.as_ptr(), -1);
                console_saves_cb_File_write_line(out, core::ptr::null(), -1);
            }
            i += 1;
        }
        if at_end {
            console_saves_cb_File_write_line(out, c"#End".as_ptr(), -1);
        } else {
            while console_saves_cb_TextFile_ReadLine(tf, line.as_mut_ptr(), 0x200) {
                console_saves_cb_File_write_line(out, line.as_ptr(), -1);
            }
        }
        console_saves_cb_TextFile_Close(tf);
        if console_saves_cb_File_Delete(del, c"automap_labels.tbl".as_ptr(), path_tables) != 0 {
            break 'body 5;
        }
        console_saves_cb_File_close(out);
        if console_saves_cb_File_make_backup(out, c"automap_labels.tbl".as_ptr(), c"automap_labels_temp.tbl".as_ptr(),
                                             path_tables) != 0 {
            break 'body 6;
        }
        0
    };
    file_objects_File_dtor(out);
    file_objects_File_dtor(del);
    file_objects_TextFile_dtor(tf);
    r
}

// ---- The constructors and the destructor (helper_a's device 1: the reference is a derived class's constructor) --------

/// console_command::console_command (0x50a180): inserts the command into Console_commands sorted by _stricmp; a full
/// table or a name already registered leaves the object unlinked and its fields unset.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_console_command_ctor(this: *mut console_command, name: *const c_char,
                                                               help: *const c_char, func: Option<unsafe extern "C" fn()>) {
    count(F_CONSOLE_COMMAND_CTOR);
    if current_command_count >= 300 {
        return;
    }
    let cmds = addr_of_mut!(Console_commands) as *mut *mut console_command;
    let mut i: c_int = 0;
    while i < current_command_count {
        let r = _stricmp((**cmds.offset(i as isize)).name, name);
        if r == 0 {
            return;
        }
        if r > 0 {
            break;
        }
        i += 1;
    }
    if i < current_command_count {
        let mut j = current_command_count;
        while j > i {
            *cmds.offset(j as isize) = *cmds.offset((j - 1) as isize);
            j -= 1;
        }
        *cmds.offset(i as isize) = this;
    } else {
        *cmds.offset(current_command_count as isize) = this;
    }
    current_command_count += 1;
    (*this).name = name;
    (*this).description = help;
    (*this).callback = func;
}

/// CmdLineParam (vsdk/os/cmdline.h; 0x30 bytes in the 64-bit build).
#[repr(C)]
pub struct CmdLineParam {
    pub next: *mut CmdLineParam,
    pub prev: *mut CmdLineParam,
    pub name: *const c_char,
    pub help: *const c_char,
    pub arg: *mut c_char,
    pub name_found: bool,
    pub has_argument: bool,
}
const _: () = assert!(core::mem::size_of::<CmdLineParam>() == 0x30);

extern "C" {
    // vsdk/cmdline.cpp's two statics (accessors under RUST_CONSOLE_SAVES).
    fn console_saves_cmdline_head() -> *mut CmdLineParam;
    fn console_saves_cmdline_initialized() -> *mut bool;
    #[link_name = "rs_files_clp_free_arg"] fn console_saves_cb_CmdLineParam_free_arg(p: *mut CmdLineParam);
}

/// CmdLineParam::CmdLineParam (0x53e3e0): the store order is the binary's (help and has_argument, the initialised
/// test, name, arg, name_found); the first constructor to run sets up the circular list head; named parameters append
/// themselves at the tail.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmdlineparam_ctor(this: *mut CmdLineParam, name: *const c_char,
                                                            help: *const c_char, has_argument: bool) {
    count(F_CMDLINEPARAM_CTOR);
    (*this).name = name;
    (*this).help = help;
    (*this).arg = null_mut();
    (*this).name_found = false;
    (*this).has_argument = has_argument;
    let head = console_saves_cmdline_head();
    let initialized = console_saves_cmdline_initialized();
    if !*initialized {
        (*head).next = head;
        (*head).prev = head;
        *initialized = true;
    }
    if !name.is_null() {
        let tail = (*head).prev;
        (*this).next = head;
        (*tail).next = this;
        (*this).prev = tail;
        (*head).prev = this;
    }
}

/// CmdLineParam::~CmdLineParam (0x53e450): frees the argument, unlinks.
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmdlineparam_dtor(this: *mut CmdLineParam) {
    count(F_CMDLINEPARAM_DTOR);
    console_saves_cb_CmdLineParam_free_arg(this);
    if !(*this).name.is_null() {
        let p = (*this).prev;
        let n = (*this).next;
        (*this).next = null_mut();
        (*this).prev = null_mut();
        (*p).next = n;
        (*n).prev = p;
    }
}

/// savegame::savegame (0x4cfb80): the buffer pointer, the used size and four fields of each level block cleared.
#[repr(C)]
pub struct savegame_level_data {
    pub data: *mut u8,
    pub num_flags: u32,
    pub num_bits: u32,
    pub num_ints: c_int,
    pub num_floats: c_int,
    pub size: c_int,
}
const _: () = assert!(core::mem::size_of::<savegame_level_data>() == 0x20);
const SAVEGAME_LEVELS_OFFSET: usize = 0x38;
#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_savegame_ctor(this: *mut savegame_head) {
    count(F_SAVEGAME_CTOR);
    (*this).buffer = null_mut();
    (*this).used = 0;
    let levels = (this as *mut u8).add(SAVEGAME_LEVELS_OFFSET) as *mut savegame_level_data;
    for i in 0..51 {
        let l = levels.add(i);
        (*l).data = null_mut();
        (*l).num_flags = 0;
        (*l).num_bits = 0;
        (*l).num_ints = 0;
    }
}

// ---- The retired build's error exit (round 15 stage 2, 2026-12-23; notes/console_saves.md) ----------------------------------------------
// No longjmp over Rust frames: process_command marks the error and returns, the command that called it returns at once (console_stop! of
// glue.rs, on the line of every call), and ecl_run answers -1 where the C++ came back through its setjmp.
static mut ARG_ERROR: bool = false;
/// Whether the last process_command refused its argument.
#[inline(always)]
pub unsafe fn rs_console_saves_arg_error() -> bool {
    ARG_ERROR
}
