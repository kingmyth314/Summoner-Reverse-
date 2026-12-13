//! Hand-made cases for the Khosani laboratory module (cargo test, on the host). The comparison against the C++ itself
//! is tools/rust-khosani_lab-difftest.mjs and the check mode.

use super::*;
use std::sync::Mutex;
extern crate std;

// The functions write the C++-style globals: one test at a time.
static LOCK: Mutex<()> = Mutex::new(());

unsafe fn reset() {
    ls_khosanilab_puzzle_grid = [0; 40];
    ls_khosanilab_flippers = [0; 70];
    ls_khosanilab_path_len = 0;
    ls_khosanilab_path_spline_count = 0;
    ls_khosanilab_path_splines = [0; 10];
    SPLINES.with(|s| s.borrow_mut().clear());
    FREES.with(|f| f.borrow_mut().clear());
    DOORS.with(|d| d.borrow_mut().clear());
}

fn c2w(x: f32, y: f32) -> vector2 {
    vector2 { x: ((-136.284f32 as f64) - (x as f64) * (2.348f32 as f64)) as f32, y: ((-34.044f32 as f64) - (y as f64) * (2.151f32 as f64)) as f32 }
}

#[test]
fn formats_and_scans() {
    let mut b = [0u8; 24];
    format_02d(&mut b, b"lavaplatform", 0);
    assert_eq!(&b[..15], b"lavaplatform00\0");
    format_02d(&mut b, b"puzzle-flippers", 7);
    assert_eq!(&b[..18], b"puzzle-flippers07\0");
    format_02d(&mut b, b"x", 123);
    assert_eq!(&b[..5], b"x123\0");
    format_02d(&mut b, b"x", -5);
    assert_eq!(&b[..4], b"x-5\0");
    unsafe {
        assert_eq!(scan_flipper(b"puzzle-flippers07\0".as_ptr()), Some(7));
        assert_eq!(scan_flipper(b"puzzle-flippers123\0".as_ptr()), Some(12)); // width 2
        assert_eq!(scan_flipper(b"puzzle-flippers 9x\0".as_ptr()), Some(9)); // white space skipped
        assert_eq!(scan_flipper(b"puzzle-flippers-3\0".as_ptr()), Some(-3));
        assert_eq!(scan_flipper(b"puzzle-flippersXY\0".as_ptr()), None);
        assert_eq!(scan_flipper(b"Puzzle-flippers01\0".as_ptr()), None); // the literal is case-sensitive
        assert!(strnieq(b"PUZZLE-FLIPPERS01\0".as_ptr(), b"puzzle-flippers", 14));
        assert!(strieq(b"lab-rm7-runenumber06\0".as_ptr(), b"Lab-Rm7-Runenumber06\0"));
        assert!(!strieq(b"Lab-Rm7-Runenumber0\0".as_ptr(), b"Lab-Rm7-Runenumber06\0"));
    }
}

#[test]
fn idle_path_when_the_start_cell_is_closed() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        reset();
        rs_ls_khosanilab_puzzle_build_grid();
        let s = SPLINES.with(|s| s.borrow().clone());
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].len(), 1);
        assert_eq!(s[0][0].0, c2w(-0.1, 3.1));
        assert_eq!(s[0][0].1, c2w(-0.1, 1.9));
        assert_eq!(ls_khosanilab_path_spline_count, 1);
        // the next build frees it first
        rs_ls_khosanilab_puzzle_build_grid();
        assert_eq!(FREES.with(|f| f.borrow().clone()), std::vec![0]);
    }
}

#[test]
fn single_open_cell_beam_ends() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        reset();
        // flipper 28 is board (8, 3): grid[0][2], the start cell
        *board_cell(8, 3) = 1;
        rs_ls_khosanilab_puzzle_build_grid();
        assert_eq!(*grid_cell(0, 2) & KL_CELL_OPEN, 1);
        // a lone open cell: the beam turns round in it (dead end both ways) and comes back
        let s = SPLINES.with(|s| s.borrow().clone());
        assert!(!s.is_empty());
        let pairs: usize = s.iter().map(|v| v.len()).sum();
        assert!(pairs >= 2, "{pairs}");
        assert!(ls_khosanilab_path_spline_count as usize == s.len());
    }
}

#[test]
fn puzzle_use_toggles_neighbours() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        reset();
        puzzle_use(28);
        // (8, 3) toggled by puzzle_use itself (no door call), (7, 3) = flipper 27 by set_flippers
        assert_eq!(*board_cell(8, 3), 1);
        assert_eq!(*board_cell(7, 3), 1);
        let d = DOORS.with(|d| d.borrow().clone());
        assert_eq!(d, std::vec![(std::string::String::from("puzzle-flippers27"), true)]);
        // unknown flipper: nothing happens
        reset();
        puzzle_use(99);
        assert_eq!(ls_khosanilab_flippers, [0; 70]);
    }
}

#[test]
fn corners_and_world() {
    unsafe {
        let cell = kl_cell { x: 2, y: 3 };
        let d1 = vector2 { x: 1.0, y: 0.0 };
        let d2 = vector2 { x: 0.0, y: -1.0 };
        let p = corner_nn(&cell, &d1, &d2, true);
        assert_eq!(p, vector2 { x: 2.5 - 0.3, y: 3.5 + 0.3f32 });
        let q = corner_pp(&cell, &d1, &d2, false);
        assert_eq!(q, vector2 { x: 2.5 + 0.7, y: 3.5 - 0.7f32 });
        assert_eq!(cell_to_world(&vector2 { x: 1.0, y: 1.0 }), c2w(1.0, 1.0));
    }
}
