//! Where a copy of Summoner may be: this program's folder, Steam's libraries, GOG, Windows' list of programs, the usual folders. It only reads.
use crate::{check, win};
use std::{env, fs, path::{Path, PathBuf}};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

/// The folders named by "path" in Steam's libraryfolders.vdf: lines of two quoted words, with \\ for a backslash.
pub fn steam_libraries(vdf: &str) -> Vec<PathBuf> {
    vdf.lines().filter_map(|l| {
        let mut q = l.trim().splitn(5, '"');
        let (key, value) = (q.nth(1)?, q.nth(1)?);
        (key.eq_ignore_ascii_case("path") && !value.is_empty()).then(|| PathBuf::from(value.replace("\\\\", "\\")))
    }).collect()
}

fn children(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default()
}

fn places() -> Vec<PathBuf> {
    let mut v = Vec::new();
    v.extend(env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)));
    v.extend(env::current_dir().ok());
    // Steam
    let mut steam = Vec::new();
    steam.extend(win::reg_string(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"));
    steam.extend(win::reg_string(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"));
    for s in steam.iter().map(|s| PathBuf::from(s.replace('/', "\\"))) {
        let mut libs = vec![s.clone()];
        if let Ok(t) = fs::read(s.join(r"steamapps\libraryfolders.vdf")) {
            libs.extend(steam_libraries(&String::from_utf8_lossy(&t)));
        }
        for l in libs {
            v.extend(children(&l.join(r"steamapps\common")));
        }
    }
    // GOG, and every program in Windows' list whose name has Summoner in it
    for root in [r"SOFTWARE\WOW6432Node\GOG.com\Games", r"SOFTWARE\GOG.com\Games"] {
        for k in win::reg_keys(HKEY_LOCAL_MACHINE, root) {
            v.extend(win::reg_string(HKEY_LOCAL_MACHINE, &format!(r"{root}\{k}"), "path").map(PathBuf::from));
        }
    }
    for (hive, root) in [(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"), (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall")] {
        for k in win::reg_keys(hive, root) {
            let key = format!(r"{root}\{k}");
            if win::reg_string(hive, &key, "DisplayName").is_some_and(|n| n.to_lowercase().contains("summoner")) {
                v.extend(win::reg_string(hive, &key, "InstallLocation").map(|p| PathBuf::from(p.trim_matches('"'))));
            }
        }
    }
    // The usual folders of each fixed drive, and where this program puts a separate copy
    for d in win::fixed_drives() {
        for p in [r"GOG Games\Summoner", r"Games\Summoner", "Summoner", r"Program Files (x86)\THQ\Summoner", r"Program Files (x86)\Volition\Summoner",
            r"Program Files (x86)\Summoner", r"Program Files\Summoner", r"Program Files (x86)\GOG Galaxy\Games\Summoner", r"SteamLibrary\steamapps\common\Summoner"] {
            v.push(d.join(p));
        }
    }
    v.extend(crate::work::own_folder());
    v
}

/// The folders that look like a copy, each once, in the order of the search.
pub fn copies() -> Vec<PathBuf> {
    let (mut seen, mut out) = (Vec::new(), Vec::new());
    for p in places() {
        // Half a separate copy (stopped, or the computer went off) is none; the setup offers to make it again.
        if !p.is_absolute() || !check::looks_like(&p) || crate::work::unfinished(&p) {
            continue;
        }
        let id = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if !seen.contains(&id) {
            // The name as Windows writes it (Steam's registry value is in small letters), without the \\?\ that is for programs.
            let plain = id.to_str().and_then(|s| s.strip_prefix(r"\\?\")).filter(|s| s.as_bytes().get(1) == Some(&b':')).map(PathBuf::from);
            out.push(plain.unwrap_or(p));
            seen.push(id);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn libraries() {
        let t = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\"\r\n\t\t\"totalsize\"\t\"0\"\n";
        assert_eq!(steam_libraries(t), [PathBuf::from(r"C:\Program Files (x86)\Steam"), PathBuf::from(r"D:\Games")]);
        assert!(steam_libraries("\"path\"\n\"path\" \"\"\npath").is_empty());
    }
}
