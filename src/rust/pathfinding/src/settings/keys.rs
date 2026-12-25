//! The key list's data without windows: the game's actions, [KeyBindings] and [ConsoleKeys] as text and back (config.c, first part).
use crate::host_keys::keynames::{self, Bindings, KEY_MOUSE_BASE, KEY_MOUSE_COUNT};
use alloc::vec::Vec;

/// The game's fixed key map (docs/sum-exe/controls.md): the code the game reacts to, and what it does.
pub static ACTIONS: [(i32, &str); 35] = [
    (0x01, "Menu"),
    (0x02, "Quick slot 1"), (0x03, "Quick slot 2"), (0x04, "Quick slot 3"),
    (0x05, "Quick slot 4"), (0x06, "Quick slot 5"), (0x07, "Quick slot 6"),
    (0x0f, "Next party member (Shift: previous)"),
    (0x17, "Inventory"), (0x13, "Status"), (0x1f, "Skills"), (0x2e, "Spells"),
    (0x32, "Map"), (0x2d, "Interact with nearest"), (0x39, "Pause"), (0x3b, "Help"),
    (0x3f, "Select party member 1"), (0x40, "Select party member 2"), (0x41, "Select party member 3"),
    (0x42, "Select party member 4"), (0x43, "Select party member 5"),
    (0x58, "Camera mode"),
    (0xcb, "Turn camera left"), (0xcd, "Turn camera right"), (0xc8, "Tilt camera up"), (0xd0, "Tilt camera down"),
    (0x23, "H key action"), (0x3c, "Options"),
    // Chain attacks: the game looks whether these keys are held; a key bound here acts as that modifier everywhere (Shift+Tab, Ctrl+click).
    (0x2a, "Chain attack slot 1 (hold; also Shift)"),
    (0x1d, "Chain attack slot 2 (hold; also Ctrl)"),
    (0x38, "Chain attack slot 3 (hold; also Alt)"),
    (0x3a, "Chain attack slot 0 (hold)"),
    (0x100, "Left click (move / attack)"),
    (0x101, "Right click (chain attack)"),
    (0x102, "Middle click (interact)"),
];

pub const MAX_CONSOLE_KEYS: usize = 64;
/// Longest command: the game keeps 96 bytes with the closing NUL.
pub const COMMAND_ROOM: usize = 96;

pub struct ConsoleKey {
    pub key: Vec<u8>,
    pub command: Vec<u8>,
}

pub fn key_name(code: i32) -> Vec<u8> {
    let mut b = [0u8; 8];
    keynames::key_name_of(code, &mut b).to_vec()
}

/// The code of a key name (-1: none).
pub fn key_code(name: &[u8]) -> i32 {
    unsafe { keynames::key_parse(super::ini::z(name).as_ptr()) }
}

pub fn is_none(name: &[u8]) -> bool {
    name.is_empty() || keynames::ieq(name, b"none")
}

/// Every key and mouse button that can be bound.
fn physical() -> impl Iterator<Item = i32> {
    (0..256).chain(KEY_MOUSE_BASE..KEY_MOUSE_BASE + KEY_MOUSE_COUNT as i32)
}

/// What a key or mouse button does now (a game key or button code), -1 for nothing.
pub fn target(b: &Bindings, code: i32) -> i32 {
    if code >= KEY_MOUSE_BASE {
        let t = b.mouse_to[(code - KEY_MOUSE_BASE) as usize] as i32;
        return if t >= 0 { t } else if code < KEY_MOUSE_BASE + 3 { code } else { -1 };
    }
    let m = b.key_mouse[code as usize] as i32;
    if m >= 0 { KEY_MOUSE_BASE + m } else { b.map[code as usize] as i32 }
}

/// The other keys and buttons that do a game action.
pub fn extra_keys(b: &Bindings, game_key: i32) -> Vec<i32> {
    physical().filter(|&i| i != game_key && target(b, i) == game_key).collect()
}

pub fn unbind(b: &mut Bindings, code: i32) {
    if code >= KEY_MOUSE_BASE {
        b.mouse_to[(code - KEY_MOUSE_BASE) as usize] = -1;
    } else {
        b.map[code as usize] = code as u8;
        b.key_mouse[code as usize] = -1;
    }
}

pub fn action_of(code: i32) -> Option<&'static str> {
    ACTIONS.iter().find(|a| a.0 == code).map(|a| a.1)
}

pub fn parse_bindings(section: &[u8], b: &mut Bindings) {
    unsafe { keynames::key_parse_section(section.as_ptr(), b, None) };
}

/// [KeyBindings]' lines. The first is config.c's, so that both programs write the same file.
pub fn bindings_text(b: &Bindings) -> Vec<u8> {
    let mut v = b"; PhysicalKey=GameKey, written by SummonerFixConfig\0".to_vec();
    for i in physical() {
        let bound = if i < KEY_MOUSE_BASE { b.key_mouse[i as usize] >= 0 || b.map[i as usize] as i32 != i } else { b.mouse_to[(i - KEY_MOUSE_BASE) as usize] >= 0 };
        if bound {
            line(&mut v, &key_name(i), &key_name(target(b, i)));
        }
    }
    v
}

fn line(v: &mut Vec<u8>, a: &[u8], b: &[u8]) {
    v.extend_from_slice(a);
    v.push(b'=');
    v.extend_from_slice(b);
    v.push(0);
}

pub fn parse_console(section: &[u8]) -> Vec<ConsoleKey> {
    let mut out = Vec::new();
    for l in section.split(|&c| c == 0).take_while(|l| !l.is_empty()) {
        let Some(eq) = l.iter().position(|&c| c == b'=') else { continue };
        if l[0] == b';' || eq == 0 || eq >= 32 || eq + 1 == l.len() || out.len() >= MAX_CONSOLE_KEYS {
            continue;
        }
        let command = &l[eq + 1..];
        out.push(ConsoleKey { key: l[..eq].to_vec(), command: command[..command.len().min(COMMAND_ROOM - 1)].to_vec() });
    }
    out
}

/// [ConsoleKeys]' lines (the first is config.c's).
pub fn console_text(list: &[ConsoleKey]) -> Vec<u8> {
    let mut v = b"; Key=command, written by SummonerFixConfig (commands: docs/sum-exe/console.md)\0".to_vec();
    for c in list {
        line(&mut v, &c.key, &c.command);
    }
    v
}

fn index_of(list: &[ConsoleKey], key: &[u8]) -> Option<usize> {
    list.iter().position(|c| keynames::ieq(&c.key, key))
}

/// `key` runs `command`: the command of a key that has one is replaced. False when the list is full.
pub fn console_add(list: &mut Vec<ConsoleKey>, key: &[u8], command: &[u8]) -> bool {
    match index_of(list, key) {
        Some(i) => list[i].command = command.to_vec(),
        None if list.len() < MAX_CONSOLE_KEYS => list.push(ConsoleKey { key: key.to_vec(), command: command.to_vec() }),
        None => return false,
    }
    true
}

/// Row `i` gets another key. If that key ran another command, that command loses it (the last row takes the free place, as in config.c).
pub fn console_rekey(list: &mut Vec<ConsoleKey>, mut i: usize, key: &[u8]) {
    if let Some(other) = index_of(list, key).filter(|&o| o != i) {
        list.swap_remove(other);
        if i == list.len() {
            i = other;
        }
    }
    list[i].key = key.to_vec();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(v: &[u8]) -> String {
        String::from_utf8_lossy(v).replace('\0', "|")
    }

    #[test]
    fn bindings_there_and_back() {
        let mut b = Bindings::ZERO;
        parse_bindings(b"; note\0E=I\0F13=I\0Mouse4=Tab\0MouseLeft=MouseRight\0Q=MouseLeft\0 0x5b = 0x17\0Mouse5=Mouse4\0\0\0", &mut b);
        assert_eq!(text(&bindings_text(&b)), "; PhysicalKey=GameKey, written by SummonerFixConfig|Q=MouseLeft|E=I|0x5B=I|MouseLeft=MouseRight|Mouse4=Tab|");
        assert_eq!(extra_keys(&b, 0x17), [0x12, 0x5b]);
        assert_eq!((target(&b, 0x10), target(&b, 0x100), target(&b, 0x104), target(&b, 0x102)), (0x100, 0x101, -1, 0x102));
        for i in [0x10, 0x12, 0x5b, 0x100, 0x103] {
            unbind(&mut b, i);
        }
        assert_eq!(text(&bindings_text(&b)), "; PhysicalKey=GameKey, written by SummonerFixConfig|");
    }

    #[test]
    fn console_keys() {
        let mut l = parse_console(b"; x\0F2=add_gold 1000\0=a\0F3=\0noequals\0F4=a=b\0\0\0");
        assert_eq!(text(&console_text(&l)), "; Key=command, written by SummonerFixConfig (commands: docs/sum-exe/console.md)|F2=add_gold 1000|F4=a=b|");
        assert!(console_add(&mut l, b"F6", b"c") && console_add(&mut l, b"f2", b"d"));
        let keys = |l: &[ConsoleKey]| l.iter().map(|c| format!("{}={}", text(&c.key), text(&c.command))).collect::<Vec<_>>().join(" ");
        assert_eq!(keys(&l), "F2=d F4=a=b F6=c");
        console_rekey(&mut l, 2, b"F2"); // F2's command goes; the row itself moves into its place
        assert_eq!(keys(&l), "F2=c F4=a=b");
        console_rekey(&mut l, 0, b"F9");
        assert_eq!(keys(&l), "F9=c F4=a=b");
        while l.len() < MAX_CONSOLE_KEYS {
            let k = format!("k{}", l.len());
            assert!(console_add(&mut l, k.as_bytes(), b"x"));
        }
        assert!(!console_add(&mut l, b"new", b"x") && console_add(&mut l, b"F4", b"y"));
    }

    #[test]
    fn names() {
        // config.c cuts a hotkey's name to 7 letters ("PageDow", which no program reads); here it is whole.
        assert_eq!((key_name(0xd1), key_name(0x5b), key_code(b"pagedown"), key_code(b"PageDow")), (b"PageDown".to_vec(), b"0x5B".to_vec(), 0xd1, -1));
        assert!(is_none(b"") && is_none(b"None") && !is_none(b"F1"));
    }
}
