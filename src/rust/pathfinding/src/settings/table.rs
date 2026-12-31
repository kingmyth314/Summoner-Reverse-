//! The one table of the player's settings: every key of summonerfix.ini a player may set, and the options of summoner.cfg (the game's own
//! Options screen). Per setting: where it is stored, what kind of value it is and which values are allowed, the default, the page it belongs
//! to, when a change takes effect, and its texts. The Windows settings window takes its keys, defaults, limits, lists and labels from here;
//! the pages the game will draw itself (src/rust/notes/r19-settings.md) read the same entries. Nothing here calls Windows or the game.
//! [Debug] keys are test keys and never appear. [KeyBindings] and [ConsoleKeys] are lists, not settings: keys.rs has them.
//! tools/check.mjs reads the `key!` names here and fails when the game does not read one of them.
use super::ini::{atof, atoi, key, Key};
use super::keys::{is_none, key_code};
use alloc::format;
use alloc::vec::Vec;

/// The file a setting lives in.
pub enum Store {
    /// summonerfix.ini.
    Ini(Key),
    /// summoner.cfg: 0x40 bytes, the game's SummonerOptions; the offset and what is there.
    Cfg(usize, Raw),
}

/// How summoner.cfg holds a value.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Raw {
    Byte,
    Int,
    Float,
}

/// A list's row: the value as the file has it, and its text.
pub type Row = (&'static str, &'static str);

pub enum Kind {
    /// "0" or "1".
    Switch,
    /// One of some words (case ignored).
    Words(&'static [Row]),
    /// One of some numbers, compared as numbers; a file may hold another number, which then gets a row of its own.
    Numbers(&'static [Row]),
    /// A whole number. `zero`: 0 is allowed too and means something else (off, or the game's own).
    Int { lo: i32, hi: i32, step: i32, zero: bool },
    /// A number with a fraction. `empty`: no text is allowed and means the game's own value.
    Real { lo: f64, hi: f64, step: f64, empty: bool },
    /// Any number above 0, or no text for the game's own value; a slider offers `lo` to `hi`.
    Positive { lo: f64, hi: f64, step: f64 },
    /// A keyboard key by name, or none.
    KeyName,
    /// A key or one of the game's three mouse buttons by name, or none.
    Input,
    /// A width or height that a list sets together with others.
    Size,
    /// A graphics card by name, or Automatic (graphics_cards.rs). A name that is not here now is kept: the game then takes Automatic.
    Card,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Game,
    Display,
    Sound,
    Controls,
    Controller,
    Extras,
    /// The mods (mods_page.rs): no setting has it as its page.
    Mods,
}

/// When the running game follows a change: it watches the file, or the settings pages hand it over (live.rs: the frame cap, the view, VSync, the render scale
/// and sharpness, the window; Mode=Exclusive still needs the restart). The evidence per setting: src/rust/notes/r19-settings.md, r19-live.md.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum When {
    Now,
    Restart,
}

pub struct Setting {
    pub store: Store,
    pub kind: Kind,
    /// The default, as the file would have it.
    pub def: &'static str,
    pub page: Page,
    pub when: When,
    /// The settings window's text ("" = the window does not show it).
    pub label: &'static str,
    /// The short name for a page drawn by the game.
    pub name: &'static str,
    pub help: &'static str,
}

impl Setting {
    /// The key in summonerfix.ini. Only for settings that live there (`every_window_setting_is_in_the_ini`).
    pub const fn key(&self) -> &Key {
        match &self.store {
            Store::Ini(k) => k,
            Store::Cfg(..) => panic!("this setting is in summoner.cfg"),
        }
    }

    pub fn is_ini(&self) -> bool {
        matches!(self.store, Store::Ini(_))
    }

    /// The default as a whole number (0 for one that is not a number).
    pub fn def_int(&self) -> i32 {
        atoi(self.def.as_bytes())
    }

    /// The rows of a list.
    pub fn rows(&self) -> &'static [Row] {
        match self.kind {
            Kind::Words(r) | Kind::Numbers(r) => r,
            _ => &[],
        }
    }

    /// The row of a value.
    pub fn row_of(&self, v: &[u8]) -> Option<usize> {
        match self.kind {
            Kind::Words(r) => r.iter().position(|r| v.eq_ignore_ascii_case(r.0.as_bytes())),
            Kind::Numbers(r) => r.iter().position(|r| atof(r.0.as_bytes()) == atof(v)),
            _ => None,
        }
    }

    /// Whether the player may set this.
    pub fn valid(&self, v: &[u8]) -> bool {
        match self.kind {
            Kind::Switch => v == b"0" || v == b"1",
            Kind::Words(_) => self.row_of(v).is_some(),
            Kind::Numbers(_) => !v.is_empty(),
            Kind::Int { lo, hi, zero, .. } => {
                let n = atoi(v);
                !v.is_empty() && ((lo..=hi).contains(&n) || (zero && n == 0))
            }
            Kind::Real { lo, hi, empty, .. } => if v.is_empty() { empty } else { (lo..=hi).contains(&atof(v)) },
            Kind::Positive { .. } => v.is_empty() || atof(v) > 0.0,
            Kind::KeyName => is_none(v) || (1..0x100).contains(&key_code(v)),
            // the game reads keys and its three mouse buttons (codes to 0x102)
            Kind::Input => is_none(v) || (0..0x103).contains(&key_code(v)),
            Kind::Size => atoi(v) >= 0,
            Kind::Card => true,
        }
    }
}

const fn ini(k: Key, kind: Kind, def: &'static str, page: Page, when: When, label: &'static str, name: &'static str, help: &'static str) -> Setting {
    Setting { store: Store::Ini(k), kind, def, page, when, label, name, help }
}

const fn cfg(at: usize, raw: Raw, kind: Kind, def: &'static str, page: Page, when: When, name: &'static str, help: &'static str) -> Setting {
    Setting { store: Store::Cfg(at, raw), kind, def, page, when, label: "", name, help }
}

use Page::*;
use When::*;

// ---- [Display] -----------------------------------------------------------------------------------------------------------------------------

/// Direct3D and Glide are not in this game (it starts OpenGL for them), so an ini that names them shows OpenGL and keeps its line.
pub static RENDERER: Setting = ini(key!("Display", "Renderer"), Kind::Words(&[("OpenGL", "OpenGL (recommended)"), ("Vulkan", "Vulkan")]), "OpenGL", Display, Restart,
    "Renderer:", "Renderer", "What draws the game. OpenGL is recommended.");
pub static MODE: Setting = ini(key!("Display", "Mode"),
    Kind::Words(&[("Fullscreen", "Fullscreen (borderless, your screen's resolution)"), ("Window", "In a window"), ("Exclusive", "Fullscreen, exclusive")]), "Fullscreen", Display, Now,
    "Show the game:", "Window mode", "Borderless full screen, a window, or full screen with its own display mode.");
/// "Auto" or a number; the list sets it together with GameHeight.
pub static GAME_WIDTH: Setting = ini(key!("Display", "GameWidth"), Kind::Size, "Auto", Display, Restart,
    "Game resolution:", "Interface layout", "The size the interface is laid out in. Auto follows your screen. The world is always sharp.");
pub static GAME_HEIGHT: Setting = ini(key!("Display", "GameHeight"), Kind::Size, "768", Display, Restart, "Game resolution:", "", "");
pub static INTERFACE_SCALE: Setting = ini(key!("Display", "InterfaceScale"),
    Kind::Numbers(&[("150", "150%"), ("133", "133%"), ("125", "125%"), ("120", "120%"), ("110", "110%"), ("100", "100% (the original size)"), ("90", "90%"), ("80", "80%"), ("75", "75%"), ("67", "67%"), ("50", "50%")]), "100", Display, Restart,
    "Interface size:", "Interface size", "How large the interface is. Above 100% needs a wide screen and enlarges what is shown in play, not menus and panels.");
/// text_size.rs (round 21).
pub static TEXT_SIZE: Setting = ini(key!("Display", "TextSize"), Kind::Numbers(&[("100", "100% (the original size)"), ("125", "125%"), ("150", "150%")]), "100", Display, Restart,
    "Text size:", "Text size", "Larger conversations, messages, item texts and journal, to read from a distance.");
pub static WINDOW_WIDTH: Setting = ini(key!("Display", "WindowWidth"), Kind::Size, "1600", Display, Now, "Window size:", "Window size", "The size of the game's window.");
pub static WINDOW_HEIGHT: Setting = ini(key!("Display", "WindowHeight"), Kind::Size, "1200", Display, Now, "Window size:", "", "");
pub static EXCLUSIVE_WIDTH: Setting = ini(key!("Display", "ExclusiveWidth"), Kind::Size, "0", Display, Restart,
    "Exclusive mode:", "Exclusive display mode", "The display mode of exclusive full screen.");
pub static EXCLUSIVE_HEIGHT: Setting = ini(key!("Display", "ExclusiveHeight"), Kind::Size, "0", Display, Restart, "Exclusive mode:", "", "");
pub static EXCLUSIVE_REFRESH: Setting = ini(key!("Display", "ExclusiveRefresh"), Kind::Size, "0", Display, Restart, "Exclusive mode:", "", "");
pub static CENTER_MENUS: Setting = ini(key!("Display", "CenterMenus"), Kind::Switch, "1", Display, Restart,
    "Centre the menus on wide screens", "Centre the menus", "On a wide screen, menus sit in the middle.");
pub static CENTER_HUD: Setting = ini(key!("Display", "CenterHud"), Kind::Switch, "1", Display, Restart,
    "Centre the HUD and in-game screens on wide screens", "Centre the HUD", "On a wide screen, the bar at the bottom and the in-game screens sit in the middle.");
pub static SIDE_PANELS: Setting = ini(key!("Display", "SidePanelsOverWorld"), Kind::Switch, "1", Display, Restart,
    "Keep the world full width behind the map, spells and skills panels", "World behind panels", "The world stays full width behind the map, spells and skills panels.");
pub static FIELD_OF_VIEW: Setting = ini(key!("Display", "FieldOfView"), Kind::Real { lo: 40.0, hi: 110.0, step: 1.0, empty: true }, "", Display, Now,
    "Field of view:", "Field of view", "In degrees, for a 4:3 picture. Empty is the game's own, 73.74.");
pub static ANTIALIASING: Setting = ini(key!("Display", "Antialiasing"), Kind::Numbers(&[("0", "Off"), ("2", "2x MSAA"), ("4", "4x MSAA"), ("8", "8x MSAA")]), "0", Display, Restart,
    "Anti-aliasing:", "Anti-aliasing", "Smooths the edges of the 3D world.");
/// Not in the window.
pub static ANISOTROPIC_FILTER: Setting = ini(key!("Display", "AnisotropicFilter"), Kind::Numbers(&[("0", "Off"), ("2", "2x"), ("4", "4x"), ("8", "8x"), ("16", "16x")]), "16", Display, Now,
    "", "Sharper slanted surfaces", "Anisotropic filtering: floors and walls stay sharp into the distance. Off is the original look.");
/// mipmaps.rs (round 22).
pub static MIPMAPS: Setting = ini(key!("Display", "Mipmaps"), Kind::Switch, "1", Display, Now,
    "", "Calm distant textures", "Fine lines and patterns such as twigs, rails and clothes flicker less in the distance. Off is the original look.");
pub static RENDER_SCALE: Setting = ini(key!("Display", "RenderScale"),
    Kind::Numbers(&[("1", "1 (native)"), ("0.77", "0.77 (FSR 1 Ultra Quality)"), ("0.67", "0.67 (FSR 1 Quality)"), ("0.59", "0.59 (FSR 1 Balanced)"),
                    ("0.5", "0.5 (FSR 1 Performance)"), ("1.5", "1.5 (supersampling)"), ("2", "2 (supersampling)")]), "1", Display, Now,
    "Render scale:", "Render scale", "Vulkan only. Below 1 is faster and scaled up with FSR 1; above 1 is smoother.");
pub static PIXEL_LIGHT: Setting = ini(key!("Display", "PixelLight"), Kind::Switch, "0", Display, Now,
    "", "Smooth light", "Vulkan only. Torches, spells and lamps light characters and the ground evenly, without visible triangles.");
pub static FSR_SHARPNESS: Setting = ini(key!("Display", "FsrSharpness"),
    Kind::Numbers(&[("0", "0 (strongest)"), ("0.2", "0.2 (default)"), ("0.5", "0.5"), ("1", "1"), ("2", "2 (softest)")]), "0.2", Display, Now,
    "FSR sharpening:", "FSR sharpening", "Vulkan only, with a render scale below 1.");
/// real_shadows.rs, round 21.
pub static SHADOWS: Setting = ini(key!("Display", "Shadows"), Kind::Words(&[("Original", "Original (round)"), ("Off", "Off"), ("Real", "Real (Vulkan)")]), "Real", Display, Now,
    "Shadows:", "Character shadows", "Real: each character's own moving shape. Needs Vulkan; with OpenGL it looks like the original.");
/// ambient_shade.rs, round 21.
pub static AMBIENT_SHADE: Setting = ini(key!("Display", "AmbientShade"), Kind::Switch, "0", Display, Now,
    "", "Soft shading in corners", "Vulkan only. Corners, and the ground beside walls and things, are a little darker.");
/// glow.rs, round 22.
pub static GLOW: Setting = ini(key!("Display", "Glow"), Kind::Switch, "0", Display, Now,
    "", "Glow around fire and magic", "Vulkan only. Fire, lamps and spells shine softly into the picture around them.");
/// look.rs, round 22. Not in the window.
pub static COMPARE_KEY: Setting = ini(key!("Display", "CompareKey"), Kind::KeyName, "", Display, Now,
    "", "Compare key (hold)", "While you hold it in play you see the original look. Let go and yours is back.");
/// Not in the window.
pub static BRIGHTNESS_METHOD: Setting = ini(key!("Display", "Brightness"),
    Kind::Words(&[("Auto", "Automatic"), ("Shader", "In the picture"), ("Ramp", "The monitor's gamma"), ("Off", "Off")]), "Auto", Display, Restart,
    "", "Brightness method", "OpenGL only. How the brightness slider is applied.");
/// Read when Vulkan starts (device.rs vk_pick_gpu). Not in the window.
pub static GRAPHICS_CARD: Setting = ini(key!("Display", "GraphicsCard"), Kind::Card, "Automatic", Display, Restart,
    "", "Graphics card", "Vulkan only. Automatic takes a separate graphics card before the one in the processor.");
/// Not in the window.
pub static VULKAN_PRESENT: Setting = ini(key!("Display", "VulkanPresent"),
    Kind::Words(&[("Auto", "Automatic (follows VSync)"), ("Fifo", "Fifo (vsync)"), ("Mailbox", "Mailbox"), ("Immediate", "Immediate")]), "Auto", Display, Restart,
    "", "Vulkan present mode", "Vulkan only.");

// ---- [Game] --------------------------------------------------------------------------------------------------------------------------------

pub static SPEED_BADGE: Setting = ini(key!("Game", "SpeedBadge"), Kind::Switch, "1", Display, Now,
    "Show \"FAST x3\" while the speed key's fast mode is on", "Show the fast mode sign", "Shows \"FAST x3\" while fast mode is on.");
pub static SPEED_KEY: Setting = ini(key!("Game", "SpeedKey"), Kind::KeyName, "F11", Controls, Now, "Fast mode on/off (or hold)", "Fast mode key", "Makes the game run faster.");
pub static CONFIG_KEY: Setting = ini(key!("Game", "ConfigKey"), Kind::KeyName, "F10", Controls, Now, "Open this window while playing", "Settings key", "Opens the settings while playing.");
/// A word the game compares with Hold: anything else toggles.
pub static SPEED_MODE: Setting = ini(key!("Game", "SpeedMode"), Kind::Words(&[("Toggle", "Press to switch"), ("Hold", "Hold")]), "Toggle", Controls, Now,
    "Speed key toggles (off = hold)", "Fast mode key works by", "Press once to switch fast mode on and off, or hold the key.");
/// Not in the window.
pub static SPEED_FACTOR: Setting = ini(key!("Game", "SpeedFactor"), Kind::Real { lo: 1.0, hi: 8.0, step: 0.5, empty: false }, "3", Controls, Now,
    "", "Fast mode speed", "How many times faster. High values may make movement less reliable.");
pub static SKIP_MOVIES: Setting = ini(key!("Game", "SkipIntroMovies"), Kind::Switch, "0", Game, Restart, "Skip intro movies", "Skip the logo movies", "The game starts at the main menu.");
pub static CAMERA_ZOOM: Setting = ini(key!("Game", "CameraZoomMax"), Kind::Positive { lo: 1.0, hi: 5.0, step: 0.25 }, "", Game, Restart,
    "Camera zoom-out limit:", "Camera zoom-out limit", "How far the camera can go back. The standard game is 1.");
pub static INTERACT_RANGE: Setting = ini(key!("Game", "InteractRange"), Kind::Positive { lo: 5.0, hi: 30.0, step: 1.0 }, "", Game, Restart,
    "Talk / use range:", "Talk and use range", "From how far you can talk and use. The standard game is 5.");
pub static CONTAINER_RANGE: Setting = ini(key!("Game", "ContainerRange"), Kind::Positive { lo: 5.0, hi: 30.0, step: 1.0 }, "", Game, Restart,
    "Container open range:", "Container range", "From how far you can open containers. The standard game is 5.");

/// The rule is read by the game's spells and walls of fire (the owner, 2026-12-25; round 19, skirmish).
pub static FRIENDLY_FIRE: Setting = ini(key!("Game", "FriendlyFire"), Kind::Words(&[("Original", "Original"), ("Off", "Off"), ("On", "On")]), "Original", Game, Now,
    "Friendly fire:", "Friendly fire", "Original: some area spells hurt your own side too. Off: your side's spells never do. On: even more of them do, enemies' spells too.");

/// Read at each quicksave and quick load (features/quicksave.rs, round 20). 1 is the original's one file.
pub static QUICKSAVE_SLOTS: Setting = ini(key!("Game", "QuicksaveSlots"), Kind::Int { lo: 1, hi: 10, step: 1, zero: false }, "3", Game, Now,
    "Quicksave files in turn (1-10; 1 = as the original game):", "Quicksave files", "Used in turn, the oldest is replaced. Quick load takes the newest. 1 is the original game.");

/// The item window reads it each time it opens (round 20).
pub static ITEM_COMPARISON: Setting = ini(key!("Game", "ItemComparison"), Kind::Switch, "1", Game, Now,
    "Compare an item with the one worn", "Item comparison", "The item window also shows what the chosen hero wears there, and the difference.");

/// Both read once a second (fight_info.rs, round 22). Not in the window.
pub static HEALTH_BARS: Setting = ini(key!("Game", "HealthBars"), Kind::Words(&[("Original", "Under the mouse"), ("Hurt", "All who are hurt"), ("All", "Everyone")]), "Original", Game, Now,
    "", "Health bars", "Whose health is shown over the head. Red is an enemy, green your side. Under the mouse: the original.");
pub static ENEMY_INFO: Setting = ini(key!("Game", "EnemyInfo"), Kind::Switch, "0", Game, Now,
    "", "Enemy's name and effects", "A box: name, level, health and effects of the enemy under the mouse, or the one you attack.");
/// Read each time the map is opened (map_notes.rs, round 22).
pub static MAP_NOTES: Setting = ini(key!("Game", "MapNotes"), Kind::Switch, "1", Game, Now,
    "Names and the text of your notes on the map", "Names and notes on the map", "Shows known exits and traders and all your notes. Ctrl + click on the map writes a note.");

/// Held, it shows names; read once a second (round 20).
pub static LOOT_KEY: Setting = ini(key!("Game", "LootKey"), Kind::KeyName, "V", Controls, Now,
    "Show names of things to take (hold)", "Show loot key", "Hold it to see the names of bags, gold, chests and crates nearby.");
/// photo.rs.
pub static PHOTO_KEY: Setting = ini(key!("Game", "PhotoKey"), Kind::KeyName, "", Controls, Now,
    "Photo mode", "Photo mode key", "Stops time, hides the interface and lets the camera fly. Enter saves a picture.");

/// Read once a second in the main menu (continue_button.rs, round 22). Not in the window.
pub static CONTINUE_BUTTON: Setting = ini(key!("Game", "ContinueButton"), Kind::Switch, "1", Game, Now,
    "", "Continue in the main menu", "The main menu gets \"Continue\" (key C): it loads your newest saved game, also a quicksave or autosave.");
/// Read once a second (history.rs, round 22). Not in the window.
pub static HISTORY_KEY: Setting = ini(key!("Game", "HistoryKey"), Kind::KeyName, "", Controls, Now,
    "", "Conversation history key", "Shows what was said since you started or loaded the game. Set a key first: earlier lines are not kept.");

/// The encyclopedia (encyclopedia/page.rs, round 23): the three are read once a second or when it opens. Not in the window.
pub static ENCYCLOPEDIA: Setting = ini(key!("Game", "Encyclopedia"), Kind::Switch, "0", Game, Now,
    "", "Encyclopedia", "A book that fills with what you hear, do and see. Open it from the journal, or with its key (see Controls).");
pub static QUEST_HINTS: Setting = ini(key!("Game", "QuestHints"), Kind::Switch, "1", Game, Now,
    "", "Quest hints in the encyclopedia", "Quests in the encyclopedia have hints. You see one only when you ask for it. Off: none at all.");
pub static ENCYCLOPEDIA_KEY: Setting = ini(key!("Game", "EncyclopediaKey"), Kind::KeyName, "", Controls, Now,
    "", "Encyclopedia key", "Opens the encyclopedia while you play or talk. It must be turned on under Game.");

// ---- [Sound] -------------------------------------------------------------------------------------------------------------------------------

/// Not in the window.
pub static SOUND_CARD: Setting = ini(key!("Sound", "Soundcard"), Kind::Words(&[("DirectSound", "On"), ("No Sound", "Off")]), "DirectSound", Sound, Restart, "", "Sound", "All sound on or off.");
pub static LEVEL_REVERB: Setting = ini(key!("Experimental", "LevelReverb"), Kind::Switch, "0", Sound, Restart,
    "Each level's own reverb (heard only with EAX sound)", "Each level's own reverb", "Heard only with EAX sound.");

// ---- [Fixes]: the ones that are off until ticked --------------------------------------------------------------------------------------------

/// An old switch for all fixes. Not shown: ticking a fix that needs it turns it on.
pub static FIXES_ENABLED: Setting = ini(key!("Fixes", "Enabled"), Kind::Switch, "1", Extras, Restart, "", "", "");
pub static BOSS_HEIGHT: Setting = ini(key!("Fixes", "BossHeight"), Kind::Switch, "0", Extras, Restart,
    "Tall bosses: bar and clicks at full height", "Tall bosses at full height", "The bar, the numbers and clicks on tall bosses at their real height.");
pub static CLICK_RADIUS: Setting = ini(key!("Fixes", "ClickRadius"), Kind::Switch, "0", Extras, Restart,
    "Click radius not squared (closer clicks)", "Closer clicks", "A click picks a character only within its own radius.");
pub static DAMAGE_DICE: Setting = ini(key!("Fixes", "DamageDice"), Kind::Switch, "0", Extras, Restart,
    "Damage dice 1 to die (off: as shipped)", "Damage dice from 1", "A six-sided damage die rolls 1 to 6, not 0 to 5.");
pub static SHADOW_SIZES: Setting = ini(key!("Fixes", "ShadowSizes"), Kind::Switch, "0", Extras, Restart,
    "Shadow sizes from shadows.tbl (trial)", "Own shadow sizes", "Each character's round shadow gets its own size.");

// ---- [Experimental] ------------------------------------------------------------------------------------------------------------------------

pub static AUTOSAVE: Setting = ini(key!("Experimental", "Autosave"), Kind::Switch, "0", Game, Restart,
    "Autosave (autosave1.sav ..., never your own saves)", "Autosave", "Saves into files of its own, never into your saves.");
pub static AUTOSAVE_LEVEL: Setting = ini(key!("Experimental", "AutosaveOnLevelChange"), Kind::Switch, "1", Game, Restart,
    "Also autosave after entering a new level", "Autosave on a new level", "Also saves after you enter a new level.");
pub static AUTOSAVE_MINUTES: Setting = ini(key!("Experimental", "AutosaveMinutes"), Kind::Int { lo: 0, hi: 600, step: 1, zero: true }, "5", Game, Restart,
    "Minutes of play between autosaves (0 = level changes only):", "Minutes between autosaves", "Minutes of play. 0 is only when you enter a level.");
pub static AUTOSAVE_SLOTS: Setting = ini(key!("Experimental", "AutosaveSlots"), Kind::Int { lo: 1, hi: 10, step: 1, zero: false }, "3", Game, Restart,
    "Rotating autosave files (1-10):", "Autosave files", "How many are kept. The oldest is replaced.");
pub static VSYNC: Setting = ini(key!("Experimental", "VSync"), Kind::Switch, "0", Display, Now, "VSync", "VSync", "No tearing; the frame rate follows the monitor.");
pub static FRAME_CAP: Setting = ini(key!("Experimental", "FrameRateCap"), Kind::Int { lo: 30, hi: 240, step: 10, zero: true }, "0", Display, Now,
    "Frame-rate cap (30-240; 0 = the game's 120):", "Frame-rate cap", "0 is the game's own, 120.");
pub static HIRES_INTERFACE: Setting = ini(key!("Experimental", "HiResInterface"), Kind::Switch, "0", Display, Restart,
    "Upscaled interface images at their original size (OpenGL)", "Upscaled interface images", "For a texture pack, OpenGL only.");
pub static TENTACLE_GRAB: Setting = ini(key!("Experimental", "TentacleGrab"), Kind::Switch, "0", Extras, Restart,
    "Tentacle Beast grabs and throws", "Tentacle Beast grabs", "The Tentacle Beast can pick up and throw a hero. The developers switched it off.");
pub static TENTACLE_CHANCE: Setting = ini(key!("Experimental", "TentacleGrabChance"), Kind::Int { lo: 0, hi: 100, step: 5, zero: true }, "10", Extras, Restart,
    "Grab chance (%):", "Grab chance", "In percent, each time it decides.");

// ---- [Editor] ------------------------------------------------------------------------------------------------------------------------------

pub static EDITOR_ENABLED: Setting = ini(key!("Editor", "Enabled"), Kind::Switch, "0", Extras, Now,
    "Script editor (Volition's level editor, opened with a key in play)", "Script editor", "Volition's level editor. Its Save changes the game's level files.");
/// The window asks for a key while the editor is on.
pub static EDITOR_KEY: Setting = ini(key!("Editor", "Key"), Kind::KeyName, "ScrollLock", Extras, Now,
    "Key that opens and closes it (key name; applies at once):", "Script editor key", "Opens and closes the script editor in play.");
pub static EDITOR_EXTRAS: Setting = ini(key!("Editor", "Extras"), Kind::Switch, "1", Extras, Restart,
    "Undo, redo, the list of levels and saving into a mod in the script editor", "Editor's undo, levels, mods", "Off: the editor as it was. It also asks before unsaved changes go.");

/// Read when the Load screen reads its list. Not in the window.
pub static SAVE_EDITOR: Setting = ini(key!("Game", "SaveEditor"), Kind::Switch, "0", Extras, Now,
    "", "Save editor", "The Load screen gets \"Edit a copy\". It writes a new save and never changes the old one.");

// ---- [Mods] --------------------------------------------------------------------------------------------------------------------------------

/// Not in the window: which mods, and their order, is [Mods] Active (mods/disk.rs).
pub static MODS_ENABLED: Setting = ini(key!("Mods", "Enabled"), Kind::Switch, "0", Extras, Restart,
    "", "Use mods", "Turns all mods on or off. A mod is a folder in the game's mods folder.");

// ---- [Cheats] ------------------------------------------------------------------------------------------------------------------------------

pub static XP_MULTIPLIER: Setting = ini(key!("Cheats", "XpMultiplier"), Kind::Real { lo: 0.1, hi: 100.0, step: 0.5, empty: false }, "1", Extras, Restart,
    "Experience multiplier (0.1-100; 1 = off; at game start):", "Experience multiplier", "1 is off.");
pub static GOLD_KEY: Setting = ini(key!("Cheats", "GoldKey"), Kind::KeyName, "", Extras, Now,
    "Key that adds gold in play (key name, e.g. F7; empty = none):", "Gold key", "Adds gold in play.");
pub static GOLD_AMOUNT: Setting = ini(key!("Cheats", "GoldAmount"), Kind::Int { lo: 1, hi: 1000000, step: 100, zero: false }, "1000", Extras, Now, "Gold per press (1-1000000):", "Gold per press", "");
pub static SKILL_KEY: Setting = ini(key!("Cheats", "SkillPointKey"), Kind::KeyName, "", Extras, Now,
    "Key that adds skill points to the selected hero (e.g. F8):", "Skill point key", "Adds skill points to the selected hero in play.");
pub static SKILL_AMOUNT: Setting = ini(key!("Cheats", "SkillPointAmount"), Kind::Int { lo: 1, hi: 100, step: 1, zero: false }, "1", Extras, Now, "Skill points per press (1-100):", "Skill points per press", "");

// ---- [Controller] --------------------------------------------------------------------------------------------------------------------------

pub static PAD_ENABLED: Setting = ini(key!("Controller", "Enabled"), Kind::Switch, "0", Controller, Restart, "Use a controller", "Use a controller", "An XInput (Xbox-style) controller drives the mouse and keys.");
pub static PAD_NUMBERS: [Setting; 4] = [
    pad_number(key!("Controller", "DeadZone"), 0, 30000, 500, "7849", "Left stick dead zone (of 32767):", "Left stick dead zone"),
    pad_number(key!("Controller", "CursorSpeed"), 50, 5000, 50, "800", "Cursor speed (game px/s):", "Cursor speed"),
    pad_number(key!("Controller", "CameraThreshold"), 1000, 32000, 500, "16000", "Right stick camera push (of 32767):", "Right stick camera push"),
    pad_number(key!("Controller", "TriggerThreshold"), 1, 254, 5, "30", "Trigger press (of 255):", "Trigger press"),
];
/// The inputs, the default key of each (host_keys/controller.rs) and what it does.
pub static PAD_INPUTS: [Setting; 20] = [
    pad(key!("Controller", "A"), "MouseLeft", "move / attack / talk", "A"),
    pad(key!("Controller", "B"), "MouseRight", "chain attack", "B"),
    pad(key!("Controller", "X"), "X", "interact with the nearest object", "X"),
    pad(key!("Controller", "Y"), "I", "inventory", "Y"),
    pad(key!("Controller", "LB"), "Tab", "next party member (with LT: previous)", "LB"),
    pad(key!("Controller", "RB"), "H", "solo mode on/off", "RB"),
    pad(key!("Controller", "LT"), "LShift", "Shift (with B: chain slot 1)", "LT"),
    pad(key!("Controller", "RT"), "Space", "pause", "RT"),
    pad(key!("Controller", "Start"), "Esc", "play menu", "Start"),
    pad(key!("Controller", "Back"), "M", "automap", "Back"),
    pad(key!("Controller", "DPadUp"), "1", "quick slot 1", "D-pad up"),
    pad(key!("Controller", "DPadRight"), "2", "quick slot 2", "D-pad right"),
    pad(key!("Controller", "DPadDown"), "3", "quick slot 3", "D-pad down"),
    pad(key!("Controller", "DPadLeft"), "4", "quick slot 4", "D-pad left"),
    pad(key!("Controller", "LS"), "C", "spells panel", "Left stick press"),
    pad(key!("Controller", "RS"), "F12", "camera mode", "Right stick press"),
    pad(key!("Controller", "CameraLeft"), "Left", "turn the camera (right stick)", "Right stick left"),
    pad(key!("Controller", "CameraRight"), "Right", "turn the camera (right stick)", "Right stick right"),
    pad(key!("Controller", "CameraUp"), "Up", "zoom in (right stick)", "Right stick up"),
    pad(key!("Controller", "CameraDown"), "Down", "zoom out (right stick)", "Right stick down"),
];
const fn pad_number(k: Key, lo: i32, hi: i32, step: i32, def: &'static str, label: &'static str, name: &'static str) -> Setting {
    ini(k, Kind::Int { lo, hi, step, zero: false }, def, Controller, Restart, label, name, "")
}
const fn pad(k: Key, def: &'static str, label: &'static str, name: &'static str) -> Setting {
    ini(k, Kind::Input, def, Controller, Restart, label, name, "")
}

// ---- summoner.cfg: the options of the game's Options screen (options.rs, startup/summoner.rs set_defaults) ------------------------------------

const LOW_HIGH_AUTO: Kind = Kind::Numbers(&[("0", "Low"), ("1", "High"), ("2", "Auto")]);
const LOW_MED_HIGH: Kind = Kind::Numbers(&[("0", "Low"), ("1", "Medium"), ("2", "High")]);
const VOLUME: Kind = Kind::Real { lo: 0.0, hi: 1.0, step: 0.1, empty: false };

pub static SFX_VOLUME: Setting = cfg(0x00, Raw::Float, VOLUME, "1", Sound, Now, "Sound volume", "");
pub static MUSIC_VOLUME: Setting = cfg(0x04, Raw::Float, VOLUME, "1", Sound, Now, "Music volume", "");
pub static EAX: Setting = cfg(0x08, Raw::Byte, Kind::Switch, "1", Sound, Now, "EAX reverb", "Needs EAX sound.");
pub static INVERT_CAMERA: Setting = cfg(0x09, Raw::Byte, Kind::Switch, "0", Controls, Now, "Invert the camera", "");
pub static COMBAT_CHAINING: Setting = cfg(0x0c, Raw::Byte, Kind::Numbers(&[("0", "Manual"), ("1", "Auto")]), "0", Game, Now, "Combat chaining", "");
pub static SOLO_CONFIRM: Setting = cfg(0x0d, Raw::Byte, Kind::Switch, "0", Game, Now, "Solo mode confirm", "Asks before solo mode.");
pub static DIALOGUE_CAMERA: Setting = cfg(0x10, Raw::Int, Kind::Numbers(&[("0", "Always"), ("1", "Never"), ("2", "Main characters")]), "0", Game, Now, "Conversation camera", "When the camera moves to the speaker.");
pub static HERO_DETAIL: Setting = cfg(0x14, Raw::Int, LOW_HIGH_AUTO, "2", Display, Now, "Main characters", "The models' detail.");
pub static MODEL_DETAIL: Setting = cfg(0x18, Raw::Int, LOW_HIGH_AUTO, "2", Display, Now, "Minor characters", "The models' detail.");
/// The game treats every value but 0 as high; its screen writes 0 or 2.
pub static TEXTURE_DETAIL: Setting = cfg(0x1c, Raw::Int, Kind::Numbers(&[("0", "Low"), ("2", "High")]), "2", Display, Now, "Texture detail", "");
pub static VERTEX_LIGHTING: Setting = cfg(0x20, Raw::Byte, Kind::Switch, "0", Display, Now, "Vertex lighting", "Without the levels' light maps.");
pub static DYNAMIC_LIGHTING: Setting = cfg(0x21, Raw::Byte, Kind::Switch, "1", Display, Now, "Dynamic lighting", "");
pub static CHARACTER_LIGHTING: Setting = cfg(0x24, Raw::Int, LOW_MED_HIGH, "2", Display, Now, "Character lighting", "");
pub static FOG_DISTANCE: Setting = cfg(0x28, Raw::Int, LOW_MED_HIGH, "0", Display, Now, "Fog distance", "How far you see.");
/// The game's old switch; [Display] Antialiasing does the work in this game.
pub static OLD_ANTIALIAS: Setting = cfg(0x2c, Raw::Byte, Kind::Switch, "0", Display, Now, "Anti-aliasing (old)", "");
pub static GAMMA: Setting = cfg(0x30, Raw::Float, Kind::Real { lo: 0.7, hi: 2.2, step: 0.1, empty: false }, "1", Display, Now, "Brightness", "");
/// The Options screen's VSync boxes; [Experimental] VSync does the work in this game.
pub static OLD_VSYNC: Setting = cfg(0x34, Raw::Byte, Kind::Switch, "1", Display, Now, "VSync (old)", "");
pub static CAMERA_SPEED: Setting = cfg(0x38, Raw::Float, Kind::Real { lo: 1.0, hi: 2.0, step: 0.1, empty: false }, "1", Controls, Now, "Camera speed", "");
/// LAN (0) or Internet (1): multiplayer only, which this game does not have.
pub static MULTIPLAYER: Setting = cfg(0x3c, Raw::Byte, Kind::Numbers(&[("0", "LAN"), ("1", "Internet")]), "1", Game, Now, "Multiplayer", "");

/// Every setting that stands alone; `all` adds the two controller lists.
static SINGLES: [&Setting; 91] = [
    // Game
    &QUICKSAVE_SLOTS, &AUTOSAVE, &AUTOSAVE_LEVEL, &AUTOSAVE_MINUTES, &AUTOSAVE_SLOTS, &COMBAT_CHAINING, &SOLO_CONFIRM, &FRIENDLY_FIRE, &DIALOGUE_CAMERA, &SKIP_MOVIES, &CAMERA_ZOOM, &INTERACT_RANGE,
    &CONTAINER_RANGE, &ITEM_COMPARISON, &HEALTH_BARS, &ENEMY_INFO, &CONTINUE_BUTTON, &MULTIPLAYER, &MAP_NOTES, &ENCYCLOPEDIA, &QUEST_HINTS,
    // Display and graphics
    &RENDERER, &MODE, &WINDOW_WIDTH, &WINDOW_HEIGHT, &EXCLUSIVE_WIDTH, &EXCLUSIVE_HEIGHT, &EXCLUSIVE_REFRESH, &GAME_WIDTH, &GAME_HEIGHT, &INTERFACE_SCALE, &TEXT_SIZE, &CENTER_MENUS,
    &CENTER_HUD, &SIDE_PANELS, &FIELD_OF_VIEW, &GAMMA, &BRIGHTNESS_METHOD, &VSYNC, &FRAME_CAP, &ANTIALIASING, &ANISOTROPIC_FILTER, &MIPMAPS, &RENDER_SCALE, &FSR_SHARPNESS, &SHADOWS, &VULKAN_PRESENT,
    &GRAPHICS_CARD,
    &TEXTURE_DETAIL, &HERO_DETAIL, &MODEL_DETAIL, &VERTEX_LIGHTING, &DYNAMIC_LIGHTING, &CHARACTER_LIGHTING, &FOG_DISTANCE, &HIRES_INTERFACE, &SPEED_BADGE, &OLD_ANTIALIAS,
    &OLD_VSYNC, &PIXEL_LIGHT, &AMBIENT_SHADE, &GLOW, &COMPARE_KEY,
    // Sound
    &SFX_VOLUME, &MUSIC_VOLUME, &EAX, &LEVEL_REVERB, &SOUND_CARD,
    // Controls
    &SPEED_KEY, &SPEED_MODE, &SPEED_FACTOR, &CONFIG_KEY, &LOOT_KEY, &PHOTO_KEY, &HISTORY_KEY, &ENCYCLOPEDIA_KEY, &CAMERA_SPEED, &INVERT_CAMERA,
    // Controller
    &PAD_ENABLED,
    // Extras
    &FIXES_ENABLED, &BOSS_HEIGHT, &CLICK_RADIUS, &DAMAGE_DICE, &SHADOW_SIZES, &TENTACLE_GRAB, &TENTACLE_CHANCE, &EDITOR_ENABLED, &EDITOR_KEY, &EDITOR_EXTRAS,
    &MODS_ENABLED,
    &SAVE_EDITOR,
];
static CHEATS: [&Setting; 5] = [&XP_MULTIPLIER, &GOLD_KEY, &GOLD_AMOUNT, &SKILL_KEY, &SKILL_AMOUNT];

/// Every setting, in the pages' order.
pub fn all() -> impl Iterator<Item = &'static Setting> {
    SINGLES.iter().chain(&CHEATS).copied().chain(&PAD_NUMBERS).chain(&PAD_INPUTS)
}

// ---- summoner.cfg's bytes ------------------------------------------------------------------------------------------------------------------

pub const CFG_SIZE: usize = 0x40;

/// A value of summoner.cfg as text (None for a setting of the ini).
pub fn cfg_text(s: &Setting, file: &[u8; CFG_SIZE]) -> Option<Vec<u8>> {
    let Store::Cfg(at, raw) = s.store else { return None };
    let four = [file[at], file[at | 1], file[at | 2], file[at | 3]];
    Some(match raw {
        Raw::Byte => format!("{}", file[at]),
        Raw::Int => format!("{}", i32::from_le_bytes(four)),
        Raw::Float => format!("{}", f32::from_le_bytes(four)),
    }.into_bytes())
}

/// Puts a text into summoner.cfg's bytes; false (nothing changed) for a value that is not allowed.
pub fn cfg_put(s: &Setting, file: &mut [u8; CFG_SIZE], v: &[u8]) -> bool {
    let Store::Cfg(at, raw) = s.store else { return false };
    if !s.valid(v) {
        return false;
    }
    match raw {
        Raw::Byte => file[at] = atoi(v) as u8,
        Raw::Int => file[at..at + 4].copy_from_slice(&atoi(v).to_le_bytes()),
        Raw::Float => file[at..at + 4].copy_from_slice(&(atof(v) as f32).to_le_bytes()),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &Setting) -> alloc::string::String {
        match &s.store {
            Store::Ini(k) => format!("[{}] {}", k.section.to_str().unwrap(), k.name.to_str().unwrap()),
            Store::Cfg(at, _) => format!("summoner.cfg {at:#x}"),
        }
    }

    #[test]
    fn every_setting_once_and_its_default_allowed() {
        let mut seen = alloc::collections::BTreeSet::new();
        for s in all() {
            assert!(seen.insert(id(s).to_ascii_lowercase()), "{} twice", id(s));
            assert!(s.valid(s.def.as_bytes()), "{}: default {:?}", id(s), s.def);
            assert!(!id(s).contains("[Debug]"));
            for r in s.rows() {
                assert!(s.valid(r.0.as_bytes()), "{}: row {}", id(s), r.0);
            }
            if !s.rows().is_empty() {
                assert!(s.row_of(s.def.as_bytes()).is_some(), "{}: the default has no row", id(s));
            }
        }
        assert_eq!(seen.len(), 120);
    }

    #[test]
    fn limits() {
        let ok = |s: &Setting, v: &str| s.valid(v.as_bytes());
        assert_eq!(["", "0", "29", "30", "240", "241", "-1"].map(|v| ok(&FRAME_CAP, v)), [false, true, false, true, true, false, false]);
        assert_eq!(["", "39.9", "40", "110", "111", "x"].map(|v| ok(&FIELD_OF_VIEW, v)), [true, false, true, true, false, false]);
        assert_eq!(["", "0", "-1", "0.5", "9999"].map(|v| ok(&CAMERA_ZOOM, v)), [true, false, false, true, true]);
        assert_eq!(["", "0", "0.1", "100", "101"].map(|v| ok(&XP_MULTIPLIER, v)), [false, false, true, true, false]);
        assert_eq!(["", "none", "F7", "MouseLeft", "Nope"].map(|v| ok(&GOLD_KEY, v)), [true, true, true, false, false]);
        assert_eq!(["", "MouseMiddle", "Mouse4", "Nope"].map(|v| ok(&PAD_INPUTS[0], v)), [true, true, false, false]);
        assert_eq!(["", "0", "1", "10", "11"].map(|v| ok(&AUTOSAVE_SLOTS, v)), [false, false, true, true, false]);
        assert_eq!(["", "0", "1", "10", "11"].map(|v| ok(&QUICKSAVE_SLOTS, v)), [false, false, true, true, false]);
        assert_eq!(["opengl", "VULKAN", "Glide"].map(|v| RENDERER.row_of(v.as_bytes())), [Some(0), Some(1), None]);
        assert_eq!(["1.0", "0.770", "0.6"].map(|v| RENDER_SCALE.row_of(v.as_bytes())), [Some(0), Some(1), None]);
    }

    #[test]
    fn summoner_cfg_bytes() {
        let mut f = [0u8; CFG_SIZE];
        for s in all().filter(|s| !s.is_ini()) {
            assert!(cfg_put(s, &mut f, s.def.as_bytes()), "{}", id(s));
            assert_eq!(cfg_text(s, &f).unwrap(), s.def.as_bytes(), "{}", id(s));
        }
        // the 64 bytes of startup/summoner.rs set_defaults
        let mut d = [0u8; CFG_SIZE];
        for (at, v) in [(0usize, 1.0f32), (4, 1.0), (0x30, 1.0), (0x38, 1.0)] {
            d[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        for (at, v) in [(8usize, 1u8), (0x14, 2), (0x18, 2), (0x1c, 2), (0x21, 1), (0x24, 2), (0x34, 1), (0x3c, 1)] {
            d[at] = v;
        }
        assert_eq!(f, d);
        assert!(!cfg_put(&GAMMA, &mut f, b"9") && !cfg_put(&VSYNC, &mut f, b"1") && f == d);
        assert!(cfg_put(&GAMMA, &mut f, b"1.3"));
        assert_eq!(cfg_text(&GAMMA, &f).unwrap(), b"1.3");
    }
}
