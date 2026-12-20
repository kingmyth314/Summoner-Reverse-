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
#![allow(non_upper_case_globals, non_snake_case, static_mut_refs, clippy::missing_safety_doc)]

use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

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
    fn console_saves_get_token();
    fn console_saves_set_command_line(line: *mut c_char);

    // The shims (modern/rust_console_saves.cpp).
    fn console_saves_cb_process_command(arg_types: c_int);
    fn console_saves_cb_print_to_console(text: *const c_char, flags: c_int);
    fn console_saves_cb_error_jump() -> !;
    fn console_saves_cb_load_script(name: *const c_char);
    fn console_saves_cb_living_from_handle(h: c_int) -> *mut c_void;
    fn console_saves_cb_num_target_points(c: *mut c_void) -> c_int;
    fn console_saves_cb_set_mode(c: *mut c_void, mode: c_int, sub: c_int) -> c_int;
    fn console_saves_cb_cutscene_play(name: *const c_char);
    fn console_saves_cb_cutscene_change_level_for(name: *const c_char);
    fn console_saves_cb_file_get_full_dir(path_id: c_int, out: *mut c_char) -> *mut c_char;
    fn console_saves_cb_level_filename() -> *const c_char;
    fn console_saves_cb_level_script_name() -> *const c_char;
    fn console_saves_cb_date_text() -> *const c_char;
    fn console_saves_cb_living_head() -> *mut c_void;
    fn console_saves_cb_living_next(c: *mut c_void) -> *mut c_void;
    fn console_saves_cb_char_species(c: *mut c_void) -> c_int;
    fn console_saves_cb_species_entry(i: c_int, name: *mut *const c_char) -> c_int;
    fn console_saves_cb_fx_create_world(name: *const c_char, flag: bool) -> c_int;

    // The C runtime.
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn fprintf(fp: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> c_int;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strstr(s: *const c_char, t: *const c_char) -> *mut c_char;
    fn strtol(s: *const c_char, end: *mut *mut c_char, base: c_int) -> i32;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn atof(s: *const c_char) -> f64;
    fn atoi(s: *const c_char) -> c_int;
    fn memmove(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;
}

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
    count(F_PROCESS_COMMAND);
    let v = cv();
    console_saves_get_token();
    rest_of_command_line = *v.command_line_cursor;
    strcpy(addr_of_mut!(original_arg) as *mut c_char, v.token);
    strcpy(na(), v.lowercase_token);
    if debug_command_prefixed != 0 {
        sprintf(sb(), c"next arg is '%s', was originally '%s'\n".as_ptr(), na(), addr_of!(original_arg) as *const c_char);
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
                sprintf(sb(), c"Found float number! %f\n".as_ptr(), w(command_argument_float));
                pr(sb());
            }
            if arg_type & ARG_INT != 0 {
                // MODERN_BUILD: the int as an int.
                sprintf(sb(), c"Found int number! %d\n".as_ptr(), command_argument_int);
                pr(sb());
            }
            if arg_type & ARG_HEX != 0 {
                sprintf(sb(), c"Found hex number! %x\n".as_ptr(), command_argument_int);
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
            sprintf(sb(), c"Error: '%s' invalid type\n".as_ptr(), na());
            pr(sb());
        }
        console_saves_cb_error_jump();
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
        sprintf(sb(), c"Invalid keyword '%s'\n".as_ptr(), na());
        pr(sb());
        return -1;
    }
    if debug_command_prefixed != 0 {
        sprintf(sb(), c"Searching for command '%s'\n".as_ptr(), na());
        pr(sb());
    }

    let mut i: c_int = 0;
    while i < current_command_count {
        let c = Console_commands[i as usize];
        if _stricmp(na(), (*c).name) == 0 {
            if mode == 0 {
                if debug_command_prefixed != 0 {
                    sprintf(sb(), c"Calling function '%s'\n".as_ptr(), na());
                    pr(sb());
                }
                doing_help_for_comand = 0;
                calling_a_command_function = 1;
                checking_status_for_command = 1;
            } else if mode == 1 {
                if debug_command_prefixed != 0 {
                    sprintf(sb(), c"Checking status for '%s'\n".as_ptr(), na());
                    pr(sb());
                }
                calling_a_command_function = 0;
                doing_help_for_comand = 0;
                checking_status_for_command = 1;
            } else {
                if debug_command_prefixed != 0 {
                    sprintf(sb(), c"Doing help for '%s'\n".as_ptr(), na());
                    pr(sb());
                }
                calling_a_command_function = 0;
                doing_help_for_comand = 1;
                checking_status_for_command = 0;
            }

            if let Some(f) = (*Console_commands[i as usize]).callback {
                f();
            } else {
                // The C++ calls through a null pointer (no registered command has one).
                core::hint::black_box(0);
            }

            if mode == 0 {
                console_saves_cb_process_command(-1);
                if arg_type & ARG_NONE == 0 {
                    sprintf(sb(), c"Ignoring the unused command line tail '%s %s'\n".as_ptr(),
                            addr_of!(original_arg) as *const c_char, rest_of_command_line);
                    pr(sb());
                }
            }
            return 0;
        }
        i += 1;
    }

    sprintf(sb(), c"Unknown command '%s'\n".as_ptr(), na());
    pr(sb());
    -1
}

// ---- cmd_script (0x50ac60) --------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_script() {
    count(F_CMD_SCRIPT);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_STRING as c_int);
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
        console_saves_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as c_int);
        if arg_type & ARG_TRUE != 0 {
            *var = 1;
        } else if arg_type & ARG_FALSE != 0 {
            *var = 0;
        } else if arg_type & ARG_NONE != 0 {
            *var ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        sprintf(sb(), c"Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n".as_ptr(),
                name.as_ptr(), var_name.as_ptr());
        pr(sb());
    }
    if checking_status_for_command != 0 {
        let t = if *var != 0 { c"TRUE" } else { c"FALSE" };
        sprintf(sb(), c"%s is %s\n".as_ptr(), name.as_ptr(), t.as_ptr());
        pr(sb());
    }
}

/// The float command macro of 3D (help, then status "%s is %f").
unsafe fn float_command(var: *mut f32, name: &core::ffi::CStr, var_name: &core::ffi::CStr) {
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_FLOAT as c_int);
        *var = command_argument_float;
    }
    if doing_help_for_comand != 0 {
        sprintf(sb(), c"Usage: %s [float]\nSets %s to the specified value.\n".as_ptr(), name.as_ptr(), var_name.as_ptr());
        pr(sb());
    }
    if checking_status_for_command != 0 {
        sprintf(sb(), c"%s is %f\n".as_ptr(), name.as_ptr(), w(*var));
        pr(sb());
    }
}

/// The hand-written float commands: status ("<fmt>" with the value), then the help line.
unsafe fn scaler_command(var: *mut f32, status_fmt: &core::ffi::CStr, help: &core::ffi::CStr) {
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_FLOAT as c_int);
        *var = command_argument_float;
    }
    if checking_status_for_command != 0 {
        sprintf(sb(), status_fmt.as_ptr(), w(*var));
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
        console_saves_cb_process_command(ARG_INT as c_int);
        if command_argument_int >= 1 && command_argument_int <= 30 {
            ai_frame_update_rate = command_argument_int;
        } else {
            pr(c"Invalid range for value\n".as_ptr());
        }
    }
    if checking_status_for_command != 0 {
        sprintf(sb(), c"Ai frame update rate is %d\n".as_ptr(), ai_frame_update_rate);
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
    console_saves_cb_process_command(ARG_INT as c_int);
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
        console_saves_cb_process_command(ARG_INT as c_int);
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
        console_saves_cb_process_command(ARG_STRING as c_int);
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
            sprintf(sb(), c"%s\n".as_ptr(), ai_state_names[i]);
            pr(sb());
        }
    }
}

// ---- camera: zoom_limit (0x4778e0) ------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_zoom_limit() {
    count(F_CMD_ZOOM_LIMIT);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command((ARG_TRUE | ARG_FALSE) as c_int);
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
// The C++ constructs and destroys an unused File; File::File only clears its fields and ~File closes nothing (slot -1),
// so the Rust has none (no effect outside the frame).

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_play_cutscene() {
    count(F_CMD_PLAY_CUTSCENE);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_STRING as c_int);
        console_saves_cb_cutscene_play(na());
    }
    if doing_help_for_comand != 0 {
        pr(c"Usage: play_cutscene <cutscene name>".as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_cmd_play_and_load_cutscene() {
    count(F_CMD_PLAY_AND_LOAD_CUTSCENE);
    if calling_a_command_function != 0 {
        console_saves_cb_process_command(ARG_STRING as c_int);
        console_saves_cb_cutscene_change_level_for(na());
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
    fprintf(fp, c"==============================\n".as_ptr());
    fprintf(fp, c"\tCharacter count for level %s(%s)\n".as_ptr(), console_saves_cb_level_filename(),
            console_saves_cb_level_script_name());
    fprintf(fp, c"\tDate: %s".as_ptr(), date);
    fprintf(fp, c"==============================\n".as_ptr());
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
            fprintf(fp, c"%s\t%d\n".as_ptr(), name, *counts.as_ptr().offset(s as isize));
        }
    }
    fprintf(fp, c"Total number of chars:\t%d\n".as_ptr(), total);
    fprintf(fp, c"\n\n".as_ptr());
    fclose(fp);
    pr(c"done dumping character information to levelchars.txt".as_ptr());
}

// ---- level_create_world_effects (0x4d54e0) -----------------------------------------------------------------------
// The C++'s unused File local is left out (see the cutscene commands).

#[no_mangle]
pub unsafe extern "C" fn rs_console_saves_level_create_world_effects() {
    count(F_LEVEL_CREATE_WORLD_EFFECTS);
    let mut i: c_int = 0;
    while i < level_effect_count {
        let e = (addr_of_mut!(level_effects) as *mut level_effect).offset(i as isize);
        (*e).handle = console_saves_cb_fx_create_world((*e).name.as_ptr(), (*e).flag);
        i += 1;
    }
}
