//! `cargo test` of module game_misc's pure helpers (the C string functions and the ray unit's float arithmetic).
use super::lobjmath::*;
use super::strs::*;

#[test]
fn strings() {
    unsafe {
        assert_eq!(stricmp(b".RFX\0".as_ptr(), b".rfx\0".as_ptr()), 0);
        assert!(stricmp(b".rfx\0".as_ptr(), b".peg\0".as_ptr()) != 0);
        assert_eq!(strcmp(b"\0".as_ptr(), b"\0".as_ptr()), 0);
        assert!(strcmp(b"a\0".as_ptr(), b"\0".as_ptr()) != 0);
        let mut buf = [0xaau8; 8];
        strncpy(buf.as_mut_ptr(), b"ab\0".as_ptr(), 6);
        assert_eq!(&buf, &[b'a', b'b', 0, 0, 0, 0, 0xaa, 0xaa]);
        strncpy(buf.as_mut_ptr(), b"abcdefgh\0".as_ptr(), 4);
        assert_eq!(&buf[..5], b"abcd\0");
    }
}

#[test]
fn bsp_normal_is_double_folded() {
    // 0 -> -1, 1023 -> +1, 511 -> just below 0 (the constant 2/1023 in f64, rounded once)
    assert_eq!(bsp_normal_component(0), -1.0);
    assert_eq!(bsp_normal_component(1023), 1.0);
    assert_eq!(bsp_normal_component(511), (511.0f64 * (2.0 / 1023.0) - 1.0) as f32);
    // with the float constant the result differs for some inputs (the original's form)
    let mut differ = 0;
    for v in 0..1024u32 {
        let f = (v as f32 * (2.0f32 / 1023.0f32)) as f64 - 1.0;
        if (f as f32) != bsp_normal_component(v) {
            differ += 1;
        }
    }
    assert!(differ > 0);
    let n = bsp_normal(0x3ff | (0x200 << 10) | (0 << 20));
    assert_eq!(n.x, 1.0);
    assert_eq!(n.z, -1.0);
}

#[test]
fn dot_and_centroid() {
    let a = vector3::new(1.0, 2.0, 3.0);
    let b = vector3::new(4.0, -5.0, 6.0);
    assert_eq!(a.dot(&b), 12.0);
    assert_eq!(centroid_component(1.0, 2.0, 3.0), 2.0);
    let e = ray_end_minus_pos(&vector3::new(1.0, 1.0, 1.0), &vector3::new(2.0, 2.0, 2.0), &vector3::new(0.5, 0.5, 0.5));
    assert_eq!(e, vector3::new(2.5, 2.5, 2.5));
}
