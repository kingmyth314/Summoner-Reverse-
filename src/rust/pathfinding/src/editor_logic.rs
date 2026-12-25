//! Round 17 (2026-12-25): the script editor's repairs that need no game data, apart from the editor's modules so that `cargo test` runs them
//! (those modules call the game). Used by editor_world.rs, editor_windows.rs, editor_files.rs at the `EDITOR_FIX` marks; notes/r17-edbug2.md.

/// An index into a table after its record `removed` was taken out and the later ones moved down (-1: it named the removed one, or none).
#[inline]
pub fn index_after_removal(index: i32, removed: i32) -> i32 {
    if index == removed {
        -1
    } else if index > removed {
        index - 1
    } else {
        index
    }
}

/// A pointer to a record that moves from `from` to `to`.
///
/// # Safety
/// `p` is a readable and writable pointer field.
#[inline]
pub unsafe fn move_ref(p: *mut *mut u8, from: *mut u8, to: *mut u8) {
    if p.read_unaligned() == from {
        p.write_unaligned(to);
    }
}

/// A door sound's parameter byte from its box: the byte itself while the box still shows it (0.8 stands for 201 to 206 of 255: reading it back
/// would change the byte), else the typed number times `scale`, kept in a byte's range (the original wrapped 300 to 44).
#[inline]
pub fn sound_byte(current: u8, box_unchanged: bool, typed: f64, scale: f64) -> u8 {
    if box_unchanged {
        return current;
    }
    crate::glue::cvtt((typed * scale).clamp(0.0, 255.0)) as u8
}

/// The object type after a team was chosen: a villager (4) and a monster (5) follow the team; every other kind (a boss, a party member) stays.
#[inline]
pub fn type_for_team(current: i32, team: i32) -> i32 {
    match current {
        4 | 5 => {
            if team >= 2 {
                5
            } else {
                4
            }
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_after_a_removal() {
        let table: Vec<i32> = (0..6).collect();
        for removed in 0..6 {
            let left: Vec<i32> = table.iter().copied().filter(|&r| r != removed).collect();
            for &r in &table {
                let i = index_after_removal(r, removed);
                if r == removed {
                    assert_eq!(i, -1);
                } else {
                    assert_eq!(left[i as usize], r);
                }
            }
            assert_eq!(index_after_removal(-1, removed), -1);
        }
    }

    /// The delete loop: record i + 1 moves to i, its references first. Each reference must name the same record after it.
    #[test]
    fn references_follow_the_records() {
        for removed in 0..5usize {
            let mut table = [10u8, 11, 12, 13, 14, 0];
            let base = table.as_mut_ptr();
            let mut refs: Vec<*mut u8> = (0..5).map(|i| base.wrapping_add(i)).collect();
            for i in removed..5 {
                for r in refs.iter_mut() {
                    unsafe { move_ref(r, base.wrapping_add(i + 1), base.wrapping_add(i)) };
                }
                unsafe { *base.add(i) = *base.add(i + 1) };
            }
            for (k, r) in refs.iter().enumerate() {
                if k != removed {
                    assert_eq!(unsafe { **r }, 10 + k as u8);
                }
            }
        }
    }

    #[test]
    fn sound_bytes_keep_their_value() {
        // every volume byte is shown with one decimal; unchanged, it stays
        for b in 0..=255u8 {
            assert_eq!(sound_byte(b, true, 0.0, 255.0), b);
        }
        assert_eq!(sound_byte(9, false, 0.7, 255.0), 178); // as the table's reader has it
        assert_eq!(sound_byte(9, false, 1.0, 255.0), 255);
        assert_eq!(sound_byte(9, false, 5.5, 1.0), 5);
        assert_eq!(sound_byte(9, false, 300.0, 1.0), 255);
        assert_eq!(sound_byte(9, false, 2.0, 255.0), 255);
        assert_eq!(sound_byte(9, false, -1.0, 1.0), 0);
        assert_eq!(sound_byte(9, false, f64::NAN, 1.0), 0);
    }

    #[test]
    fn kinds_follow_the_team() {
        assert_eq!([0, 1, 2, 3].map(|t| type_for_team(4, t)), [4, 4, 5, 5]);
        assert_eq!([0, 1, 2, 3].map(|t| type_for_team(5, t)), [4, 4, 5, 5]);
        for t in 0..4 {
            assert_eq!(type_for_team(9, t), 9);
            assert_eq!(type_for_team(7, t), 7);
        }
    }
}
