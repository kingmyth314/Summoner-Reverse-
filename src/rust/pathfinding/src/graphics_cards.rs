//! The computer's graphics cards by name (round 22, 2026-12-30, src/rust/notes/r22-report.md): which one Vulkan takes ([Display] GraphicsCard), the
//! rows of that setting, and the list in the report. The list comes from Windows (dxgi.dll), which starts no 3D driver; Vulkan gives a card the same
//! name but for signs such as (R), which `key` leaves out.
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What decides about a card, in the order Vulkan lists them.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub name: String,
    /// Vulkan 1.3 and a queue that draws into the window.
    pub usable: bool,
    /// A card of its own, not a part of the processor.
    pub separate: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wish {
    /// Nothing asked for.
    Automatic,
    Taken,
    /// No card has the name.
    Unknown,
    /// The card is there and cannot run the game with Vulkan.
    Unusable,
}

/// Letters and digits in lower case, without (R) and (TM).
fn key(name: &str) -> String {
    let low = name.to_ascii_lowercase().replace("(r)", " ").replace("(tm)", " ");
    low.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}
pub fn same(a: &str, b: &str) -> bool {
    key(a) == key(b)
}
pub fn is_automatic(wanted: &str) -> bool {
    let k = key(wanted);
    k.is_empty() || k == "automatic" || k == "auto"
}

/// The card to use: the one asked for, else the first separate card, else the first that works.
pub fn choose(cards: &[Candidate], wanted: &str) -> (Option<usize>, Wish) {
    let automatic = cards.iter().position(|c| c.usable && c.separate).or_else(|| cards.iter().position(|c| c.usable));
    if is_automatic(wanted) {
        return (automatic, Wish::Automatic);
    }
    match cards.iter().position(|c| c.usable && same(&c.name, wanted)) {
        Some(i) => (Some(i), Wish::Taken),
        None if cards.iter().any(|c| same(&c.name, wanted)) => (automatic, Wish::Unusable),
        None => (automatic, Wish::Unknown),
    }
}

/// One card as Windows has it.
pub struct Present {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub own_memory: u64,
    pub shared_memory: u64,
    /// Windows' own substitute for a card.
    pub software: bool,
    /// The driver's version, four numbers.
    pub driver: Option<[u16; 4]>,
    /// Screens connected to it.
    pub screens: usize,
}

/// The cards that are in the computer now.
#[cfg(not(test))]
pub fn present() -> Vec<Present> {
    unsafe { dxgi::list() }
}
#[cfg(test)]
pub fn present() -> Vec<Present> {
    Vec::new()
}

#[cfg(not(test))]
mod dxgi {
    use super::Present;
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::ffi::c_void;
    use core::mem::{transmute, zeroed};
    use core::ptr::null_mut;
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

    const FACTORY1: GUID = GUID::from_u128(0x770aae78_f26f_4dba_a829_253c83d1b387);
    const DEVICE: GUID = GUID::from_u128(0x54ec77fa_1377_44e6_8c32_88fd5f44c84c);
    const SOFTWARE: u32 = 2;

    /// DXGI_ADAPTER_DESC1.
    #[repr(C)]
    struct Desc {
        name: [u16; 128],
        vendor: u32,
        device: u32,
        subsystem: u32,
        revision: u32,
        own_memory: usize,
        own_system: usize,
        shared: usize,
        luid: [u32; 2],
        flags: u32,
    }

    type Com = *mut c_void;
    /// Entry `i` of a COM object's table.
    unsafe fn method(o: Com, i: usize) -> *const c_void {
        *(*(o as *const *const *const c_void)).add(i)
    }
    unsafe fn release(o: Com) {
        let f: unsafe extern "system" fn(Com) -> u32 = transmute(method(o, 2));
        f(o);
    }

    pub unsafe fn list() -> Vec<Present> {
        let mut out = Vec::new();
        let lib = LoadLibraryA(c"dxgi.dll".as_ptr().cast());
        if lib.is_null() {
            return out;
        }
        let Some(create) = GetProcAddress(lib, c"CreateDXGIFactory1".as_ptr().cast()) else { return out };
        let create: unsafe extern "system" fn(*const GUID, *mut Com) -> i32 = transmute(create);
        let mut factory = null_mut();
        if create(&FACTORY1, &mut factory) < 0 || factory.is_null() {
            return out;
        }
        let next: unsafe extern "system" fn(Com, u32, *mut Com) -> i32 = transmute(method(factory, 12)); // EnumAdapters1
        for i in 0..16 {
            let mut card = null_mut();
            if next(factory, i, &mut card) < 0 || card.is_null() {
                break;
            }
            let desc: unsafe extern "system" fn(Com, *mut Desc) -> i32 = transmute(method(card, 10)); // GetDesc1
            let supports: unsafe extern "system" fn(Com, *const GUID, *mut i64) -> i32 = transmute(method(card, 9)); // CheckInterfaceSupport
            let output: unsafe extern "system" fn(Com, u32, *mut Com) -> i32 = transmute(method(card, 7)); // EnumOutputs
            let mut d: Desc = zeroed();
            if desc(card, &mut d) >= 0 {
                let mut version = 0i64;
                let driver = (supports(card, &DEVICE, &mut version) >= 0)
                    .then_some([(version >> 48) as u16, (version >> 32) as u16, (version >> 16) as u16, version as u16]);
                let mut screens = 0;
                let mut o = null_mut();
                while screens < 16 && output(card, screens, &mut o) >= 0 && !o.is_null() {
                    release(o);
                    o = null_mut();
                    screens += 1;
                }
                let n = d.name.iter().position(|&c| c == 0).unwrap_or(128);
                out.push(Present {
                    name: String::from_utf16_lossy(&d.name[..n]).trim().into(),
                    vendor: d.vendor,
                    device: d.device,
                    own_memory: d.own_memory as u64,
                    shared_memory: d.shared as u64,
                    software: d.flags & SOFTWARE != 0,
                    driver,
                    screens: screens as usize,
                });
            }
            release(card);
        }
        release(factory);
        out
    }
}

pub const AUTOMATIC: &str = "Automatic";

/// The values of [Display] GraphicsCard on the settings pages: Automatic, then the names of the cards, each once.
pub fn names() -> Vec<String> {
    list_of(present().iter().filter(|c| !c.software).map(|c| c.name.as_str()))
}
fn list_of<'a>(cards: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::from([AUTOMATIC.to_string()]);
    for c in cards {
        // the ini holds plain text
        let c: String = c.chars().filter(|c| (' '..'\x7f').contains(c)).collect();
        if !is_automatic(&c) && !out.iter().any(|o| same(o, &c)) {
            out.push(c);
        }
    }
    out
}

/// The value after (`by` 1) or before (-1) `v` in the list, round the end; from a name that is not there to Automatic.
pub fn step(v: &str, by: i32) -> String {
    step_in(&names(), v, by)
}
fn step_in(names: &[String], v: &str, by: i32) -> String {
    let i = if is_automatic(v) { Some(0) } else { names.iter().position(|n| same(n, v)) };
    names[i.map_or(0, |i| (i as i32 + by).rem_euclid(names.len() as i32) as usize)].clone()
}

/// What the settings page shows for the value.
pub fn shown(v: &str) -> String {
    if is_automatic(v) { AUTOMATIC.into() } else { v.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, usable: bool, separate: bool) -> Candidate {
        Candidate { name: name.into(), usable, separate }
    }

    #[test]
    fn choice() {
        let arc = "Intel(R) Arc(TM) 140V GPU (8GB)";
        let two = [card(arc, true, false), card("NVIDIA GeForce RTX 4070", true, true), card("NVIDIA GeForce GT 710", false, true)];
        // as before round 22: the first separate card that works, else the first that works
        for auto in ["", "Automatic", " auto ", "AUTOMATIC"] {
            assert_eq!(choose(&two, auto), (Some(1), Wish::Automatic));
        }
        assert_eq!(choose(&two[..1], ""), (Some(0), Wish::Automatic));
        assert_eq!(choose(&two[2..], ""), (None, Wish::Automatic));
        assert_eq!(choose(&[], arc), (None, Wish::Unknown));
        assert_eq!(choose(&two, arc), (Some(0), Wish::Taken));
        assert_eq!(choose(&two, "intel arc 140v gpu 8gb"), (Some(0), Wish::Taken));
        assert_eq!(choose(&two, "RTX 4070"), (Some(1), Wish::Unknown)); // a part of a name is no name
        assert_eq!(choose(&two, "NVIDIA GeForce GT 710"), (Some(1), Wish::Unusable));
        // two of the same: the one that works
        assert_eq!(choose(&[card("A", false, true), card("A", true, false)], "a"), (Some(1), Wish::Taken));
    }

    #[test]
    fn rows() {
        let n = list_of(["Intel(R) UHD Graphics", "NVIDIA GeForce RTX\u{ae} 4070", "Intel UHD Graphics", ""].into_iter());
        assert_eq!(n, ["Automatic", "Intel(R) UHD Graphics", "NVIDIA GeForce RTX 4070"]);
        assert_eq!([step_in(&n, "", 1), step_in(&n, "Automatic", -1), step_in(&n, "nvidia geforce rtx 4070", 1), step_in(&n, "gone", 1), step_in(&n, "gone", -1)],
                   [n[1].clone(), n[2].clone(), n[0].clone(), n[0].clone(), n[0].clone()]);
        assert_eq!(step_in(&n[..1], "Automatic", 1), "Automatic");
        assert_eq!((shown(""), shown("X 1")), ("Automatic".into(), "X 1".into()));
    }
}
