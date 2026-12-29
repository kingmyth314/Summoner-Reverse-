use super::*;

#[test]
fn sizes() {
    assert_eq!([percent(0), percent(99), percent(100), percent(125), percent(150), percent(400)], [100, 100, 100, 125, 150, 150]);
    assert_eq!([scaled(29, 1.0), scaled(24, 1.25), scaled(24, 1.5), scaled(-7, 1.5)], [29, 30, 36, -11]);
    // never narrower than the drawing, and exact where the product is whole
    assert_eq!([width(100, 1.25), width(101, 1.25), width(4, 1.5)], [125, 127, 6]);
}

#[test]
fn own_font() {
    let h = [15, 19, 24];
    assert_eq!(pick(15.0 * 1.25, &h), (1, 1.0)); // 18.75 of 19: pixel for pixel
    assert_eq!(pick(15.0 * 1.5, &h).0, 2);
    assert!((pick(15.0 * 1.5, &h).1 - 0.9375).abs() < 1e-6);
    assert_eq!(pick(19.0 * 1.25, &h), (2, 1.0));
    assert_eq!(pick(36.0, &h), (2, 1.5));
}

#[test]
fn a_cut_glyph_stays_inside() {
    assert_eq!(clip(10, 40, 12, 1.5, 0, 1023), Some((10, 18, 40, 12)));
    assert_eq!(clip(10, 40, 12, 1.5, 28, 1023), None);
    assert_eq!(clip(10, 40, 12, 1.5, 0, 9), None);
    for factor in [1.0f32, 1.15, 1.25, 1.5, 1.9] {
        for at in -40..60 {
            if let Some((d, dn, s, sn)) = clip(at, 100, 24, factor, 5, 37) {
                assert!(d >= 5 && d + dn <= 38 && dn > 0, "{at} {factor}: {d} {dn}");
                assert!(s >= 100 && s + sn <= 124 && sn > 0);
                // what it leaves out beside the clip is less than one source pixel
                assert!(s == 100 || d - 5 <= factor.ceil() as i32);
                assert!(s + sn == 124 || 38 - (d + dn) <= factor.ceil() as i32);
            }
        }
    }
}

#[test]
fn glyphs_apart() {
    let widths: Vec<i32> = (0..156).map(|i| 3 + i * 7 % 23).collect();
    let p = apart(&widths, 24, 256).unwrap();
    for i in 0..p.len() {
        let (a, w) = (p[i], widths[i]);
        assert!(a.0 >= 0 && a.0 + w < 256 && a.1 + 24 < 256);
        for j in 0..i {
            let (b, v) = (p[j], widths[j]);
            assert!(a.0 > b.0 + v || b.0 > a.0 + w || (a.1 - b.1).abs() > 24, "{i} {j}");
        }
    }
    assert!(apart(&widths, 24, 128).is_none());
}

#[test]
fn one_line_fits_its_room() {
    assert_eq!(fit(200, 406, 1.5), 1.5);
    assert_eq!(fit(0, 406, 1.5), 1.5);
    for w in 1..700 {
        let f = fit(w, 406, 1.5);
        assert!((1.0..=1.5).contains(&f), "{w}");
        assert!(w > 406 || w as f32 * f <= 406.01, "{w}: {f}"); // wider than the room at 100 %: as the original
    }
}

#[test]
fn speech_stays_low() {
    for (h, font) in [(480, 15), (600, 19), (768, 24), (1440, 24)] {
        for f in [1.0, 1.25, 1.5] {
            let s = speech_factor(h, font, f);
            assert!(s >= 1.0 && s <= f);
            assert!(s == 1.0 || 6.0 * font as f32 * s <= ((h - 120) / 3 - 30) as f32 + 0.01, "{h} {f}");
        }
    }
    assert_eq!(speech_factor(1440, 24, 1.5), 1.5);
}

#[test]
fn wraps_at_spaces() {
    let w = |s: &[u8]| s.len() as i32 * 10;
    let run = |t: &str, max| { let mut b = t.as_bytes().to_vec(); wrap(&mut b, max, w); String::from_utf8(b).unwrap() };
    assert_eq!(run("one two three", 1000), "one two three");
    assert_eq!(run("one two three", 80), "one two\nthree");
    assert_eq!(run("one two three", 30), "one\ntwo\nthree");
    assert_eq!(run("unbreakable word", 50), "unbreakable\nword");
    assert_eq!(run("a line\nand one more", 70), "a line\nand one\nmore");
    assert_eq!(run("", 70), "");
    let long = "a word and another one, longer than the others here: incomprehensibilities stand in no line with more";
    for max in (50..600).step_by(10) {
        let r = run(long, max);
        assert_eq!(r.replace('\n', " "), long);
        assert!(r.lines().all(|l| !l.contains(' ') || l.len() as i32 * 10 <= max), "{max}: {r}");
    }
}

#[test]
fn a_panel_at_the_right_stays_on_the_screen() {
    let [x, _, w, _] = panel([150, 6, 828, 332], 171, 1366, 1.5); // its middle is right of the screen's: the original's distance from both sides
    assert_eq!((x + 171, w), (150, 1066));
}

#[test]
fn the_panel_stays_on_the_screen() {
    let r = [18, 6, 828, 332];
    assert_eq!(panel(r, 0, 1024, 1.0), r);
    for (left, screen) in [(0, 1024), (171, 1366), (448, 1920), (0, 1100)] {
        for f in [1.25f32, 1.5] {
            let p = panel(r, left, screen, f);
            assert!(p[0] + left >= 18 && p[0] + left + p[2] <= screen - 18, "{p:?} {left} {screen}");
            assert!(p[2] >= 828 && p[2] <= scaled(828, f) && p[3] == scaled(332, f) && p[1] == 6);
        }
    }
    assert_eq!(panel(r, 171, 1366, 1.5)[2], 1242); // the whole width
}
