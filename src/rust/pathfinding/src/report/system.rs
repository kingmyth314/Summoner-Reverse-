//! The computer: Windows, processor, memory, graphics cards, screens. Read only; nothing here starts a 3D driver.
use crate::graphics_cards::{self as cards, Present};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::mem::{size_of, zeroed};
use core::ptr::null;
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayDevicesA, EnumDisplaySettingsA, DEVMODEA, DISPLAY_DEVICEA, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
};
use windows_sys::Win32::System::Environment::GetEnvironmentVariableA;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetNativeSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX, SYSTEM_INFO};
use windows_sys::Win32::System::WindowsProgramming::{GetComputerNameA, GetUserNameA};

pub fn now() -> String {
    unsafe {
        let mut t: SYSTEMTIME = zeroed();
        GetLocalTime(&mut t);
        format!("{:04}-{:02}-{:02}, {:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute)
    }
}

/// What must not be in the report: the player's name in Windows, the name of the player's folder, the computer's name, the network's.
pub fn names() -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    unsafe {
        let mut b = [0u8; 300];
        let mut n = b.len() as u32;
        if GetUserNameA(b.as_mut_ptr(), &mut n) != 0 {
            out.push(until_nul(&b));
        }
        n = b.len() as u32;
        if GetComputerNameA(b.as_mut_ptr(), &mut n) != 0 {
            out.push(until_nul(&b));
        }
        for v in [c"USERNAME", c"USERPROFILE", c"COMPUTERNAME", c"USERDOMAIN"] {
            b = [0; 300];
            let n = GetEnvironmentVariableA(v.as_ptr().cast(), b.as_mut_ptr(), b.len() as u32) as usize;
            if n > 0 && n < b.len() {
                out.push(b[..n].rsplit(|&c| c == b'\\').next().unwrap_or(b"").to_vec());
            }
        }
    }
    out
}
fn until_nul(b: &[u8]) -> Vec<u8> {
    b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())].to_vec()
}

pub fn gib(bytes: u64) -> String {
    let tenths = (bytes as f64 / (1u64 << 30) as f64 * 10.0 + 0.5) as u64;
    if tenths % 10 == 0 { format!("{} GB", tenths / 10) } else { format!("{}.{} GB", tenths / 10, tenths % 10) }
}

/// "Windows 11, build 26100": the number tells 10 and 11 apart, Windows itself says 10.0 for both.
fn windows(major: u32, minor: u32, build: u32) -> String {
    let name = match (major, minor) {
        (10, 0) if build >= 22000 => "Windows 11".into(),
        (10, 0) => "Windows 10".into(),
        (6, 3) => "Windows 8.1".into(),
        (6, 2) => "Windows 8".into(),
        (6, 1) => "Windows 7".into(),
        _ => format!("Windows {major}.{minor}"),
    };
    format!("{name}, build {build}")
}

/// Numbers of ntdll's: GetVersionEx tells programs without a manifest an old version.
#[repr(C)]
struct Version {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    pack: [u16; 128],
}

unsafe fn windows_version() -> String {
    let mut v: Version = zeroed();
    v.size = size_of::<Version>() as u32;
    let nt = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
    if let Some(f) = GetProcAddress(nt, c"RtlGetVersion".as_ptr().cast()) {
        let f: unsafe extern "system" fn(*mut Version) -> i32 = core::mem::transmute(f);
        f(&mut v);
    }
    // Wine has this function and Windows does not
    let wine = if GetProcAddress(nt, c"wine_get_version".as_ptr().cast()).is_some() { " (Wine)" } else { "" };
    windows(v.major, v.minor, v.build) + wine
}

fn processor() -> String {
    #[cfg(target_arch = "x86_64")]
    {
        use core::arch::x86_64::__cpuid;
        #[allow(unused_unsafe)]
        unsafe {
            if __cpuid(0x8000_0000).eax >= 0x8000_0004 {
                let mut b = Vec::new();
                for leaf in 0x8000_0002..=0x8000_0004u32 {
                    let r = __cpuid(leaf);
                    for w in [r.eax, r.ebx, r.ecx, r.edx] {
                        b.extend_from_slice(&w.to_le_bytes());
                    }
                }
                return String::from_utf8_lossy(&until_nul(&b)).split_whitespace().collect::<Vec<_>>().join(" ");
            }
        }
    }
    "unknown".into()
}

pub fn computer() -> Vec<String> {
    unsafe {
        let mut s: SYSTEM_INFO = zeroed();
        GetNativeSystemInfo(&mut s);
        let mut m: MEMORYSTATUSEX = zeroed();
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut m);
        Vec::from([
            windows_version(),
            format!("Processor: {}, {} threads", processor(), s.dwNumberOfProcessors),
            format!("Memory: {}, {} free", gib(m.ullTotalPhys), gib(m.ullAvailPhys)),
        ])
    }
}

fn card(c: &Present) -> String {
    let mut t = c.name.clone();
    if c.software {
        return t + " (Windows' own substitute for a graphics card)";
    }
    t += &format!(": {} memory of its own, {} shared", gib(c.own_memory), gib(c.shared_memory));
    match c.driver {
        Some(v) => t += &format!(", driver {}.{}.{}.{}", v[0], v[1], v[2], v[3]),
        None => t += ", driver version unknown",
    }
    // NVIDIA's own number for a driver is the last five digits of Windows' number
    if let (0x10de, Some(v)) = (c.vendor, c.driver) {
        let n = (v[2] as u32 % 10) * 10000 + v[3] as u32;
        t += &format!(" (NVIDIA {}.{:02})", n / 100, n % 100);
    }
    t + &format!(", id {:04x}:{:04x}, {}", c.vendor, c.device, match c.screens {
        0 => "no screen connected to it".into(),
        1 => "1 screen connected to it".into(),
        n => format!("{n} screens connected to it"),
    })
}

pub fn cards() -> Vec<String> {
    let all = cards::present();
    if all.is_empty() {
        return Vec::from(["Windows named none.".into()]);
    }
    all.iter().map(card).collect()
}

pub fn screens() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut i = 0;
        loop {
            let mut d: DISPLAY_DEVICEA = zeroed();
            d.cb = size_of::<DISPLAY_DEVICEA>() as u32;
            if EnumDisplayDevicesA(null(), i, &mut d, 0) == 0 {
                break;
            }
            i += 1;
            let mut m: DEVMODEA = zeroed();
            m.dmSize = size_of::<DEVMODEA>() as u16;
            if d.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP == 0 || EnumDisplaySettingsA(d.DeviceName.as_ptr().cast(), ENUM_CURRENT_SETTINGS, &mut m) == 0 {
                continue;
            }
            let on: Vec<u8> = d.DeviceString.iter().map(|&c| c as u8).collect();
            let main = if d.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0 { ", the main screen" } else { "" };
            out.push(format!("{} x {}, {} Hz, {} bits{main}, on {}", m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency, m.dmBitsPerPel, String::from_utf8_lossy(&until_nul(&on))));
        }
    }
    if out.is_empty() {
        out.push("Windows named none.".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts() {
        assert_eq!([windows(10, 0, 19045), windows(10, 0, 22000), windows(6, 1, 7601), windows(11, 2, 5)],
                   ["Windows 10, build 19045", "Windows 11, build 22000", "Windows 7, build 7601", "Windows 11.2, build 5"]);
        assert_eq!([gib(8 << 30), gib(1610612736), gib(0), gib(134217728)], ["8 GB", "1.5 GB", "0 GB", "0.1 GB"]);
        let mut c = Present { name: "NVIDIA GeForce RTX 4070".into(), vendor: 0x10de, device: 0x2786, own_memory: 12 << 30, shared_memory: 16 << 30, software: false,
                              driver: Some([32, 0, 15, 6094]), screens: 0 };
        assert_eq!(card(&c), "NVIDIA GeForce RTX 4070: 12 GB memory of its own, 16 GB shared, driver 32.0.15.6094 (NVIDIA 560.94), id 10de:2786, no screen connected to it");
        c.vendor = 0x8086;
        c.driver = None;
        c.screens = 1;
        assert!(card(&c).ends_with("driver version unknown, id 8086:2786, 1 screen connected to it"));
    }

    #[test]
    fn this_computer() {
        let c = computer();
        assert!(c[0].starts_with("Windows 1") && !c[1].contains("unknown") && !c[2].contains(" 0 GB"), "{c:?}");
        assert!(names().iter().any(|n| !n.is_empty()));
    }
}
