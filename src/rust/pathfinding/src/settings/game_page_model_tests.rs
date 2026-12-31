use super::*;

fn model(ini: &[(&'static Setting, &str)], keys: &[u8], console: &[u8]) -> Model {
    let read = |s: &'static Setting| ini.iter().find(|i| eq(i.0, s)).map_or(s.def, |i| i.1).as_bytes().to_vec();
    Model::new(&read, &[(1920, 1080, 60), (1280, 720, 60), (1920, 1080, 144)], (1920, 1080), keys, console)
}
fn plain() -> Model {
    model(&[], b"\0\0", b"\0\0")
}
fn pages() -> core::ops::Range<usize> {
    0..PAGES.len()
}
fn changes(m: &Model) -> Vec<(String, String)> {
    m.ini_changes().iter().map(|c| (dotted(c.set), lossy(&c.new))).collect()
}

#[test]
fn every_setting_has_a_row_except_the_dead_boxes() {
    let m = plain();
    let on_pages: Vec<&Setting> = pages().flat_map(|p| m.rows(p)).filter_map(|r| if let Row::Set(s) = r { Some(s) } else { None }).flat_map(members).collect();
    for s in t::all() {
        let n = on_pages.iter().filter(|o| eq(**o, s)).count();
        let expected = !(DEAD.iter().any(|d| eq(*d, s)) || eq(s, &t::FIXES_ENABLED));
        let twice = eq(s, &t::MODS_ENABLED); // Extras and Mods
        assert_eq!(n, expected as usize + twice as usize, "{}", s.name);
    }
    for h in &HEADS {
        assert!(pages().any(|p| m.rows(p).windows(2).any(|w| matches!(w, [Row::Head(t), Row::Set(s)] if *t == h.1 && eq(*s, h.0)))), "{}", h.1);
    }
}

/// One row sets several, shows what they make, and Save sees only the single settings.
#[test]
fn the_graphics_style() {
    let mut m = plain();
    let at = m.rows(1).iter().position(|r| matches!(r, Row::Style)).unwrap();
    for (p, r) in look::PARTS.iter().zip(&m.rows(1)[at + 1..]) {
        assert!(matches!(r, Row::Set(s) if eq(*s, p.set)));
    }
    assert_eq!((m.text(Row::Style), m.row_changed(Row::Style)), ("Recommended".into(), false));
    m.change(Row::Style, -1);
    assert_eq!((m.text(Row::Style), m.row_changed(Row::Style)), ("Original".into(), true));
    assert_eq!(changes(&m), [("Display.AnisotropicFilter", "0"), ("Display.Mipmaps", "0"), ("Display.Shadows", "Original")].map(|c| (c.0.into(), c.1.into())));
    m.change(Row::Style, -1);
    assert_eq!((m.text(Row::Style), m.text(Row::Set(&t::PIXEL_LIGHT))), ("Everything".into(), "On".into()));
    m.change(Row::Set(&t::SHADOWS), -1); // Off
    assert_eq!(m.text(Row::Style), "Own");
    let own = m.look();
    for expected in ["Original", "Recommended", "Everything", "Own"] {
        m.start(Row::Style);
        assert_eq!(m.text(Row::Style), expected);
    }
    assert_eq!(m.look(), own);
    m.clear(Row::Style);
    assert_eq!((m.text(Row::Style), m.changed()), ("Recommended".into(), false));
    // nothing of it needs a question or, where live.rs takes it, a restart
    m.change(Row::Style, 1);
    let p = plan(m.ini_changes(), &|_, _| true, &|_| false);
    assert_eq!((p.quiet.len(), p.live.len(), p.pending.len(), p.restart), (3, 0, 0, false));
}

/// With mods off the pages are the six they were.
#[test]
fn the_page_mods() {
    let mut m = plain();
    assert_eq!(m.pages(), 6);
    m.set(&t::MODS_ENABLED, b"1");
    assert_eq!(m.pages(), 7);
    m.set(&t::MODS_ENABLED, b"0");
    assert_eq!(m.pages(), 6);
    let mut m = model(&[(&t::MODS_ENABLED, "1")], b"\0\0", b"\0\0");
    m.set(&t::MODS_ENABLED, b"0"); // the way back stays open
    assert_eq!((m.pages(), m.changed()), (7, true));
    m.set(&t::MODS_ENABLED, b"1");
    m.mods = Some(ModList::new(Vec::new(), None));
    assert!(!m.changed() && matches!(m.rows(6)[..], [Row::Set(_), Row::Head(_), Row::NoMods]));
}

/// The interface sizes a player can step to are those the game's shape has room for.
#[test]
fn interface_sizes_follow_the_shape() {
    let sizes = |ini: &[(&'static Setting, &str)], by: i32| {
        let mut m = model(ini, b"\0\0", b"\0\0");
        let mut v = Vec::new();
        for _ in 0..20 {
            m.change(Row::Set(&t::INTERFACE_SCALE), by);
            let now = lossy(m.get(&t::INTERFACE_SCALE));
            if v.contains(&now) {
                break;
            }
            v.push(now);
        }
        v.sort_by_key(|x| -atoi(x.as_bytes()));
        v.join(" ")
    };
    let to_100 = "100 90 80 75 67 50";
    for by in [1, -1] {
        assert_eq!(sizes(&[], by), format!("133 125 120 110 {to_100}")); // Auto on 1920x1080
        assert_eq!(sizes(&[(&t::GAME_WIDTH, "1228")], by), format!("120 110 {to_100}"));
        assert_eq!(sizes(&[(&t::GAME_WIDTH, "1820")], by), format!("150 133 125 120 110 {to_100}"));
        for ini in [&[(&t::GAME_WIDTH, "1024")][..], &[(&t::GAME_WIDTH, "1600"), (&t::GAME_HEIGHT, "1200")], &[(&t::CENTER_HUD, "0")]] {
            assert_eq!(sizes(ini, by), to_100);
        }
    }
    // one set by hand is shown, and a step leaves it
    let mut m = model(&[(&t::INTERFACE_SCALE, "150")], b"\0\0", b"\0\0");
    assert_eq!(m.text(Row::Set(&t::INTERFACE_SCALE)), "150%");
    m.change(Row::Set(&t::INTERFACE_SCALE), 1);
    assert_eq!(lossy(m.get(&t::INTERFACE_SCALE)), "133");
}

#[test]
fn steps() {
    let go = |s: &Setting, v: &str, by| lossy(&step(s, v.as_bytes(), by));
    assert_eq!((go(&t::VSYNC, "0", 1), go(&t::VSYNC, "1", -1)), ("1".into(), "0".into()));
    assert_eq!((go(&t::SPEED_MODE, "toggle", 1), go(&t::SPEED_MODE, "Hold", 1), go(&t::ANTIALIASING, "0", -1)), ("Hold".into(), "Toggle".into(), "8".into()));
    assert_eq!((go(&t::RENDER_SCALE, "0.6", 1), go(&t::RENDER_SCALE, "0.6", -1), go(&t::RENDERER, "Glide", 1)), ("1".into(), "2".into(), "Vulkan".into()));
    assert_eq!((go(&t::SPEED_FACTOR, "3", 1), go(&t::SPEED_FACTOR, "8", 1), go(&t::SPEED_FACTOR, "1", -1)), ("3.5".into(), "8".into(), "1".into()));
    // 0 has a meaning of its own below the slider's lower end
    assert_eq!((go(&t::FRAME_CAP, "0", 1), go(&t::FRAME_CAP, "30", -1), go(&t::FRAME_CAP, "0", -1), go(&t::FRAME_CAP, "45", 1)), ("30".into(), "0".into(), "0".into(), "50".into()));
    // empty is the game's own number: a step goes on from there
    assert_eq!((go(&t::FIELD_OF_VIEW, "", 1), go(&t::FIELD_OF_VIEW, "", -1), go(&t::CAMERA_ZOOM, "", 1)), ("74".into(), "73".into(), "1.25".into()));
    // typed outside the slider: stays, or comes back to its end
    assert_eq!((go(&t::CAMERA_ZOOM, "9", 1), go(&t::CAMERA_ZOOM, "9", -1)), ("9".into(), "5".into()));
    assert_eq!((lossy(&at(&t::FRAME_CAP, 0.0)), lossy(&at(&t::FRAME_CAP, 0.5)), lossy(&at(&t::SFX_VOLUME, 0.0)), lossy(&at(&t::GAMMA, 1.0))), ("0".into(), "140".into(), "0".into(), "2.2".into()));
    for s in t::all().filter(|s| !matches!(s.kind, Kind::KeyName | Kind::Input)) {
        for by in [1, -1] {
            assert!(s.valid(&step(s, s.def.as_bytes(), by)), "{}", s.name);
        }
    }
}

#[test]
fn typing() {
    let mut m = plain();
    let mut ok = |s, v: &str| m.type_in(s, v.as_bytes()).is_ok();
    assert_eq!(["75", "", "39", "80.5", "1x", ".", "8.0.1"].map(|v| ok(&t::FIELD_OF_VIEW, v)), [true, true, false, true, false, false, false]);
    assert_eq!(["0", "29", "144", "60.5", ""].map(|v| ok(&t::FRAME_CAP, v)), [true, false, true, false, false]);
    assert_eq!((ok(&t::CAMERA_ZOOM, "9"), ok(&t::CAMERA_ZOOM, "0")), (true, false));
    assert_eq!(refusal(&t::FRAME_CAP), "A whole number from 30 to 240, or 0.");
}

#[test]
fn sizes_fill_their_keys() {
    let mut m = plain();
    let w = Row::Set(&t::WINDOW_WIDTH);
    assert_eq!(m.text(w), "1600 x 1200"); // the default, which the display's list does not have
    m.change(w, 1);
    assert_eq!((m.text(w), changes(&m)), ("1920 x 1080".into(), vec![("Display.WindowWidth".into(), "1920".into()), ("Display.WindowHeight".into(), "1080".into())]));
    m.change(w, -1);
    assert_eq!((m.text(w), m.changed()), ("1600 x 1200".into(), false));
    let g = Row::Set(&t::GAME_WIDTH);
    assert_eq!(m.text(g), "Match my screen (1366 x 768)");
    m.change(g, 1);
    assert_eq!((m.text(g), lossy(m.get(&t::GAME_HEIGHT))), ("1024 x 768".into(), "768".into()));
    let e = Row::Set(&t::EXCLUSIVE_WIDTH);
    m.change(e, 1);
    assert_eq!((m.text(e), lossy(m.get(&t::EXCLUSIVE_REFRESH))), ("1920 x 1080 at 144 Hz".into(), "144".into()));
    m.defaults(1);
    assert!(!m.changed());
    // a size of the file that no list has keeps its row
    let mut m = model(&[(&t::GAME_WIDTH, "1111"), (&t::GAME_HEIGHT, "777")], b"\0\0", b"\0\0");
    assert_eq!(m.text(g), "1111 x 777");
    m.change(g, 1);
    m.change(g, -1);
    assert_eq!((m.text(g), m.changed()), ("1111 x 777".into(), false));
}

#[test]
fn a_fix_turns_the_old_switch_on() {
    let mut m = model(&[(&t::FIXES_ENABLED, "0"), (&t::DAMAGE_DICE, "1")], b"\0\0", b"\0\0");
    assert_eq!((m.text(Row::Set(&t::DAMAGE_DICE)), m.changed()), ("Off".into(), false));
    m.set(&t::SHADOW_SIZES, b"1");
    let mut c = changes(&m);
    c.sort();
    assert_eq!(c, [("Fixes.DamageDice", "0"), ("Fixes.Enabled", "1"), ("Fixes.ShadowSizes", "1")].map(|c| (c.0.into(), c.1.into())));
    m.accept();
    assert!(!m.changed() && m.ini_changes().is_empty());
}

#[test]
fn keys_and_conflicts() {
    let mut m = model(&[(&t::GOLD_KEY, "F7")], b"E=I\0\0", b"F6=add_gold 5\0\0");
    let action = |n: &str| Row::Action(ACTIONS.iter().position(|a| a.1 == n).unwrap());
    let code = |n: &str| key_code(n.as_bytes());
    assert_eq!((m.text(action("Inventory")), m.conflict(action("Inventory"))), ("I, E".into(), None));
    // a second key; a key taken away from another action
    assert_eq!(m.assign(action("Map"), code("R")).unwrap(), "R now does \"Map\" and no longer \"Status\".");
    assert_eq!((m.text(action("Map")), m.text(action("Status"))), ("M, R".into(), "None".into()));
    assert_eq!(m.assign(action("Status"), code("R")).unwrap(), "R now does \"Status\" and no longer \"Map\".");
    assert_eq!((m.text(action("Map")), m.text(action("Status"))), ("M".into(), "R".into()));
    // hotkeys and console keys work beside the game's own
    assert_eq!(m.assign(Row::Set(&t::SPEED_KEY), code("I")).unwrap(), "I also does \"Inventory\".");
    assert_eq!(m.conflict(action("Inventory")).unwrap(), "I also does \"Fast mode key\".");
    assert_eq!(m.assign(Row::Set(&t::SPEED_KEY), code("F6")).unwrap(), "F6 also does \"Select party member 2\" and \"add_gold 5\".");
    assert_eq!(m.conflict(Row::Console(0)).unwrap(), "F6 also does \"Select party member 2\" and \"Fast mode key\".");
    assert!(m.assign(Row::Set(&t::SPEED_KEY), KEY_MOUSE_BASE).is_err());
    // the script editor's key counts only while the editor is on
    m.assign(Row::Set(&t::SPEED_KEY), code("ScrollLock")).unwrap();
    assert_eq!(m.conflict(Row::Set(&t::SPEED_KEY)), None);
    m.set(&t::EDITOR_ENABLED, b"1");
    assert_eq!(m.conflict(Row::Set(&t::SPEED_KEY)).unwrap(), "ScrollLock also does \"Script editor key\".");
    // mouse buttons: for actions and the controller
    assert_eq!(m.assign(action("Map"), KEY_MOUSE_BASE + 3).unwrap(), "Mouse4 now does \"Map\".");
    assert!(m.assign(Row::Set(&t::PAD_INPUTS[0]), KEY_MOUSE_BASE + 1).is_ok() && m.assign(Row::Set(&t::PAD_INPUTS[0]), KEY_MOUSE_BASE + 3).is_err());
    assert!(m.assign(Row::Console(0), KEY_MOUSE_BASE + 3).is_err());
    // console commands
    assert_eq!(m.add_console(b"slew", code("F6")).unwrap(), "F6 now runs this command, no longer \"add_gold 5\".");
    assert_eq!(m.add_console(b"x", code("F7")).unwrap(), "F7 also does \"Select party member 3\" and \"Gold key\".");
    assert_eq!(m.console.len(), 2);
    m.clear(Row::Console(0));
    assert_eq!(lossy(&m.console_changed().unwrap()).split('\0').nth(1).unwrap(), "F7=x");
    // away with them
    m.clear(Row::Set(&t::GOLD_KEY));
    m.clear(Row::Set(&t::CONFIG_KEY));
    assert_eq!((m.get(&t::GOLD_KEY), m.get(&t::CONFIG_KEY)), (&b""[..], &b"none"[..]));
    m.clear(action("Inventory"));
    assert_eq!(m.text(action("Inventory")), "I");
    m.reset_keys();
    assert_eq!((m.get(&t::CONFIG_KEY), m.text(action("Map"))), (&b"F10"[..], "M".into()));
}

#[test]
fn what_save_does() {
    // renderer: restart; mode and window size: live unless exclusive; frame cap: live and harmless; autosave: next start, harmless
    let live = |s: &Setting, v: &[u8]| [&t::MODE, &t::WINDOW_WIDTH, &t::WINDOW_HEIGHT, &t::FRAME_CAP, &t::VSYNC].iter().any(|l| eq(*l, s)) && v != b"Exclusive";
    let names = |c: &[Change]| c.iter().map(|c| c.set.key().name.to_str().unwrap()).collect::<Vec<_>>().join(" ");
    let mut m = plain();
    m.set(&t::FRAME_CAP, b"60");
    m.set(&t::SPEED_BADGE, b"0");
    let p = plan(m.ini_changes(), &live, &|_| false);
    assert_eq!((p.quiet.iter().map(|q| q.1).collect::<Vec<_>>(), p.live.len(), p.pending.len(), p.restart), (vec![true, false], 0, 0, false));
    m.set(&t::AUTOSAVE, b"1");
    m.set(&t::RENDERER, b"Vulkan");
    m.set(&t::VSYNC, b"1");
    m.set(&t::WINDOW_WIDTH, b"1280");
    let p = plan(m.ini_changes(), &live, &|_| false);
    assert_eq!((names(&p.live), names(&p.pending), p.restart, p.quiet.len()), ("WindowWidth WindowHeight VSync".into(), "Renderer".into(), true, 3));
    assert!(!plan(m.ini_changes(), &live, &|_| true).restart); // back at what the game started with
    m.set(&t::MODE, b"Exclusive");
    let p = plan(m.ini_changes(), &live, &|_| false);
    assert_eq!((names(&p.live), names(&p.pending)), ("VSync".into(), "Renderer Mode WindowWidth WindowHeight".into()));
    // exclusive waits for the restart already; now a window again, which the game still has: nothing to ask, apply or restart for the mode
    let p = plan(m.ini_changes(), &live, &|c| c.set.key().name == t::MODE.key().name);
    assert_eq!((names(&p.live), names(&p.pending)), ("WindowWidth WindowHeight VSync".into(), "Renderer".into()));
    // no: back to what it was, and nothing is left to save
    let c = m.ini_changes();
    m.put_back(&c);
    assert!(!m.changed());
}

#[test]
fn scrolling() {
    // 30 rows, 10 fit: the selected row always shows, with its neighbours
    let mut first = 0;
    for sel in (0..30).chain((0..30).rev()) {
        first = scrolled(first, sel, 30, 10);
        assert!(first <= sel && sel < first + 10 && first <= 20);
        assert!((sel == 0 || first < sel) && (sel == 29 || sel + 1 < first + 10), "{sel} {first}");
    }
    assert_eq!((scrolled(5, 2, 4, 10), scrolled(0, 29, 30, 10), scrolled(20, 0, 30, 10), scrolled(3, 1, 2, 1)), (0, 20, 0, 1));
}

#[test]
fn wrapping() {
    let w = |s: &str| s.len() as i32;
    assert_eq!(wrap("one two  three four", 9, &w), ["one two", "three", "four"]);
    assert_eq!(wrap("averylongword a", 5, &w), ["avery", "longw", "ord a"]);
    assert!(wrap("", 5, &w).is_empty());
}
