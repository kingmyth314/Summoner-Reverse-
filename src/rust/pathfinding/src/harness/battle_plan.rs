//! The arithmetic of the agent's `battle` commands (battle.rs), apart from the game so that it can be tested.

/// The place of fighter `i` of `n` in a block of rows ten wide: (to the side, to the back), centred on the block's middle in front.
pub fn formation(i: usize, n: usize, spacing: f32) -> (f32, f32) {
    let row = i / 10;
    let in_row = (n - row * 10).min(10);
    let side = (i % 10) as f32 - (in_row as f32 - 1.0) * 0.5;
    (side * spacing, row as f32 * spacing)
}

/// The mean, the value 99 in 100 frames stay under, and the worst.
pub fn summary(frames: &[f32]) -> (f32, f32, f32) {
    if frames.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mut v = frames.to_vec();
    v.sort_by(f32::total_cmp);
    let mean = v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64;
    (mean as f32, v[(v.len() * 99 / 100).min(v.len() - 1)], v[v.len() - 1])
}

/// The largest square of free cells in a map of rows `w` wide: its side and its middle (column, row).
pub fn widest(free: &[bool], w: usize) -> (usize, usize, usize) {
    // side[c]: the largest square whose last cell is this one (the usual row by row count).
    let mut side = alloc::vec![0usize; free.len()];
    let mut best = (0, 0, 0);
    for i in 0..free.len() {
        if !free[i] {
            continue;
        }
        let (x, z) = (i % w, i / w);
        side[i] = if x == 0 || z == 0 { 1 } else { 1 + side[i - 1].min(side[i - w]).min(side[i - w - 1]) };
        if side[i] > best.0 {
            best = (side[i], x - side[i] / 2, z - side[i] / 2);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_ten() {
        assert_eq!(formation(0, 1, 2.0), (0.0, 0.0));
        assert_eq!((formation(0, 2, 2.0).0, formation(1, 2, 2.0).0), (-1.0, 1.0));
        assert_eq!(formation(9, 25, 1.0), (4.5, 0.0));
        // the last row has 5: centred too
        assert_eq!((formation(20, 25, 1.0), formation(24, 25, 1.0)), ((-2.0, 2.0), (2.0, 2.0)));
    }

    #[test]
    fn widest_square() {
        assert_eq!(widest(&[false; 9], 3), (0, 0, 0));
        // 5 wide, 4 high; a 3 x 3 free square (columns 2-4, rows 0-2), its middle at column 3, row 1
        let map = [1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 1, 1, 0].map(|x| x == 1);
        assert_eq!(widest(&map, 5), (3, 3, 1));
    }

    #[test]
    fn frame_times() {
        assert_eq!(summary(&[]), (0.0, 0.0, 0.0));
        let v: Vec<f32> = (1..=200).map(|x| x as f32).collect();
        assert_eq!(summary(&v), (100.5, 199.0, 200.0));
    }
}
