// unnamed_input_0x4343a0.cpp - Sum.exe v1.40, code 0x4343a0-0x4348f6: the "slew" console command, the game
// state's input poll, the mouse input record (player_input) and the camera keys / mouse turn.
// THE FILE NAME IS A PLACEHOLDER: the original .cpp name of this unit is not known (no assert path, no
// strings.tbl section, sum.symbols module "-"; docs/sum-exe/source-map.md "Hand cuts inside the unnamed
// units"). Rename the file when the name turns up.
// Written from the Sum.exe disassembly (build/sum.asm, tools/asm.mjs). Target: VC++ 6.0 (cl 12.00.8966), /O2 /Ob1.
// Confidence per function: exact (control flow, calls, constants and globals match), likely (same, but one
// detail of statement order or expression form is a guess), unsure (the shape itself is a guess).
//
// Unit range (decomp52, NOTES.md): player.cpp ends with its last RET at 0x43439f; this unit starts with
// the static initialiser thunk of ccmd_slew (static_initializers entry 110) and ends with slew_set_enabled
// (0x4348b0-0x4348f6). The optimised initialisers 0x434900-0x4349a5 that follow (entries 111-113) construct
// the cutscene object, the 85 cutscene entries and the cutscene pool: those objects sit inside the cutscene
// file's .bss (0x5fccc0-0x609f3b, interleaved with variables only the unoptimised cutscene code uses), so
// they are that file's (game/unnamed_cutscene_0x434900.cpp, D3201), not this one's. Whether this unit and
// the cutscene file are one translation unit is open (both are adjacent in .text, .data and .bss).
// Data: .data 0x593948-0x593999 (the five literals), .bss 0x5fcca8-0x5fccb8 (player_input 0x5fcc98 is
// player.cpp's, as player.cpp has it).

#include "vsdk/os/console.h"
#include "vsdk/os/key.h"
#include "vsdk/os/mouse.h"
#include "vsdk/os/profile.h"
#include "vsdk/gr/gr.h"
#include "summoner/summoner.h"
#include "summoner/player/player.h"
#include "summoner/multi/multi.h"
#include "summoner/interface/interface.h"
#include "engine/camera/camera.h"
#include "levelscripts/level_scripts.h"
#include "experimental/experimental.h"   // FIXED_BUILD only (widescreen)
#ifdef MODERN_BUILD
#include "vsdk/ui/ui.h"                  // ui_process, for the script editor (input_drain_events)
#include "modern/modern.h"               // modern_ini_int: the editor fix is for agent mode only (lead, 2026-12-20)
#endif
#ifdef RUST_INPUT_OS
#define INPUT_OS_UNIT                                  // the Rust port's rename windows and check-mode recorder (input_os)
#include "engine/rust/input_os_rust.h"
#endif

#ifdef FIXED_BUILD
// fixed build: widescreen. This unit's reads of the cursor (the mouse record for world clicks, the camera's
// edge turn) are world code: the raw position, not the interface's shifted one.
#define game_mouse_x exp_mouse_raw_x
#define game_mouse_y exp_mouse_raw_y
#endif

// DirectInput scan codes this unit reads (vsdk/os/key.h has no names for them).
#define DIK_LCONTROL 0x1d
#define DIK_GRAVE    0x29
#define DIK_LSHIFT   0x2a
#define DIK_RSHIFT   0x36
#define DIK_LMENU    0x38
#define DIK_RCONTROL 0x9d
#define DIK_RMENU    0xb8
#define DIK_UP       0xc8
#define DIK_LEFT     0xcb
#define DIK_RIGHT    0xcd
#define DIK_DOWN     0xd0

// Slew mode is on while the camera's follow bit (camera +0xc bit 0) is clear (slew_set_enabled(1) sets the
// follow flags (false, true)). An inline of the original's (name ours): both tests are `not al; test al, 1`.
static inline bool slew_mode_on() { return !(game_camera.flags & 1); }

// ---- .bss (0x5fcca8-0x5fccb8) ----------------------------------------------------------------------
// 0x4343a0 init_ccmd_slew_thunk (jmp; static_initializers entry 110). Confidence: exact.
// 0x4343b0 init_ccmd_slew (console_command::console_command(0x5fcca8, "slew", "Toggles Slew Mode", cmd_slew)).
//          Confidence: exact.
#ifdef RUST_DATA_SCREENS_HAND   // data-to-rust
extern console_command ccmd_slew;
#else
console_command ccmd_slew("slew", "Toggles Slew Mode", cmd_slew);   // 0x5fcca8
#endif   // data-to-rust
#ifdef RUST_DATA_SCREENS_HAND   // the start-up slot (engine/rust/startup_rust.h; src/rust/pathfinding/src/startup/game_input.rs)
#include "engine/rust/startup_rust.h"
STARTUP_SLOT(game_input)
#endif
#ifdef RUST_DATA_SCREENS_AUTO   // data-to-rust
extern bool combat_mode;
extern bool player_mouse_held;
extern bool camera_edge_mouse_held;
extern bool camera_edge_turn_blocked;
#else
bool combat_mode;                     // 0x5fccb4 (declared in player.h; the hud and gameplay.cpp use it)
bool player_mouse_held;               // 0x5fccb6
bool camera_edge_mouse_held;          // 0x5fccb7 (name ours)
bool camera_edge_turn_blocked;        // 0x5fccb8 (name ours)
#endif   // data-to-rust

#ifndef RUST_INPUT_OS_RETIRED   // link-build --retire: src/rust/notes/retire.md
#ifdef RUST_INPUT_OS
#define cmd_slew cpp_cmd_slew
#endif
// 0x4343d0  Confidence: exact (VC6 byte match, match24; was likely) (the two `not al; test al, 1` tests are slew_mode_on(), each an if / else of two calls, D8304).
void cmd_slew()
{
    if (calling_a_command_function) {
        if (slew_mode_on())
            slew_set_enabled(0);
        else
            slew_set_enabled(1);
    }
    if (checking_status_for_command) {
        if (slew_mode_on())
            print_to_console("Slew mode is on\n", 0);
        else
            print_to_console("Slew mode is off\n", 0);
    }
    if (doing_help_for_comand)
        print_to_console("Usage: slew\n", 0);
}
#undef cmd_slew

#ifdef RUST_INPUT_OS
#define input_drain_events cpp_input_drain_events
#endif
// 0x434440  Confidence: exact. Polls until no key is left; the interface sees the keys in single player,
// in a conversation (game_flags 0x101) and in multiplayer once the local player's state is 5 or more.
void input_drain_events()
{
    int key;

    do {
        key = PollInputEvents();
#ifdef MODERN_BUILD
        // The script editor's windows (game_flags 0x80) get the mouse and the keys. In v1.40 nothing in state 4
        // calls ui_process (its only callers are state_loadgame_frame 0x4323b1 and ui_poll_and_process 0x432879,
        // whose callers are the help, loading and automap states), so the editor's buttons, lists and input boxes
        // were drawn but never answered, in the original as in ours (src/rust/notes/editor-trial.md, 2026-12-20).
        // Outside the editor nothing changes. The trial patches the same lines into Sum.exe with pokecode.
        // Only in agent mode ([Debug] Agent=1): the original's editor never answered a player, and whether players of the
        // 64-bit build get a working editor is the owner's decision (asked 2026-12-20). input_os.rs has the same (2026-12-21).
        static int editor_input = -1;
        if (editor_input < 0)
            editor_input = modern_ini_int("Debug", "Agent", 0) != 0;
        if ((game_flags & 0x80) && editor_input)
            key = ui_process(key, 1);
#endif
        if ((game_flags & (GF_SINGLE_PLAYER | GF_CONVERSATION))
            || (mp_local_player != NULL && mp_local_player->type >= 5))
            key = interface_frame(key);
    } while (key != 0);
}
#undef input_drain_events

#ifdef RUST_INPUT_OS
#define player_input_frame cpp_player_input_frame
#endif
// 0x434470  Confidence: exact (camera_frame is a tail jump).
void player_input_frame()
{
    if (game_flags & GF_NO_INPUT)
        return;
    input_drain_events();
    if (interface_screen_is_fullscreen())
        return;
    player_read_mouse_input(player_input);
    camera_process_input(player_input);
    game_camera.frame();
}
#undef player_input_frame

#ifdef RUST_INPUT_OS
#define player_read_mouse_input cpp_player_read_mouse_input
#endif
// 0x4344b0  Confidence: exact (the profile_label text is ours: the inline constructor leaves only the EH
// state store, the unwind funclet 0x57c020 calls ~profile_label at 0x434650, as in pathfinding.cpp).
// in = {flags, mouse x, mouse y}. The left click ASSIGNS 4, so the Shift, Alt and right-button bits set
// above are dropped on the frame of a left click (observed; whether any reader needs them then is open).
void player_read_mouse_input(unsigned int *in)
{
    profile_label label("player_read_mouse_input");
    bool over_panel;

    if ((game_flags & (GF_CONVERSATION | GF_PARTY_DEAD)) || ui_message_box_is_active())
        return;
    memset(in, 0, 12);
    in[1] = game_mouse_x;
    in[2] = game_mouse_y;
    if (key_is_down(DIK_LSHIFT) || key_is_down(DIK_RSHIFT))
        in[0] |= PI_SHIFT;
    if (key_is_down(DIK_LMENU) || key_is_down(DIK_RMENU))
        in[0] |= PI_ALT;
    over_panel = interface_mouse_over_panel();
    if (!over_panel) {
        if (mouse_was_pressed(1))
            in[0] |= PI_RIGHT_PRESSED;
        if (mouse_was_released(1))
            in[0] |= PI_RIGHT_RELEASED;
    }
    if (player_mouse_held && mouse_is_down(0)) {
        if (mouse_time_since_press(0) >= 400)
            in[0] |= PI_LEFT_HELD;
    } else {
        move_target_decal_visible = true;
        player_mouse_held = false;
    }
    if (!over_panel && mouse_was_pressed(0)) {
        player_mouse_held = true;
        in[0] = PI_LEFT_CLICK;
        if (key_is_down(DIK_LCONTROL) || key_is_down(DIK_RCONTROL))
            in[0] |= PI_CTRL_CLICK;
        if (key_is_down(DIK_GRAVE)) {
            if (key_is_down(DIK_LSHIFT))
                in[0] |= PI_GRAVE_SHIFT;
            else
                in[0] |= PI_GRAVE;
        }
        move_target_decal_visible = false;
    }
}
#undef player_read_mouse_input

// 0x434650 profile_label::~profile_label (vsdk/os/profile.h): the inline destructor's COMDAT, emitted in
// this unit after its first user and kept by the linker for all 91 callers (identical bare RETs folded).
// Compiler-generated from the header; nothing to write. Confidence: exact.

#ifdef RUST_INPUT_OS
#define camera_process_input cpp_camera_process_input
#endif
// 0x434660  Confidence: exact (VC6 byte match, match24; was likely) (local order; the dead edge test below is reproduced as the code has it).
// Left / Right (and the screen edges) turn, Up / Down and the wheel zoom; on the world map (level 4) only
// the turn. GAME BUG (latent, NOTES.md B1): camera_edge_mouse_held is set from PI_LEFT_HELD just before the test
// `camera_edge_mouse_held && !(in[0] & PI_LEFT_HELD)`, which can never be true, so
// camera_edge_turn_blocked is never set and the edge turn is never suppressed after a held drag.
void camera_process_input(unsigned int *in)
{
    float yaw;
    float zoom;
    int dx, dy, dz;

    if (game_flags & GF_CONVERSATION)
        return;
    if ((game_flags & 0x80) && !script_editor_no_window_open())
        return;
    zoom = 0;
    if (cur_level_index == 4) {
        yaw = camera_key_yaw();
    } else {
        yaw = camera_key_yaw();
        zoom = camera_key_zoom();
    }
    if (config_invert_camera)
        yaw = -yaw;
    // D8303: the binary loads the whole word and shifts AL (mov eax, [esi]; shr al, 4; and al, 1): a one-bit
    // bool field of a copied input word. Reproduced through a local copy read as bool bit-fields (device).
    struct bits { bool b0 : 1; bool b1 : 1; bool b2 : 1; bool b3 : 1; bool left_held : 1; };
    unsigned int v = in[0];
#ifdef FIXED_BUILD
    // FIXED_BUILD: K191 EdgeTurnAfterDrag
    // Keep last frame's held-drag bit, so the release test below can see "held last frame, not now".
    bool was_held = camera_edge_mouse_held;
#endif
    camera_edge_mouse_held = ((bits *)&v)->left_held;
    if (game_mouse_x < 3 || game_mouse_x > gr_screen_width() - 4) {
#ifdef FIXED_BUILD
        // part of FIXED_BUILD K191
        if (was_held && !((in[0] >> 4) & 1)) {
#else
        if (camera_edge_mouse_held & (~in[0] >> 4) & 1) {
#endif
            camera_edge_mouse_held = false;
            camera_edge_turn_blocked = true;
        } else if (!camera_edge_turn_blocked && !mouse_is_down(0) && !mouse_is_down(1)) {
            if (game_mouse_x < 3)
                yaw -= 1.0f;
            else
                yaw += 1.0f;
        }
    }
    int screen = interface_get_screen();
    if (screen != 4 && (screen <= 0x12 || screen > 0x14)) {
        mouse_get_delta(&dx, &dy, &dz);
        if (dz > 0)
            zoom -= 10.0f;
        else if (dz < 0)
            zoom += 10.0f;
    }
    if (camera_edge_turn_blocked == true && game_mouse_x > 2 && game_mouse_x < gr_screen_width() - 3)
        camera_edge_turn_blocked = false;
    float extra = camera_key_extra_axis();
    game_camera.set_input(config_camera_speed * yaw, config_camera_speed * zoom,
                          config_camera_speed * extra);
}
#undef camera_process_input

#ifdef RUST_INPUT_OS
#define camera_key_yaw cpp_camera_key_yaw
#endif
// 0x434840  Confidence: exact. key_down_time(Left) - key_down_time(Right), truncated (_ftol).
int camera_key_yaw()
{
    return (int)(key_down_time(DIK_LEFT) - key_down_time(DIK_RIGHT));
}
#undef camera_key_yaw

#ifdef RUST_INPUT_OS
#define camera_key_zoom cpp_camera_key_zoom
#endif
// 0x434870  Confidence: exact. key_down_time(Down) - key_down_time(Up): the zoom rate (camera +0x240).
int camera_key_zoom()
{
    return (int)(key_down_time(DIK_DOWN) - key_down_time(DIK_UP));
}
#undef camera_key_zoom

#ifdef RUST_INPUT_OS
#define camera_key_extra_axis cpp_camera_key_extra_axis
#endif
// 0x4348a0  Confidence: exact. The third camera axis (camera +0x244); no key drives it.
int camera_key_extra_axis()
{
    return 0;
}
#undef camera_key_extra_axis

#ifdef RUST_INPUT_OS
#define slew_set_enabled cpp_slew_set_enabled
#endif
// 0x4348b0  Confidence: exact (camera_pop_state is a tail jump).
void slew_set_enabled(int on)
{
    if (on) {
        movement_init(10.0f, 1.0f, 0.1f, 0.1f);
        game_camera.push_state();
        game_camera.set_follow_flags(false, true);
    } else {
        game_camera.pop_state();
    }
}
#undef slew_set_enabled
#endif // RUST_INPUT_OS_RETIRED
