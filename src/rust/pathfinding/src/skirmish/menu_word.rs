//! "Battle" on the main menu's Multiplayer button. The menu's words are painted into the game's pictures, so there is no text to change. The word is put together
//! while the game runs from the letters of the player's own pictures: A, T, L and E of MULTIPLAYER and, as there is no B, the D of LOAD SAVED
//! GAME twice at half its height, one on the other. Before that a clean strip of the button covers the old word. Only the places of the letters are
//! written down here; no picture is made, saved or part of the repository.

/// A part of a picture and where it goes on the button. `load`: from the Load button instead of the Multiplayer button.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Piece {
    pub load: bool,
    /// x, y, width, height
    pub from: [i32; 4],
    pub to: [i32; 4],
}
const fn piece(load: bool, from: [i32; 4], to: [i32; 4]) -> Piece {
    Piece { load, from, to }
}

/// The game has the menu in two sizes: with a background 640 (for 640 x 480 and 800 x 600) and 1024 wide.
pub struct Pictures {
    pub width: i32,
    /// The places of the two buttons on the background.
    pub button: [i32; 2],
    pub load: [i32; 2],
    pub pieces: [Piece; 8],
}
pub static PICTURES: [Pictures; 2] = [
    Pictures {
        width: 640,
        button: [391, 276],
        load: [347, 228],
        pieces: [
            piece(false, [29, 27, 161, 1], [29, 5, 161, 23]),
            piece(true, [146, 6, 16, 18], [70, 9, 14, 9]),
            piece(true, [146, 13, 16, 14], [70, 18, 14, 7]),
            piece(false, [127, 5, 14, 21], [85, 5, 14, 21]),
            piece(false, [81, 5, 13, 21], [98, 5, 13, 21]),
            piece(false, [81, 5, 13, 21], [111, 5, 13, 21]),
            piece(false, [68, 5, 13, 21], [124, 5, 13, 21]),
            piece(false, [156, 5, 12, 21], [136, 5, 12, 21]),
        ],
    },
    Pictures {
        width: 1024,
        button: [645, 444],
        load: [573, 367],
        pieces: [
            piece(false, [5, 42, 263, 3], [5, 5, 263, 38]),
            piece(true, [197, 9, 26, 28], [66, 13, 22, 14]),
            piece(true, [197, 18, 26, 24], [66, 27, 22, 12]),
            piece(false, [162, 6, 26, 36], [90, 6, 26, 36]),
            piece(false, [85, 6, 22, 36], [115, 6, 22, 36]),
            piece(false, [85, 6, 22, 36], [138, 6, 22, 36]),
            piece(false, [63, 6, 23, 36], [161, 6, 23, 36]),
            piece(false, [210, 6, 22, 36], [184, 6, 22, 36]),
        ],
    },
];

#[cfg(not(test))]
pub use drawn::draw;
#[cfg(not(test))]
mod drawn {
    use super::*;
    extern "C" {
        static ui_scale: f32;
        #[link_name = "_Z22ui_gr_bitmap_stretchediiiiiiiiiN2gr4ModeE"]
        fn bitmap_stretched(bm: i32, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, mode: u32);
        #[link_name = "rs_bitmaps_get_dimensions"]
        fn dimensions(bm: i32, w: *mut i32, h: *mut i32);
    }

    /// Over a button of the menu at (`x`, `y`) on the screen. `lit`: the pictures of the Multiplayer and the Load button in the state shown; None:
    /// both as they are on the background `back`.
    pub unsafe fn draw(back: i32, x: i32, y: i32, lit: Option<(i32, i32)>, mode: u32) {
        let (mut w, mut h) = (0, 0);
        dimensions(back, &mut w, &mut h);
        let Some(p) = PICTURES.iter().find(|p| p.width == w) else { return };
        let at = |v: i32| (v as f32 * ui_scale + 0.5) as i32;
        for q in &p.pieces {
            let ([sx, sy, sw, sh], [dx, dy, dw, dh]) = (q.from, q.to);
            let (bm, [ox, oy]) = match lit {
                Some((multi, load)) => (if q.load { load } else { multi }, [0, 0]),
                None => (back, if q.load { p.load } else { p.button }),
            };
            if bm >= 0 {
                bitmap_stretched(bm, x + at(dx), y + at(dy), at(dx + dw) - at(dx), at(dy + dh) - at(dy), ox + sx, oy + sy, sw, sh, mode);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_are_inside_the_buttons_and_side_by_side() {
        for (p, (multi, load)) in PICTURES.iter().zip([((216, 34), (260, 34)), ((275, 52), (347, 52))]) {
            let inside = |[x, y, w, h]: [i32; 4], (bw, bh): (i32, i32)| x >= 0 && y >= 0 && w > 0 && h > 0 && x + w <= bw && y + h <= bh;
            assert!(p.pieces.iter().all(|q| inside(q.to, multi) && inside(q.from, if q.load { load } else { multi })));
            // B, A, T, T, L, E from left to right on the strip; neighbours share a column at most
            let [strip, low, letters @ ..] = &p.pieces;
            assert!(strip.to[2] > 100 && low.to[1] + low.to[3] == letters[0].to[1]);
            assert!(letters.windows(2).all(|w| (0..=2).contains(&(w[1].to[0] - w[0].to[0] - w[0].to[2]).abs()) && w[1].to[0] > w[0].to[0]));
            let middle = (low.to[0] + letters[5].to[0] + letters[5].to[2]) / 2 - (strip.to[0] + strip.to[2] / 2);
            assert!(middle.abs() <= 3, "{middle}");
        }
    }
}
