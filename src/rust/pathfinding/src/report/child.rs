//! This exe again as a child that may crash or hang without harm: it gets a time limit, writes a log of its own, and that log and the copy of the
//! settings are deleted when it has ended. Only these two files are ever deleted, by their whole names.
use super::path_in;
use crate::settings::exe_path;
use crate::settings::ini::{key, Ini, Key};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::CStr;
use core::mem::{size_of, zeroed};
use core::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::{CopyFileA, CreateFileA, DeleteFileA, ReadFile, WriteFile, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows_sys::Win32::System::Diagnostics::Debug::{SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX};
use windows_sys::Win32::System::SystemInformation::GetWindowsDirectoryA;
use windows_sys::Win32::System::Threading::{CreateProcessA, GetExitCodeProcess, TerminateProcess, WaitForSingleObject, PROCESS_INFORMATION, STARTUPINFOA};

/// The log of a child, and the settings of the speed test's game. Beside the exe, as the game's own.
pub const LOG: &[u8] = b"summoner-report-try.log";
pub const INI: &CStr = c"summoner-speedtest.ini";
/// Before the line of a child's log that is its answer.
pub const ANSWER: &str = "report: ";
/// Seconds: a driver that needs longer to start is a finding.
const TRY_LIMIT: u32 = 20;
/// One renderer of the speed test, loading included. The child itself gives up a little earlier (speed.rs).
pub const RUN_LIMIT: u32 = 45;

/// The first `room` bytes of a file.
pub fn read(path: &[u8], room: usize) -> Option<Vec<u8>> {
    let path = crate::settings::ini::z(path);
    unsafe {
        let h = CreateFileA(path.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut b = alloc::vec![0u8; room];
        let mut n = 0;
        let ok = ReadFile(h, b.as_mut_ptr(), room as u32, &mut n, null_mut()) != 0;
        CloseHandle(h);
        b.truncate(n as usize);
        ok.then_some(b)
    }
}

/// Err: the Windows error number.
pub fn write(path: &[u8], text: &[u8]) -> Result<(), u32> {
    let path = crate::settings::ini::z(path);
    unsafe {
        let h = CreateFileA(path.as_ptr(), GENERIC_WRITE, 0, null(), CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return Err(GetLastError());
        }
        let mut n = 0;
        let ok = WriteFile(h, text.as_ptr(), text.len() as u32, &mut n, null_mut()) != 0 && n as usize == text.len();
        let e = GetLastError();
        CloseHandle(h);
        if ok { Ok(()) } else { Err(e) }
    }
}

/// Windows' own editor with the file; the program does not wait for it.
pub fn notepad(file: &[u8]) {
    unsafe {
        let mut dir = [0u8; 260];
        let n = GetWindowsDirectoryA(dir.as_mut_ptr(), 260) as usize;
        let exe = path_in(&dir[..n.min(259)], b"\\notepad.exe");
        let mut line = [b"\"", &exe[..exe.len() - 1], b"\" \"", file, b"\"\0"].concat();
        if let Some((p, _)) = start(&exe, &mut line) {
            CloseHandle(p);
        }
    }
}

unsafe fn start(exe: &[u8], line: &mut [u8]) -> Option<(*mut core::ffi::c_void, u32)> {
    let mut si: STARTUPINFOA = zeroed();
    si.cb = size_of::<STARTUPINFOA>() as u32;
    let mut pi: PROCESS_INFORMATION = zeroed();
    if CreateProcessA(exe.as_ptr(), line.as_mut_ptr(), null(), null(), 0, 0, null(), null(), &si, &mut pi) == 0 {
        return None;
    }
    CloseHandle(pi.hThread);
    Some((pi.hProcess, pi.dwProcessId))
}

#[derive(PartialEq, Debug)]
enum End {
    NotStarted,
    /// The time limit; the child was ended.
    TooLong,
    Code(u32),
}

/// This exe with `words`, for at most `limit` seconds.
unsafe fn run(words: &str, limit: u32) -> End {
    // no window of Windows' own about a crash of the child, which inherits this
    let before = SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    let exe = exe_path();
    let mut line = [b"\"", &exe[..exe.len() - 1], b"\" ", words.as_bytes(), b"\0"].concat();
    let p = start(&exe, &mut line);
    SetErrorMode(before);
    let Some((p, _)) = p else { return End::NotStarted };
    let end = if WaitForSingleObject(p, limit * 1000) == WAIT_OBJECT_0 {
        let mut code = 0;
        GetExitCodeProcess(p, &mut code);
        End::Code(code)
    } else {
        TerminateProcess(p, 9);
        WaitForSingleObject(p, 5000);
        End::TooLong
    };
    CloseHandle(p);
    end
}

/// A child's log line without its time.
fn text_of(l: &[u8]) -> String {
    let l = l.strip_suffix(b"\r").unwrap_or(l);
    let timed = l.len() > 13 && l[2] == b':' && l[5] == b':' && l[8] == b'.' && l[12] == b' ';
    String::from_utf8_lossy(if timed { &l[13..] } else { l }).into_owned()
}

/// What the report says about a child: its answers, or how it ended and its last words.
fn told(end: &End, log: Option<&[u8]>, limit: u32) -> Vec<String> {
    let lines: Vec<String> = log.unwrap_or(b"").split(|&c| c == b'\n').filter(|l| !l.is_empty()).map(text_of).collect();
    let mut out: Vec<String> = lines.iter().filter_map(|l| l.strip_prefix(ANSWER)).map(Into::into).collect();
    match end {
        End::Code(0) if !out.is_empty() => return out,
        End::Code(0) => out.push("ENDED without an answer.".into()),
        End::Code(1) if !out.is_empty() => {}
        End::Code(c) if *c >= 0x8000_0000 => out.push(format!("CRASHED (0x{c:08X}).")),
        End::Code(c) => out.push(format!("FAILED (code {c}).")),
        End::TooLong => out.push(format!("DID NOT ANSWER within {limit} seconds and was ended.")),
        End::NotStarted => out.push("The test could not be started.".into()),
    }
    let rest: Vec<&String> = lines.iter().filter(|l| !l.starts_with(ANSWER)).collect();
    if !rest.is_empty() {
        out.push("Its last lines:".into());
        out.extend(rest[rest.len().saturating_sub(12)..].iter().map(|l| format!("  {l}")));
    }
    out
}

unsafe fn delete(folder: &[u8], name: &[u8]) {
    DeleteFileA(path_in(folder, name).as_ptr());
}

unsafe fn ask(folder: &[u8], words: &str, limit: u32) -> Vec<String> {
    delete(folder, LOG);
    let end = run(words, limit);
    let log = read(&[folder, LOG].concat(), 1 << 20);
    delete(folder, LOG);
    told(&end, log.as_deref(), limit)
}

/// `renderer`: "opengl" or "vulkan". Starts it in a hidden window and closes it.
pub unsafe fn try_renderer(folder: &[u8], renderer: &str) -> Vec<String> {
    ask(folder, &format!("-report-try {renderer}"), TRY_LIMIT)
}

/// The player's settings with what a fair and harmless test needs. The section [Debug] goes whole, so no test switch of the player's ini counts.
fn prepare(folder: &[u8], ini: &Ini, renderer: &str) -> Result<(), u32> {
    static S: [(Key, &str); 11] = [
        (key!("Experimental", "VSync"), "0"),
        (key!("Experimental", "FrameRateCap"), "0"),
        (key!("Experimental", "Autosave"), "0"),
        (key!("Experimental", "AutosaveOnLevelChange"), "0"),
        (key!("Experimental", "AutosaveMinutes"), "0"),
        (key!("Display", "VulkanPresent"), "Auto"),
        (key!("Game", "SkipIntroMovies"), "1"),
        (key!("Mods", "Enabled"), "0"),
        // the game's clock goes a sixtieth of a second a frame, so that every computer plays the same battle
        (key!("Debug", "FixedFrameTime"), "1/60"),
        (key!("Debug", "FixedSeed"), "22"),
        // no second copy of the player's game is stopped by this one, nor this one by it
        (key!("Debug", "MultiInstance"), "1"),
    ];
    static MODE: Key = key!("Display", "Mode");
    static BRIGHTNESS: Key = key!("Display", "Brightness");
    static RENDERER: Key = key!("Display", "Renderer");
    let path = path_in(folder, INI.to_bytes());
    unsafe {
        if ini.exists() && CopyFileA(path_in(ini.path(), b"").as_ptr(), path.as_ptr(), 0) == 0 {
            return Err(GetLastError());
        }
    }
    let own = Ini::new();
    own.set_path(&path);
    own.remove_section(c"Debug")?;
    own.remove_section(c"Pending")?;
    for (k, v) in &S {
        own.set(k, v.as_bytes())?;
    }
    own.set(&RENDERER, renderer.as_bytes())?;
    // never a display mode of its own, never the monitor's gamma
    if !own.str(&MODE, "", 32).eq_ignore_ascii_case(b"Window") {
        own.set(&MODE, b"Fullscreen")?;
    }
    if !own.str(&BRIGHTNESS, "", 32).eq_ignore_ascii_case(b"Off") {
        own.set(&BRIGHTNESS, b"Shader")?;
    }
    Ok(())
}

/// Every renderer in turn. One that does not start ends its own test with the reason.
pub unsafe fn speed_test(folder: &[u8], ini: &Ini) -> Vec<String> {
    let mut out = Vec::from([String::from("The battle \"Host against host\", played by the computer; no VSync and no limit on the frame rate.")]);
    for renderer in ["OpenGL", "Vulkan"] {
        match prepare(folder, ini, renderer) {
            Ok(()) => out.extend(ask(folder, &format!("-nosound -nomods -speedtest-run {}", renderer.to_ascii_lowercase()), RUN_LIMIT).into_iter().map(|l| format!("{renderer}: {l}"))),
            Err(e) => out.push(format!("{renderer}: no test, the settings for it could not be written (Windows error {e}).")),
        }
        delete(folder, INI.to_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_child_told() {
        let log = b"12:00:00.123 vulkan: GPU 0: X\r\n12:00:00.200 report: Starts.\r\nreport: Card: X\r\n";
        assert_eq!(told(&End::Code(0), Some(log), 20), ["Starts.", "Card: X"]);
        assert_eq!(told(&End::Code(0xC000_0005), Some(log), 20), ["Starts.", "Card: X", "CRASHED (0xC0000005).", "Its last lines:", "  vulkan: GPU 0: X"]);
        assert_eq!(told(&End::Code(1), Some(log), 20), ["Starts.", "Card: X", "Its last lines:", "  vulkan: GPU 0: X"]);
        assert_eq!(told(&End::Code(0), None, 20), ["ENDED without an answer."]);
        assert_eq!(told(&End::Code(3), Some(b""), 20), ["FAILED (code 3)."]);
        assert_eq!(told(&End::TooLong, None, 20), ["DID NOT ANSWER within 20 seconds and was ended."]);
    }

    #[test]
    fn the_settings_of_the_test() {
        let dir = std::env::temp_dir().join(std::format!("summoner-report-speed-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let folder = std::format!("{}\\", dir.display()).into_bytes();
        let ini = Ini::new();
        ini.set_path(&[&folder[..], b"summonerfix.ini"].concat());
        // without a file: borderless, and no file for the player
        prepare(&folder, &ini, "Vulkan").unwrap();
        assert!(!dir.join("summonerfix.ini").exists());
        let t = std::fs::read_to_string(dir.join("summoner-speedtest.ini")).unwrap();
        assert!(t.contains("Mode=Fullscreen\r\n") && t.contains("Renderer=Vulkan\r\n") && t.contains("Brightness=Shader\r\n"), "{t}");
        std::fs::remove_file(dir.join("summoner-speedtest.ini")).unwrap();
        let mine = "; mine\r\n[Display]\r\nMode=Exclusive\r\nBrightness=Ramp\r\nRenderScale=2\r\n[Experimental]\r\nVSync=1\r\nFrameRateCap=60\r\n[Debug]\r\nAgent=1\r\n[Pending]\r\nTried=1\r\n";
        std::fs::write(dir.join("summonerfix.ini"), mine).unwrap();
        prepare(&folder, &ini, "OpenGL").unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("summonerfix.ini")).unwrap(), mine);
        let t = std::fs::read_to_string(dir.join("summoner-speedtest.ini")).unwrap();
        for has in ["Mode=Fullscreen", "Brightness=Shader", "RenderScale=2", "VSync=0", "FrameRateCap=0", "Renderer=OpenGL", "FixedFrameTime=1/60"] {
            assert!(t.contains(&std::format!("{has}\r\n")), "{has} in {t}");
        }
        for no in ["Exclusive", "Ramp", "Agent", "Pending", "Tried"] {
            assert!(!t.contains(no), "{no} in {t}");
        }
        for f in ["summonerfix.ini", "summoner-speedtest.ini"] {
            std::fs::remove_file(dir.join(f)).unwrap();
        }
        std::fs::remove_dir(&dir).unwrap();
    }
}
