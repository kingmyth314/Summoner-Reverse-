use super::*;
use alloc::vec;

fn cells(dx: f32, dz: f32) -> Vec<(i32, i32)> {
    cells_near(dx, dz).collect()
}

#[test]
fn the_cells_the_party_can_have_seen_it_from() {
    // the middle of a cell: that one alone; near an edge: the one beside it too; near a corner: four
    assert_eq!(cells(24.0, 40.0), [(1, 2)]);
    assert_eq!(cells(17.0, 40.0), [(0, 2), (1, 2)]);
    assert_eq!(cells(31.0, 31.0), [(1, 1), (1, 2), (2, 1), (2, 2)]);
    // REACH and no more
    assert_eq!(cells(25.9, 40.0), [(1, 2)]);
    assert_eq!(cells(26.1, 40.0), [(1, 2), (2, 2)]);
    // over the map's edge, by a little and by a lot, and nowhere
    assert_eq!(cells(-3.0, 8.0), [(0, 0)]);
    assert_eq!(cells(-7.0, 8.0), []);
    assert_eq!(cells(1023.0, 8.0), [(63, 0)]);
    assert_eq!(cells(1031.0, 8.0), []);
    assert_eq!(cells(1e12, 8.0), []);
    assert_eq!(cells(f32::NAN, 8.0), []);
}

#[test]
fn names_end_at_the_act() {
    assert_eq!(plain(b"Lenele Outskirts#Act2"), b"Lenele Outskirts");
    assert_eq!(plain(b"Masad Village "), b"Masad Village");
    assert_eq!(plain(b"#Act2"), b"");
}

#[test]
fn one_name_for_one_way_out() {
    let list = vec![([10.0, 10.0], b"Lenele Sewers".to_vec())];
    assert!(known_exit(&list, [20.0, 20.0], b"Lenele Sewers"));
    assert!(!known_exit(&list, [20.0, 20.0], b"Lenele Palace"));
    assert!(!known_exit(&list, [10.0, 27.0], b"Lenele Sewers"));
}

#[test]
fn the_size_of_the_names() {
    // the fonts of the three layouts are 15, 19 and 24 pixels high
    let px = |h: i32, t: f32| crate::text_size::scaled(h, scale(h, t));
    assert_eq!([px(15, 1.0), px(19, 1.0), px(24, 1.0)], [15, 15, 18]);
    assert_eq!([px(15, 1.5), px(24, 1.5)], [23, 27]);
}

const VIEWS: [Rect; 3] = [[0, 0, 291, 266], [0, 0, 364, 333], [0, 0, 466, 426]];

fn check(wants: &[Want], marks: &[Rect], view: Rect) -> usize {
    let p = place(wants, marks, view);
    assert_eq!(p.len(), wants.len());
    let b: Vec<Rect> = p.iter().flatten().copied().collect();
    for (i, r) in b.iter().enumerate() {
        assert!(r[0] >= view[0] && r[1] >= view[1] && r[0] + r[2] <= view[0] + view[2] && r[1] + r[3] <= view[1] + view[3], "{r:?} outside {view:?}");
        assert!(!b[..i].iter().chain(marks).any(|o| overlap(*r, *o)), "{r:?} on another");
    }
    b.len()
}

#[test]
fn texts_are_beside_their_markers_and_on_nothing_else() {
    let view = VIEWS[2];
    let t = Want { x: 200, y: 200, half: 5, w: 100, h: 20 };
    let m = [195, 195, 11, 11];
    // above, then below, right, left; then a line further off; then no room
    let low = Want { h: 12, ..t };
    assert_eq!(place(&[low; 7], &[m], view), [Some([150, 181, 100, 12]), Some([150, 207, 100, 12]), Some([207, 194, 100, 12]), Some([93, 194, 100, 12]), Some([150, 233, 100, 12]), Some([150, 155, 100, 12]), None]);
    // two at one place with one larger marker over both: a line below it and a line above it
    assert_eq!(place(&[t, Want { half: 3, ..t }], &[m, [187, 190, 27, 24]], view), [Some([150, 233, 100, 20]), Some([150, 149, 100, 20])]);
    assert_eq!(place(&[t], &[m], view), [Some([150, 173, 100, 20])]);
    assert_eq!(check(&[t], &[m], view), 1);
    // moved in at the edges, none for a marker that is scrolled away
    assert_eq!(place(&[Want { x: 3, y: 3, ..t }], &[], view), [Some([0, 10, 100, 20])]);
    assert_eq!(place(&[Want { x: -1, ..t }, Want { y: 426, ..t }], &[], view), [None, None]);
    // too wide for the view: none, and the mouse still shows it
    assert_eq!(place(&[Want { w: 500, ..t }], &[], view), [None]);
    // somebody else's marker is not covered
    assert_eq!(place(&[t], &[m, [160, 180, 11, 11]], view), [Some([150, 207, 100, 20])]);
}

#[test]
fn any_crowd_stays_readable() {
    let mut s = 7u32;
    let mut r = |n: i32| {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s >> 8) as i32 % n
    };
    for round in 0..900 {
        let view = VIEWS[round % 3];
        let w: Vec<Want> = (0..40).map(|_| Want { x: r(560) - 40, y: r(520) - 40, half: 4 + r(8), w: 10 + r(240), h: 15 + r(50) }).collect();
        let marks: Vec<Rect> = w.iter().map(|t| [t.x - t.half, t.y - t.half, 2 * t.half + 1, 2 * t.half + 1]).collect();
        check(&w, &marks, view);
        for t in w.iter().filter(|t| inside(view, t.x, t.y) && t.w <= view[2]) {
            let o = over(*t, view);
            assert!(o[0] >= 0 && o[1] >= 0 && o[0] + o[2] <= view[2] && o[1] + o[3] <= view[3], "{t:?} {o:?}");
        }
    }
}

#[test]
fn the_hint_says_what_a_click_would_do() {
    assert_ne!(hint(Now::Adding { room: true, uncovered: true }), hint(Now::Adding { room: true, uncovered: false }));
    assert_eq!(hint(Now::Adding { room: false, uncovered: false }), hint(Now::Adding { room: false, uncovered: true }));
    assert!(hint(Now::Looking).contains("Ctrl"));
}
