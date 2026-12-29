use super::*;
use alloc::vec;

fn t(s: &str) -> Text {
    s.as_bytes().to_vec()
}
fn labels() -> Labels {
    Labels { damage: t("Damage"), protection: t("Protection"), speed: t("Speed"), value: t("Value") }
}
fn sword(damage: i32, speed: f64) -> Gives {
    Gives { damage: Some(damage), speed: Some(speed), value: 100, ..Default::default() }
}
fn row<'a>(r: &'a [Row], name: &str) -> &'a Row {
    r.iter().find(|r| r.name == name.as_bytes()).unwrap_or_else(|| panic!("no row {name}"))
}
fn text(r: &Row) -> String {
    [&r.this[..], b" ", &r.worn, b" ", &r.change].concat().iter().map(|&c| c as char).collect()
}

#[test]
fn what_comes_off_is_what_the_game_takes_off() {
    let g = |slot, two, heavy| taken(slot, two, heavy);
    assert_eq!(g(0, false, false), Taken::Together(&[0]));
    assert_eq!(g(1, false, false), Taken::Either(1, 2));
    assert_eq!(g(2, false, false), Taken::Together(&[3]));
    assert_eq!(g(3, false, false), Taken::Together(&[4]));
    assert_eq!(g(4, true, true), Taken::Together(&[5]));
    assert_eq!(g(5, false, false), Taken::Together(&[6]));
    assert_eq!(g(5, true, false), Taken::Together(&[5, 6]));
    assert_eq!(g(6, false, true), Taken::Together(&[7]));
    assert_eq!(g(7, false, false), Taken::Together(&[8]));
    assert_eq!(g(7, false, true), Taken::Together(&[7, 8]));
    assert_eq!(g(8, false, false), Taken::Together(&[7, 8]));
    assert_eq!(g(9, false, false), Taken::Together(&[5, 6]));
    assert_eq!(g(-1, false, false), Taken::Nothing);
    assert_eq!(g(10, false, false), Taken::Nothing);
}

#[test]
fn numbers_have_a_sign_and_a_verdict() {
    let mut a = sword(50, 1.0 / 1.35);
    a.mods = vec![(t("Critical Hit"), 20), (t("Holy"), 10)];
    let mut b = sword(35, 1.0);
    b.mods = vec![(t("Resist Cold"), 30), (t("Holy"), 10)];
    b.value = 1200;
    let r = rows(&a, &b, &labels());
    assert_eq!(text(row(&r, "Damage")), "50 35 +15");
    assert_eq!(row(&r, "Damage").verdict, Verdict::Better);
    assert_eq!(text(row(&r, "Speed")), "0.74 1.00 -0.26");
    assert_eq!(row(&r, "Speed").verdict, Verdict::Worse);
    assert_eq!(text(row(&r, "Critical Hit")), "+20 0 +20");
    assert_eq!(text(row(&r, "Resist Cold")), "0 +30 -30");
    assert_eq!(row(&r, "Resist Cold").verdict, Verdict::Worse);
    assert_eq!(text(row(&r, "Holy")), "+10 +10 =");
    assert_eq!(row(&r, "Holy").verdict, Verdict::Neutral);
    // the price is neither good nor bad
    assert_eq!(text(row(&r, "Value")), "100 1200 -1100");
    assert_eq!(row(&r, "Value").verdict, Verdict::Neutral);
    assert_eq!(r.len(), 6);
}

#[test]
fn a_shield_for_a_two_handed_sword_loses_the_damage() {
    let shield = Gives { protection: Some(12), speed: Some(1.0), ..Default::default() };
    let great = |i: usize| (i == 5).then(|| Worn { name: t("Great Sword"), gives: sword(70, 0.8), same: false });
    let c = compare(b"Joseph", &shield, 5, true, false, &great, Text::new(), &labels()).unwrap();
    assert_eq!(c.blocks.len(), 1);
    assert_eq!(c.blocks[0].head, t("Joseph wears: Great Sword"));
    assert_eq!(text(row(&c.blocks[0].rows, "Damage")), "0 70 -70");
    assert_eq!(text(row(&c.blocks[0].rows, "Protection")), "12 0 +12");
    assert_eq!(text(row(&c.blocks[0].rows, "Speed")), "1.00 0.80 +0.20");
}

#[test]
fn several_items_add_up() {
    let mut a = Gives { protection: Some(10), speed: Some(0.5), value: 5, extras: vec![t("Light")], ..Default::default() };
    a.mods = vec![(t("MaxHP"), 10)];
    let mut b = sword(20, 0.5);
    b.mods = vec![(t("MaxHP"), -4)];
    b.extras = vec![t("Light"), t("Stealth")];
    let s = Gives::sum(&[a, b]);
    assert_eq!((s.damage, s.protection, s.speed, s.value), (Some(20), Some(10), Some(0.25), 105));
    assert_eq!(s.mods, [(t("MaxHP"), 6)]);
    assert_eq!(s.extras, [t("Light"), t("Stealth")]);
    assert_eq!(Gives::sum(&[]), Gives::default());
}

#[test]
fn empty_places_rings_and_the_worn_item_itself() {
    let ring = Gives { mods: vec![(t("Fire"), 20)], extras: vec![t("Light")], ..Default::default() };
    let one = |i: usize| (i == 1).then(|| Worn { name: t("Ring of Ice"), gives: Gives { extras: vec![t("Invisible")], ..Default::default() }, same: false });
    let c = compare(b"Flece", &ring, 1, false, false, &one, Text::new(), &labels()).unwrap();
    assert_eq!(c.blocks[0].head, t("Flece, ring 1: Ring of Ice"));
    assert_eq!(c.blocks[1].head, t("Ring 2: nothing"));
    assert_eq!(text(row(&c.blocks[0].rows, "Light")), "  + new");
    assert_eq!(text(row(&c.blocks[0].rows, "Invisible")), "  - lost");
    assert_eq!(row(&c.blocks[0].rows, "Invisible").verdict, Verdict::Worse);
    let itself = |_: usize| Some(Worn { name: t("x"), gives: ring.clone(), same: true });
    let c = compare(b"Flece", &ring, 0, false, false, &itself, Text::new(), &labels()).unwrap();
    assert_eq!(c.blocks, [Block { head: t("Flece wears: this item"), rows: vec![] }]);
    assert!(compare(b"Flece", &ring, -1, false, false, &one, Text::new(), &labels()).is_none());
}

#[test]
fn labels_come_out_of_the_games_formats() {
    assert_eq!(label(b"Damage: %d\n", b""), t("Damage"));
    assert_eq!(label(b"Resist %s: +%d\n", b"Cold"), t("Resist Cold"));
    assert_eq!(label(b"%s widerstehen: +%d\n", b"K\xe4lte"), b"K\xe4lte widerstehen");
    assert_eq!(label(b"Protection : %d\n", b""), t("Protection"));
    assert_eq!(label(b"Effect: %s\n", b"x"), t("Effect"));
    assert_eq!(label(b"", b""), t(""));
    assert_eq!(label(b"%", b""), t(""));
}

/// Everything stays in the panel, the panel in its area, and no two texts of a line touch.
fn check(p: &Picture, area: Rect, fh: i32) {
    let q = p.panel;
    assert!(q.x >= area.x && q.y >= area.y && q.x + q.w <= area.x + area.w && q.y + q.h <= area.y + area.h, "{q:?} in {area:?}");
    let line = (fh as f32 * p.scale + 0.5) as i32;
    for (i, a) in p.puts.iter().enumerate() {
        assert!(a.x >= q.x && a.x + a.w <= q.x + q.w && a.y >= q.y && a.y + line <= q.y + q.h, "{a:?} out of {q:?}");
        for b in &p.puts[..i] {
            if (a.y - b.y).abs() < line && !a.text.is_empty() && !b.text.is_empty() {
                assert!(a.x >= b.x + b.w || b.x >= a.x + a.w, "{a:?} over {b:?}");
            }
        }
    }
}

/// The three layouts of the game: the window's place and size there, and the height of a line.
fn screens() -> [(Rect, i32, i32, i32); 3] {
    [(Rect { x: 45, y: 75, w: 548, h: 349 }, 480, 15, 10), (Rect { x: 56, y: 94, w: 685, h: 436 }, 600, 19, 12), (Rect { x: 72, y: 120, w: 880, h: 560 }, 768, 24, 15)]
}

#[test]
fn the_window_and_the_panel_share_the_screen() {
    for (win, h, fh, _) in screens() {
        let (up, area) = make_room(win, h);
        assert!(up <= 0 && win.y + up >= 0);
        assert!(area.y >= win.y + up + win.h && area.y + area.h <= h);
        assert!(area.h >= 6 * fh, "{area:?}");
    }
    // a window that is already at the top does not move down
    assert_eq!(make_room(Rect { x: 0, y: 0, w: 10, h: 10 }, 768).0, 0);
}

#[test]
fn any_text_stays_inside() {
    let long = |n: usize| "Kritischer Treffer mit Wucht und Ausdauer ".repeat(4)[..n].as_bytes().to_vec();
    for (win, h, fh, cw) in screens() {
        let area = make_room(win, h).1;
        let measure = |s: &[u8]| s.len() as i32 * cw;
        for name in [0, 5, 20, 63, 160] {
            for n in 0..14usize {
                for blocks in 1..3 {
                    for note in [t(""), long(name)] {
                        let mut g = sword(65535, 1.35);
                        g.mods = (0..n).map(|i| ([&long(name)[..], format!("{i}").as_bytes()].concat(), i as i32 * 1000 - 5000)).collect();
                        g.value = i32::MIN;
                        let b = Block { head: long(name), rows: rows(&g, &Gives { value: i32::MAX, ..Default::default() }, &labels()) };
                        let p = picture(&Comparison { note, blocks: vec![b; blocks] }, area, fh, &measure, 1.0);
                        check(&p, area, fh);
                    }
                }
            }
        }
    }
}

#[test]
fn an_ordinary_comparison_is_whole() {
    let mut a = sword(120, 1.2);
    a.mods = vec![(t("Critical Hit"), 20), (t("Resist Lightning"), 15)];
    a.extras = vec![t("Effect Fire Arrow")];
    let c = Comparison { note: t("Rosalind cannot use this item."), blocks: vec![Block { head: t("Rosalind wears: Short Sword"), rows: rows(&a, &sword(35, 1.0), &labels()) }] };
    for (win, h, fh, cw) in screens() {
        let p = picture(&c, make_room(win, h).1, fh, &|s| s.len() as i32 * cw, 1.0);
        assert_eq!((p.cut, p.dropped), (0, 0), "{h}");
    }
}
