//! The multiplayer units' data that other code still uses, for `--retire mp_stub` (src/rust/notes/mp_shared.md), under the C++ names and
//! with the values the C++ start-up gave them. The six button tables were written out from the C++ units on 2026-12-23 (a script; the
//! C++ tables stay in the units for --rust). A session never starts, so everything a session writes keeps its start value.
use crate::mp_shared::*;
use core::ffi::c_char;

const fn d(name: &str, pos: [[i32; 2]; 3], flags: i32) -> ButtonDef {
    let mut n = [0u8; 0x24];
    let b = name.as_bytes();
    let mut i = 0;
    while i < b.len() {
        n[i] = b[i];
        i += 1;
    }
    ButtonDef { name: n, pos, flags }
}
const S: ButtonState = ButtonState { flags: 0, bitmap: 0, x: 0, y: 0, w: 0, h: 0 };
/// clang aligns these objects to 16 bytes and may read them with movdqa.
#[repr(C, align(16))]
pub struct Al16<T>(pub T);
#[repr(transparent)]
pub struct Names([*const c_char; 2]);
unsafe impl Sync for Names {}
const SCROLLBAR: Names = Names([c"ScrollBarMid640.tga".as_ptr(), c"ScrollBarMid1024.tga".as_ptr()]);

#[no_mangle]
pub static mut mp_charselect_button_defs: Al16<[ButtonDef; CHARSELECT_NUM_BUTTONS]> = Al16([
    d("PXO-CharCreate", [[0, 0], [0, 0], [0, 0]], 0),
    d("checkbox", [[518, 153], [648, 191], [828, 249]], 0),
    d("checkbox-hilite", [[518, 153], [648, 191], [828, 249]], 4),
    d("checkbox", [[518, 174], [648, 218], [828, 283]], 0),
    d("checkbox-hilite", [[518, 174], [648, 218], [828, 283]], 4),
    d("checkbox", [[518, 195], [648, 244], [828, 318]], 0),
    d("checkbox-hilite", [[518, 195], [648, 244], [828, 318]], 4),
    d("checkbox", [[518, 216], [648, 270], [828, 351]], 0),
    d("checkbox-hilite", [[518, 216], [648, 270], [828, 351]], 4),
    d("CharCreateDeleteHiLite", [[32, 394], [40, 493], [48, 638]], 1),
    d("CharCreateDeletePress", [[32, 394], [40, 493], [48, 638]], 0),
    d("CharCreateProfileHiLite", [[116, 394], [145, 493], [177, 638]], 1),
    d("CharCreateProfilePress", [[116, 394], [145, 493], [177, 638]], 0),
    d("CharCreateSelectHiLite", [[204, 394], [255, 493], [322, 638]], 1),
    d("CharCreateSelectPress", [[204, 394], [255, 493], [322, 638]], 0),
    d("GameListCreateHiLite", [[353, 394], [441, 493], [554, 638]], 1),
    d("GameListCreatePress", [[353, 394], [441, 493], [554, 638]], 0),
    d("CharCreateCancelHiLite", [[511, 420], [639, 525], [820, 673]], 1),
    d("CharCreateCancelPress", [[511, 420], [639, 525], [820, 673]], 0),
    d("Profile-bkgrnd", [[170, 122], [213, 153], [272, 194]], 8),
    d("Icon-GrnClseHilite", [[427, 143], [534, 179], [683, 229]], 9),
    d("Icon-GrnClsePress", [[427, 143], [534, 179], [683, 229]], 8),
    d("Icon-ArrwUPHilite", [[263, 45], [329, 56], [418, 69]], 2),
    d("Icon-ArrwUPPress", [[263, 45], [329, 56], [418, 69]], 0),
    d("Icon-ArrwDNHilite", [[263, 361], [329, 451], [418, 574]], 2),
    d("Icon-ArrwDNPress", [[263, 361], [329, 451], [418, 574]], 0),
    d("Icon-ArrwUPHilite", [[590, 283], [738, 354], [942, 450]], 2),
    d("Icon-ArrwUPPress", [[590, 283], [738, 354], [942, 450]], 0),
    d("Icon-ArrwDNHilite", [[590, 345], [738, 431], [942, 548]], 2),
    d("Icon-ArrwDNPress", [[590, 345], [738, 431], [942, 548]], 0),
    d("Icon-ArrwUPHilite", [[441, 178], [551, 223], [706, 286]], 10),
    d("Icon-ArrwUPPress", [[441, 178], [551, 223], [706, 286]], 8),
    d("Icon-ArrwDNHilite", [[441, 322], [551, 403], [706, 509]], 10),
    d("Icon-ArrwDNPress", [[441, 322], [551, 403], [706, 509]], 8),
]);
#[no_mangle]
pub static mut mp_charselect_buttons: Al16<[ButtonState; CHARSELECT_NUM_BUTTONS]> = Al16([S; CHARSELECT_NUM_BUTTONS]);
#[no_mangle]
pub static mp_charselect_scrollbar_names: Names = SCROLLBAR;
#[no_mangle]
pub static mut gamecreate_button_defs: Al16<[ButtonDef; GAMECREATE_NUM_BUTTONS]> = Al16([
    d("PXO-CreateGame", [[0, 0], [0, 0], [0, 0]], 0),
    d("Icon-ArrwLFHilite", [[123, 142], [154, 178], [194, 224]], 1),
    d("Icon-ArrwLFPress", [[123, 142], [154, 178], [194, 224]], 0),
    d("Icon-ArrwRTHilite", [[192, 142], [240, 178], [308, 224]], 1),
    d("Icon-ArrwRTPress", [[192, 142], [240, 178], [308, 224]], 0),
    d("checkbox", [[96, 240], [120, 300], [158, 388]], 0),
    d("checkbox-hilite", [[96, 240], [120, 300], [158, 388]], 2),
    d("checkbox", [[185, 240], [231, 300], [301, 388]], 0),
    d("checkbox-hilite", [[185, 240], [231, 300], [301, 388]], 2),
    d("checkbox", [[260, 240], [325, 300], [421, 388]], 0),
    d("checkbox-hilite", [[260, 240], [325, 300], [421, 388]], 2),
    d("Icon-ArrwLFHilite", [[58, 440], [73, 550], [89, 702]], 1),
    d("Icon-ArrwLFPress", [[58, 440], [73, 550], [89, 702]], 0),
    d("Icon-ArrwRTHilite", [[127, 440], [159, 550], [203, 702]], 1),
    d("Icon-ArrwRTPress", [[127, 440], [159, 550], [203, 702]], 0),
    d("Icon-ArrwLFHilite", [[174, 440], [218, 550], [275, 702]], 1),
    d("Icon-ArrwLFPress", [[174, 440], [218, 550], [275, 702]], 0),
    d("Icon-ArrwRTHilite", [[243, 440], [304, 550], [389, 702]], 1),
    d("Icon-ArrwRTPress", [[243, 440], [304, 550], [389, 702]], 0),
    d("CreateCancelHiLite", [[297, 413], [371, 516], [491, 671]], 1),
    d("CreateCancelPress", [[297, 413], [371, 516], [491, 671]], 0),
    d("CreateBeginHiLite", [[475, 413], [594, 516], [814, 671]], 1),
    d("CreateBeginPress", [[475, 413], [594, 516], [814, 671]], 0),
]);
#[no_mangle]
pub static mut gamecreate_buttons: Al16<[ButtonState; GAMECREATE_NUM_BUTTONS]> = Al16([S; GAMECREATE_NUM_BUTTONS]);
#[no_mangle]
pub static mut gamelist_button_defs: Al16<[ButtonDef; GAMELIST_NUM_BUTTONS]> = Al16([
    d("PXO-GameList", [[0, 0], [0, 0], [0, 0]], 0),
    d("Icon-ArrwUPHilite", [[614, 85], [768, 103], [981, 133]], 2),
    d("Icon-ArrwUPPress", [[614, 85], [768, 103], [981, 133]], 0),
    d("Icon-ArrwDNHilite", [[614, 376], [768, 470], [981, 598]], 2),
    d("Icon-ArrwDNPress", [[614, 376], [768, 470], [981, 598]], 0),
    d("GameListRefreshHiLite", [[19, 409], [24, 511], [27, 655]], 9),
    d("GameListRefreshPress", [[19, 409], [24, 511], [27, 655]], 0),
    d("GameListJoinHiLite", [[412, 409], [515, 511], [668, 655]], 1),
    d("GameListJoinPress", [[412, 409], [515, 511], [668, 655]], 0),
    d("GameListCreateHiLite", [[477, 409], [596, 511], [753, 662]], 1),
    d("GameListCreatePress", [[477, 409], [596, 511], [753, 662]], 0),
    d("GameListChatHiLite", [[557, 409], [696, 511], [903, 655]], 1),
    d("GameListChatPress", [[557, 409], [696, 511], [903, 655]], 0),
    d("PXO-PasswordPopup", [[170, 174], [213, 218], [272, 278]], 4),
    d("Icon-CheckHilite", [[427, 264], [534, 330], [683, 422]], 5),
    d("Icon-CheckPress", [[427, 264], [534, 330], [683, 422]], 4),
    d("Icon-GrnClseHilite", [[427, 195], [534, 244], [683, 312]], 5),
    d("Icon-GrnClsePress", [[427, 195], [534, 244], [683, 312]], 4),
]);
#[no_mangle]
pub static mut gamelist_buttons: Al16<[ButtonState; GAMELIST_NUM_BUTTONS]> = Al16([S; GAMELIST_NUM_BUTTONS]);
#[no_mangle]
pub static gamelist_scrollbar_names: Names = SCROLLBAR;
#[no_mangle]
pub static mut mp_levelselect_button_defs: Al16<[ButtonDef; LEVELSELECT_NUM_BUTTONS]> = Al16([
    d("PXO-LevelSelect", [[0, 0], [0, 0], [0, 0]], 0),
    d("LevelSelectBackHiLite", [[21, 7], [27, 8], [26, 12]], 1),
    d("LevelSelectBackPress", [[21, 7], [27, 8], [26, 12]], 0),
    d("Icon-ArrwUPHilite", [[621, 20], [776, 25], [992, 28]], 2),
    d("Icon-ArrwUPPress", [[621, 20], [776, 25], [992, 28]], 0),
    d("Icon-ArrwDNHilite", [[621, 159], [776, 199], [992, 250]], 2),
    d("Icon-ArrwDNPress", [[621, 159], [776, 199], [992, 250]], 0),
    d("Icon-ArrwUPHilite", [[387, 256], [484, 320], [617, 406]], 2),
    d("Icon-ArrwUPPress", [[387, 256], [484, 320], [617, 406]], 0),
    d("Icon-ArrwDNHilite", [[387, 422], [484, 528], [617, 671]], 2),
    d("Icon-ArrwDNPress", [[387, 422], [484, 528], [617, 671]], 0),
    d("LevelSelectKickHiLite", [[440, 372], [550, 465], [704, 595]], 1),
    d("LevelSelectKickPress", [[440, 372], [550, 465], [704, 595]], 0),
    d("CreateBeginHiLite", [[475, 413], [594, 516], [814, 671]], 1),
    d("CreateBeginPress", [[475, 413], [594, 516], [814, 671]], 0),
]);
#[no_mangle]
pub static mut mp_levelselect_buttons: Al16<[ButtonState; LEVELSELECT_NUM_BUTTONS]> = Al16([S; LEVELSELECT_NUM_BUTTONS]);
#[no_mangle]
pub static mp_levelselect_scrollbar_names: Names = SCROLLBAR;
#[no_mangle]
pub static mut pxochat_button_defs: Al16<[ButtonDef; PXOCHAT_NUM_BUTTONS]> = Al16([
    d("PXOChat-Bkgrnd", [[0, 0], [0, 0], [0, 0]], 0),
    d("Icon-ArrwUPHilite", [[619, 113], [774, 141], [989, 180]], 2),
    d("Icon-ArrwUPPress", [[619, 113], [774, 141], [989, 180]], 0),
    d("Icon-ArrwDNHilite", [[619, 156], [774, 195], [989, 243]], 2),
    d("Icon-ArrwDNPress", [[619, 156], [774, 195], [989, 243]], 0),
    d("Icon-ArrwUPHilite", [[161, 122], [201, 153], [256, 193]], 2),
    d("Icon-ArrwUPPress", [[161, 122], [201, 153], [256, 193]], 0),
    d("Icon-ArrwDNHilite", [[161, 337], [201, 421], [256, 534]], 2),
    d("Icon-ArrwDNPress", [[161, 337], [201, 421], [256, 534]], 0),
    d("Icon-ArrwUPHilite", [[619, 209], [774, 261], [989, 332]], 2),
    d("Icon-ArrwUPPress", [[619, 209], [774, 261], [989, 332]], 0),
    d("Icon-ArrwDNHilite", [[619, 338], [774, 423], [989, 537]], 2),
    d("Icon-ArrwDNPress", [[619, 338], [774, 423], [989, 537]], 0),
    d("PXOChat-JnChnlHilite", [[199, 113], [249, 141], [311, 181]], 1),
    d("PXOChat-JnChnlPress", [[199, 113], [249, 141], [311, 181]], 0),
    d("PXOChat-JnPrvtHilite", [[210, 152], [263, 190], [311, 243]], 1),
    d("PXOChat-JnPrvtPress", [[210, 152], [263, 190], [311, 243]], 0),
    d("PXOChat-GmLstHilite", [[438, 400], [548, 501], [694, 641]], 1),
    d("PXOChat-GmLstPress", [[438, 400], [548, 501], [694, 641]], 0),
    d("PXOChat-MotDHilite", [[386, 443], [483, 554], [618, 710]], 1),
    d("PXOChat-MotDPress", [[386, 443], [483, 554], [618, 710]], 0),
    d("PXOChat-ExitHilite", [[566, 443], [708, 554], [905, 710]], 1),
    d("PXOChat-ExitPress", [[566, 443], [708, 554], [905, 710]], 0),
    d("Icon-GrnClseHilite", [[0, 0], [0, 0], [959, 32]], 1),
    d("Icon-GrnClsePress", [[0, 0], [0, 0], [959, 32]], 0),
    d("", [[112, 2], [140, 2], [355, 31]], 1),
    d("", [[112, 2], [140, 2], [355, 31]], 0),
    d("PXO-JPBkgrnd", [[170, 122], [213, 153], [272, 195]], 4),
    d("LevelSelectProfileHiLite", [[204, 289], [255, 361], [326, 462]], 5),
    d("LevelSelectProfilePress", [[204, 289], [255, 361], [326, 462]], 4),
    d("LevelSelectProfileHiLite", [[337, 289], [421, 361], [539, 462]], 5),
    d("LevelSelectProfilePress", [[337, 289], [421, 361], [539, 462]], 4),
    d("Icon-GrnClseHilite", [[427, 143], [534, 179], [683, 229]], 5),
    d("Icon-GrnClsePress", [[427, 143], [534, 179], [683, 229]], 4),
]);
#[no_mangle]
pub static mut pxochat_buttons: Al16<[ButtonState; PXOCHAT_NUM_BUTTONS]> = Al16([S; PXOCHAT_NUM_BUTTONS]);
#[no_mangle]
pub static pxochat_scrollbar_names: Names = SCROLLBAR;
#[no_mangle]
pub static mut itemtrade_button_defs: Al16<[ButtonDef; ITEMTRADE_NUM_BUTTONS]> = Al16([
    d("MultiTrade-Bkgrnd", [[0, 0], [0, 0], [0, 0]], 0),
    d("Icon-ArrwUPHilite", [[295, 69], [369, 86], [472, 110]], 4),
    d("Icon-ArrwUPPress", [[295, 69], [369, 86], [472, 110]], 0),
    d("Icon-ArrwDNHilite", [[295, 103], [369, 129], [472, 165]], 4),
    d("Icon-ArrwDNPress", [[295, 103], [369, 129], [472, 165]], 0),
    d("Icon-ArrwUPHilite", [[295, 152], [369, 190], [472, 243]], 4),
    d("Icon-ArrwUPPress", [[295, 152], [369, 190], [472, 243]], 0),
    d("Icon-ArrwDNHilite", [[295, 186], [369, 233], [472, 298]], 4),
    d("Icon-ArrwDNPress", [[295, 186], [369, 233], [472, 298]], 0),
    d("Icon-ArrwUPHilite", [[295, 251], [369, 314], [472, 402]], 4),
    d("Icon-ArrwUPPress", [[295, 251], [369, 314], [472, 402]], 0),
    d("Icon-ArrwDNHilite", [[295, 329], [369, 411], [472, 526]], 4),
    d("Icon-ArrwDNPress", [[295, 329], [369, 411], [472, 526]], 0),
    d("MultiTrade-Ready", [[15, 69], [19, 86], [24, 110]], 0),
    d("MultiTrade-Ready", [[15, 151], [19, 189], [24, 242]], 0),
    d("LevelSelectProfileHiLite", [[46, 373], [58, 466], [74, 597]], 1),
    d("LevelSelectProfilePress", [[46, 373], [58, 466], [74, 597]], 0),
    d("LevelSelectProfileHiLite", [[179, 373], [224, 466], [286, 597]], 1),
    d("LevelSelectProfilePress", [[179, 373], [224, 466], [286, 597]], 0),
    d("Icon-GrnClseHilite", [[277, 21], [346, 26], [443, 34]], 1),
    d("Icon-GrnClsePress", [[277, 21], [346, 26], [443, 34]], 0),
    d("TradeGold-Bkgrnd", [[170, 122], [213, 153], [272, 195]], 8),
    d("LevelSelectProfileHiLite", [[204, 289], [255, 361], [326, 462]], 9),
    d("LevelSelectProfilePress", [[204, 289], [255, 361], [326, 462]], 8),
    d("LevelSelectProfileHiLite", [[337, 289], [421, 361], [539, 462]], 9),
    d("LevelSelectProfilePress", [[337, 289], [421, 361], [539, 462]], 8),
    d("Icon-GrnClseHilite", [[427, 143], [534, 179], [683, 286]], 9),
    d("Icon-GrnClsePress", [[427, 143], [534, 179], [683, 286]], 8),
]);
#[no_mangle]
pub static mut itemtrade_buttons: Al16<[ButtonState; ITEMTRADE_NUM_BUTTONS]> = Al16([S; ITEMTRADE_NUM_BUTTONS]);
#[no_mangle]
pub static itemtrade_scrollbar_names: Names = SCROLLBAR;
#[no_mangle]
pub static mut mp_charselect_scrollbar_bm: i32 = 0;
#[no_mangle]
pub static mut mp_charselect_scrollbar_bm_w: i32 = 0;
#[no_mangle]
pub static mut mp_charselect_scrollbar_bm_h: i32 = 0;
#[no_mangle]
pub static mut gamelist_scrollbar_bm: i32 = 0;
#[no_mangle]
pub static mut gamelist_scrollbar_bm_w: i32 = 0;
#[no_mangle]
pub static mut gamelist_scrollbar_bm_h: i32 = 0;
#[no_mangle]
pub static mut mp_levelselect_scrollbar_bm: i32 = 0;
#[no_mangle]
pub static mut mp_levelselect_thumb_w: i32 = 0;
#[no_mangle]
pub static mut mp_levelselect_thumb_h: i32 = 0;
#[no_mangle]
pub static mut pxochat_scrollbar_bm: i32 = 0;
#[no_mangle]
pub static mut pxochat_thumb_bm_w: i32 = 0;
#[no_mangle]
pub static mut pxochat_thumb_bm_h: i32 = 0;
#[no_mangle]
pub static mut itemtrade_scrollbar_bm: i32 = 0;
#[no_mangle]
pub static mut itemtrade_scrollbar_bm_w: i32 = 0;
#[no_mangle]
pub static mut itemtrade_scrollbar_bm_h: i32 = 0;
#[no_mangle]
pub static mut chat_num_lines: i32 = 0;
#[no_mangle]
pub static mut chat_input_mode: i32 = 0;
#[no_mangle]
pub static mut pxochat_motd: Al16<[u8; 1024]> = Al16([0; 1024]);
#[no_mangle]
pub static mut All_multi_levels: bool = false;
#[no_mangle]
pub static mut multi_path_type: i32 = 1;
#[no_mangle]
pub static mut pxo_cfg: Al16<[u8; 0x610]> = Al16([0; 0x610]);

// ---- The session (never started) ------------------------------------------------------------------------------------------------
#[no_mangle]
pub static mut nw_network_status: i32 = 0;
#[no_mangle]
pub static mut nw_networking_ok: i32 = 0;
#[no_mangle]
pub static mut nw_winsock_started: i32 = 0;
/// "ConnectionSpeed" as nw_init_networking read it.
#[no_mangle]
pub static mut nw_connection_speed: Al16<[u8; 0x400]> = Al16([0; 0x400]);
#[no_mangle]
pub static mut mp_net_port: u16 = 0;
#[no_mangle]
pub static mut mp_trade_state: i32 = 0;
#[no_mangle]
pub static mut itemtrade_gold_input_active: bool = false;
#[no_mangle]
pub static mut pxo_run_updater_on_exit: i32 = 0;
#[no_mangle]
pub static mut mp_net_handle_map: Al16<[i32; 1000]> = Al16([0; 1000]);
/// mp_player *: null without a session (game_flags bit 2 is never set either).
#[no_mangle]
pub static mut mp_local_player: *mut u8 = core::ptr::null_mut();
/// mp_netgame_info: 0x6c bytes.
#[no_mangle]
pub static mut mp_netgame: Al16<[u32; 27]> = Al16([0; 27]);
/// mp_packet_table: 66 records of 0x28 bytes. Only the senders' counters are touched outside the packet layer.
#[no_mangle]
pub static mut mp_packet_table: Al16<[u32; 66 * 10]> = Al16([0; 66 * 10]);
/// The head of the player list (mp_player, 0xc8 bytes): its three timers are invalid (-1), the rest 0, as its constructor left it.
#[no_mangle]
pub static mut mp_player_list: Al16<[u32; 50]> = Al16({
    let mut p = [0u32; 50];
    p[0x2c / 4] = u32::MAX; // join_timer
    p[0x70 / 4] = u32::MAX; // move_update_timer
    p[0x74 / 4] = u32::MAX; // swi_timer
    p
});
