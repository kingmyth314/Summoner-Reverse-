//! `cargo test` of module ls_world: the C string helpers (the rest needs the C++ and is tested by
//! tools/rust-ls_world-difftest.mjs).
use super::strs::*;

fn cs(s: &str) -> std::vec::Vec<u8> {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    v
}
fn to_str(p: &[u8]) -> &str {
    let n = p.iter().position(|&c| c == 0).unwrap();
    core::str::from_utf8(&p[..n]).unwrap()
}

extern crate std;

#[test]
fn stricmp_folds_ascii() {
    unsafe {
        assert_eq!(stricmp(cs("Rand-Forest01").as_ptr(), cs("rand-forest01").as_ptr()), 0);
        assert!(stricmp(cs("rand-forest01_v2").as_ptr(), cs("rand-forest01").as_ptr()) != 0);
        assert!(stricmp(cs("a").as_ptr(), cs("b").as_ptr()) < 0);
        assert_eq!(stricmp(cs("").as_ptr(), cs("").as_ptr()), 0);
    }
}

#[test]
fn strnicmp_prefix() {
    unsafe {
        assert_eq!(strnicmp(cs("$HILLS001").as_ptr(), cs("$hills").as_ptr(), 6), 0);
        assert_eq!(strnicmp(cs("$hil").as_ptr(), cs("$hills").as_ptr(), 6) < 0, true);
        assert!(strnicmp(cs("$forest2").as_ptr(), cs("$fores").as_ptr(), 7) != 0);
        assert_eq!(strnicmp(cs("$orenian9").as_ptr(), cs("$orenian").as_ptr(), 8), 0);
    }
}

#[test]
fn copy_cat_format() {
    unsafe {
        let mut b = [0xffu8; 48];
        strcpy(b.as_mut_ptr(), cs("rand-orenia01").as_ptr());
        strcat(b.as_mut_ptr(), cs("_v2").as_ptr());
        assert_eq!(to_str(&b), "rand-orenia01_v2");
        fmt_prefix_int(b.as_mut_ptr(), cs("Khosani Master#").as_ptr(), 7);
        assert_eq!(to_str(&b), "Khosani Master#7");
        fmt_prefix_int(b.as_mut_ptr(), cs("x").as_ptr(), -120);
        assert_eq!(to_str(&b), "x-120");
        let n = append(b.as_mut_ptr(), 0, cs("random_encounters").as_ptr());
        append(b.as_mut_ptr(), n, cs(" is TRUE\n").as_ptr());
        assert_eq!(to_str(&b), "random_encounters is TRUE\n");
    }
}
