use super::*;

const PLAY: Now = Now { combat: false, battle: false };
const FIGHT: Now = Now { combat: true, battle: false };
const BATTLE: Now = Now { combat: true, battle: true };
const GOLEM: Who = Who { kind: 5, team: 3, hp: 50.0, max: 50, gone: false, invisible: false, alpha: 255, sneaks: false, mount: false };

/// Letters 10 wide.
fn ten(s: &[u8]) -> i32 {
    s.len() as i32 * 10
}

#[test]
fn the_words_of_the_file() {
    for (s, b) in [("", Bars::Original), ("Original", Bars::Original), ("hurt", Bars::Hurt), (" ALL ", Bars::All), ("1", Bars::Original)] {
        assert_eq!(Bars::parse(s.as_bytes()), b, "{s}");
    }
}

#[test]
fn who_has_a_bar() {
    let hero = Who { kind: 7, team: 0, ..GOLEM };
    let friend = Who { kind: 5, team: 0, ..GOLEM };
    let hurt = |w: Who| Who { hp: 49.0, ..w };
    // (character, situation, with Hurt, with All)
    for (w, now, h, a) in [
        (GOLEM, PLAY, false, true),
        (hurt(GOLEM), PLAY, true, true),
        (hero, PLAY, false, true),
        (hurt(hero), PLAY, true, true),
        // friends only in a battle; townspeople and neutrals never
        (hurt(friend), FIGHT, false, false),
        (friend, BATTLE, false, true),
        (hurt(friend), BATTLE, true, true),
        (hurt(Who { kind: 4, team: 1, ..GOLEM }), BATTLE, false, false),
        (hurt(Who { team: 1, ..GOLEM }), FIGHT, false, false),
        // nobody the player may not notice
        (hurt(Who { gone: true, ..GOLEM }), FIGHT, false, false),
        (hurt(Who { invisible: true, ..GOLEM }), FIGHT, false, false),
        (hurt(Who { sneaks: true, ..GOLEM }), FIGHT, false, false),
        (hurt(Who { alpha: 100, ..GOLEM }), FIGHT, false, false),
        (hurt(Who { mount: true, ..GOLEM }), FIGHT, false, false),
        (Who { hp: 0.0, ..GOLEM }, FIGHT, false, false),
        // the own party always knows where it is
        (hurt(Who { invisible: true, sneaks: true, alpha: 60, ..hero }), FIGHT, true, true),
        (hurt(Who { gone: true, ..hero }), FIGHT, false, false),
        // a boss only from its fight on
        (Who { kind: 9, ..GOLEM }, PLAY, false, false),
        (Who { kind: 9, ..GOLEM }, FIGHT, false, true),
        (hurt(Who { kind: 9, ..GOLEM }), PLAY, true, true),
    ] {
        assert!(!has_bar(Bars::Original, &w, now));
        assert_eq!((has_bar(Bars::Hurt, &w, now), has_bar(Bars::All, &w, now)), (h, a), "{w:?} {now:?}");
    }
    assert!(foe(&GOLEM) && !foe(&hero) && !foe(&friend) && !foe(&Who { team: 1, ..GOLEM }));
}

#[test]
fn a_bar_is_empty_only_when_dead_and_full_only_when_unhurt() {
    for (hp, max, n) in [(0.0, 100, 0), (-3.0, 100, 0), (0.5, 1000, 1), (50.0, 100, 16), (99.9, 100, 31), (100.0, 100, 32), (120.0, 100, 32), (5.0, 0, 0), (f32::NAN, 9, 0)] {
        assert_eq!(filled(hp, max, 32), n, "{hp} of {max}");
    }
}

#[test]
fn times() {
    for (ms, t) in [(1, " 1 s"), (1000, " 1 s"), (1001, " 2 s"), (59_000, " 59 s"), (59_001, " 1:00"), (125_000, " 2:05")] {
        assert_eq!(time_left(Some(ms)), t);
    }
    assert_eq!(time_left(None), "");
    assert_eq!(plain(b"+Poison"), b"Poison");
    assert_eq!(plain(b"Gift"), b"Gift");
}

#[test]
fn effects_stay_in_their_lines() {
    let v = |a: &[&str]| -> Vec<Vec<u8>> { a.iter().map(|s| s.as_bytes().to_vec()).collect() };
    assert_eq!(flow(&v(&["Poison 8 s", "Slow 12 s", "Blind 3 s"]), 220, 3, &ten), v(&["Poison 8 s, Slow 12 s", "Blind 3 s"]));
    assert_eq!(flow(&v(&["Poison 8 s", "Slow 12 s", "Blind 3 s"]), 220, 1, &ten), v(&["Poison 8 s, ..."]));
    assert_eq!(flow(&v(&["Poison 8 s", "Slow 12 s"]), 150, 1, &ten), v(&["Poison 8 s, ..."]));
    assert_eq!(flow(&v(&["Poison 12 s", "Slow 12 s"]), 120, 1, &ten), v(&["Poison..."]));
    assert!(flow(&v(&["Poison 8 s"]), 220, 0, &ten).is_empty());
    assert_eq!(cut(b"Medevan Knight", 100, &ten), b"Medevan...");
    let many = v(&["Paralyze 1:20", "Cripple 45 s", "Blind", "Curse 9 s", "In a blizzard", "Slow 2:00", "Sleep 7 s"]);
    for room in 40..400 {
        for most in 1..6 {
            let l = flow(&many, room, most, &ten);
            assert!(l.len() <= most && l.iter().all(|s| ten(s) <= room), "{room} {most} {l:?}");
        }
    }
}

/// The box between the message line and the chain message, inside its half of the screen, at every size it can have.
#[test]
fn the_box_has_room() {
    // screen, the font's height at 100 %, the message's line, the chain message's line; the last three are play's space (play_space.rs)
    for (sw, sh, f, my, cy) in [(640, 480, 15, 10, 163), (800, 600, 19, 13, 204), (1024, 768, 24, 16, 261), (1366, 768, 24, 16, 261), (1820, 768, 24, 16, 261), (1028, 578, 24, 16, 261), (1024, 640, 24, 16, 261),
                                (1213, 512, 24, 16, 261)] {
        for percent in [100, 125, 150] {
            let f = f * percent / 100;
            let l = look(sw, f);
            let message = f * if percent > 100 { 2 } else { 1 };
            let y = top(my, message, sh);
            assert!(y >= my + message);
            let n = l.lines(y, cy - 4);
            assert!(n >= 3, "{sw}x{sh} {percent}: {n} lines");
            let h = l.height(n);
            assert!(y + h < cy);
            let third = (sh - 120) / 3;
            let free = side(sw, &l, y, h, third, &[[false; 3]; 2]).unwrap();
            assert!(free > 0 && free + l.w <= sw / 2);
            // somebody speaks up there: the other half; in both: no box
            let right = side(sw, &l, y, h, third, &[[true, false, false], [false; 3]]).unwrap();
            assert!(right >= sw / 2 && right + l.w < sw);
            assert_eq!(side(sw, &l, y, h, third, &[[true, false, false]; 2]), None);
            // speech far below does not matter
            assert_eq!(side(sw, &l, y, l.height(1), third, &[[false, false, true]; 2]), Some(free));
        }
    }
}
