//! The speed test's numbers.
use alloc::format;
use alloc::string::String;

/// Milliseconds of every frame, in one line for the log; None without enough frames to say anything.
pub fn summary(ms: &[f32]) -> Option<String> {
    if ms.len() < 30 {
        return None;
    }
    let mut v = ms.to_vec();
    v.sort_by(f32::total_cmp);
    let sum = |s: &[f32]| s.iter().map(|&x| x as f64).sum::<f64>();
    let mean = sum(&v) / v.len() as f64;
    let slow = &v[v.len() - (v.len() / 100).max(1)..];
    let slow = sum(slow) / slow.len() as f64;
    Some(format!("{:.0} frames a second ({} frames, {:.2} ms each on average, half of them under {:.2} ms; the slowest hundredth {:.2} ms, the slowest {:.2} ms)",
                 1000.0 / mean, v.len(), mean, v[v.len() / 2], slow, v[v.len() - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn numbers() {
        assert_eq!(summary(&[1.0; 29]), None);
        let mut v = vec![4.0f32; 198];
        v.insert(5, 24.0);
        v.insert(100, 44.0);
        // 860 ms in 200 frames; the slowest hundredth: two frames
        assert_eq!(summary(&v).unwrap(), "233 frames a second (200 frames, 4.30 ms each on average, half of them under 4.00 ms; the slowest hundredth 34.00 ms, the slowest 44.00 ms)");
    }
}
