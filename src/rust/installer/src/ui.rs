//! The windows: Windows' own task dialogs, one after the other.
use crate::{check::{self, Found, ORIGINAL}, find, win::{self, wide}, work::{self, Progress, State}};
use std::{os::windows::ffi::OsStringExt, path::{Path, PathBuf}, process::Command, ptr::null, sync::{atomic::{AtomicBool, Ordering::*}, Mutex}};
use windows_sys::{core::HRESULT, Win32::{Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::{Controls::{Dialogs::*, *}, WindowsAndMessaging::*}}};

const TITLE: &str = "Summoner setup";
const CANCEL: i32 = 2;

struct Ask<'a> {
    head: &'a str,
    text: &'a str,
    /// Large buttons: the id and the text, a second line after \n.
    links: Vec<(i32, String)>,
    /// The tick box and whether it is ticked.
    tick: Option<(&'a str, bool)>,
    icon: windows_sys::core::PCWSTR,
    close: bool,
}

/// The button's id (CANCEL for closing the window) and the tick.
fn ask(a: Ask) -> (i32, bool) {
    let (title, head, text) = (wide(TITLE), wide(a.head), wide(a.text));
    let tick = a.tick.map(|t| wide(t.0));
    let names: Vec<Vec<u16>> = a.links.iter().map(|l| wide(&l.1)).collect();
    let buttons: Vec<TASKDIALOG_BUTTON> = a.links.iter().zip(&names).map(|(l, n)| TASKDIALOG_BUTTON { nButtonID: l.0, pszButtonText: n.as_ptr() }).collect();
    unsafe {
        let mut c: TASKDIALOGCONFIG = core::mem::zeroed();
        c.cbSize = core::mem::size_of::<TASKDIALOGCONFIG>() as u32;
        c.hInstance = GetModuleHandleW(null());
        c.dwFlags = TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT;
        if !buttons.is_empty() {
            c.dwFlags |= TDF_USE_COMMAND_LINKS;
        }
        if a.tick.is_some_and(|t| t.1) {
            c.dwFlags |= TDF_VERIFICATION_FLAG_CHECKED;
        }
        c.dwCommonButtons = if a.close { TDCBF_CLOSE_BUTTON } else { TDCBF_CANCEL_BUTTON };
        c.pszWindowTitle = title.as_ptr();
        c.Anonymous1.pszMainIcon = a.icon;
        c.pszMainInstruction = head.as_ptr();
        c.pszContent = text.as_ptr();
        c.cButtons = buttons.len() as u32;
        c.pButtons = buttons.as_ptr();
        c.pszVerificationText = tick.as_ref().map_or(null(), |t| t.as_ptr());
        let (mut id, mut on) = (CANCEL, 0);
        if TaskDialogIndirect(&c, &mut id, core::ptr::null_mut(), &mut on) != S_OK {
            return (CANCEL, false);
        }
        // IDCLOSE and the window's X both end the program.
        (if id == IDCLOSE { CANCEL } else { id }, on != 0)
    }
}

fn say(head: &str, text: &str, icon: windows_sys::core::PCWSTR) {
    ask(Ask { head, text, links: vec![], tick: None, icon, close: true });
}

/// Windows' dialog for a file; the folder of the chosen Sum.exe.
fn choose() -> Option<PathBuf> {
    let (title, filter) = (wide("Where is your copy of Summoner? Choose its file Sum.exe"), wide(format!("{ORIGINAL}\0{ORIGINAL}\0")));
    let mut b = vec![0u16; 32768];
    unsafe {
        let mut o: OPENFILENAMEW = core::mem::zeroed();
        o.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
        o.lpstrFilter = filter.as_ptr();
        o.lpstrFile = b.as_mut_ptr();
        o.nMaxFile = b.len() as u32;
        o.lpstrTitle = title.as_ptr();
        o.Flags = OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_EXPLORER;
        if GetOpenFileNameW(&mut o) == 0 {
            return None;
        }
    }
    let n = b.iter().position(|&c| c == 0)?;
    PathBuf::from(std::ffi::OsString::from_wide(&b[..n])).parent().map(Path::to_path_buf)
}

// ---- the window while the work runs --------------------------------------------------------------------------------------------------

struct Job {
    progress: Progress,
    ended: AtomicBool,
    result: Mutex<Option<Result<work::Done, String>>>,
}

unsafe extern "system" fn tick(h: HWND, msg: u32, w: WPARAM, _: LPARAM, data: isize) -> HRESULT {
    let (job, msg) = (&*(data as *const Job), msg as TASKDIALOG_NOTIFICATIONS);
    if msg == TDN_TIMER {
        if job.ended.load(Acquire) {
            SendMessageW(h, TDM_CLICK_BUTTON as u32, CANCEL as usize, 0);
        } else {
            let (d, a) = (job.progress.done.load(Relaxed), job.progress.all.load(Relaxed));
            if a > 0 {
                SendMessageW(h, TDM_SET_PROGRESS_BAR_POS as u32, (d * 100 / a) as usize, 0);
            }
        }
    } else if msg == TDN_BUTTON_CLICKED && w == CANCEL as usize && !job.ended.load(Acquire) {
        job.progress.stop.store(true, Relaxed);
        return S_FALSE; // it closes when the work has stopped
    }
    S_OK
}

fn install(from: &Found, to: Option<&Path>, shortcut: bool) -> Result<work::Done, String> {
    let job = Job { progress: Progress::default(), ended: AtomicBool::new(false), result: Mutex::new(None) };
    let desktop = if shortcut { win::desktop() } else { None };
    std::thread::scope(|s| {
        s.spawn(|| {
            let r = work::install(from, to, desktop.as_deref(), &job.progress);
            *job.result.lock().unwrap() = Some(r);
            job.ended.store(true, Release);
        });
        let (title, head, text) = (wide(TITLE), wide(if to.is_some() { "Copying the game ..." } else { "Installing ..." }), wide(format!("{}", to.unwrap_or(&from.dir).display())));
        unsafe {
            let mut c: TASKDIALOGCONFIG = core::mem::zeroed();
            c.cbSize = core::mem::size_of::<TASKDIALOGCONFIG>() as u32;
            c.hInstance = GetModuleHandleW(null());
            c.dwFlags = TDF_SHOW_PROGRESS_BAR | TDF_CALLBACK_TIMER | TDF_SIZE_TO_CONTENT;
            c.dwCommonButtons = TDCBF_CANCEL_BUTTON;
            c.pszWindowTitle = title.as_ptr();
            c.pszMainInstruction = head.as_ptr();
            c.pszContent = text.as_ptr();
            c.pfCallback = Some(tick);
            c.lpCallbackData = &job as *const Job as isize;
            TaskDialogIndirect(&c, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
        }
    });
    job.result.into_inner().unwrap().unwrap_or_else(|| Err("The work ended without a result.".into()))
}

// ---- the way through -------------------------------------------------------------------------------------------------------------------

/// The player's copy: the one found, or chosen among several, or pointed at.
fn pick(mut list: Vec<PathBuf>) -> Option<Found> {
    const OTHER: i32 = 100;
    loop {
        let dir = match list.len() {
            1 => list.remove(0),
            n => {
                let mut links: Vec<_> = list.iter().enumerate().map(|(i, p)| (200 + i as i32, p.display().to_string())).collect();
                links.push((OTHER, if n == 0 { "Show me where it is\nChoose the file Sum.exe in the folder of your copy." } else { "Another folder" }.into()));
                let (head, text) = if n == 0 {
                    ("Where is your copy of Summoner?", "No copy was found on this computer. The new game needs the levels, pictures and sounds of your own copy of Summoner for PC. If you do not have it: it is still sold in digital stores.")
                } else {
                    ("Which copy of Summoner?", "Several were found.")
                };
                match ask(Ask { head, text, links, tick: None, icon: null(), close: false }).0 {
                    OTHER => match choose() {
                        Some(d) => d,
                        None => continue,
                    },
                    i if i >= 200 => list[i as usize - 200].clone(),
                    _ => return None,
                }
            }
        };
        match check::look(&dir) {
            Ok(f) => return Some(f),
            Err(e) => {
                say("This copy cannot be used", &e, TD_WARNING_ICON);
                list.retain(|p| *p != dir);
                // One left would be taken without a question: show the list, which then asks.
                if list.len() == 1 {
                    list.clear();
                }
            }
        }
    }
}

pub fn run() {
    const BESIDE: i32 = 101;
    const SEPARATE: i32 = 102;
    const OTHER: i32 = 103;
    const REMOVE: i32 = 104;
    const PLAY: i32 = 105;
    let Some(mut from) = pick(find::copies()) else { return };
    loop {
        let (state, writable, own) = (work::state(&from.dir), work::writable(&from.dir), work::own_folder());
        let mut links = Vec::new();
        if writable {
            links.push((BESIDE, match state {
                State::Absent => "Install\nAdds the new game to this folder. The original game stays as it is, and your saves work in both.",
                State::Older => "Update\nReplaces the new game in this folder by the version in this setup program.",
                State::Same => "Install again\nThis version is there already.",
            }.to_string()));
        }
        // Not offered for a folder that is such a copy itself, nor when that place is taken.
        if let Some(o) = own.as_ref().filter(|o| **o != from.dir && (!check::looks_like(o) || work::unfinished(o)) && state == State::Absent) {
            links.push((SEPARATE, format!("Make a separate copy\nCopies the game ({}) to {} and adds the new game there.", work::size(work::needed(&from.dir).iter().map(|x| x.0).sum()), o.display())));
        }
        if state != State::Absent {
            links.push((REMOVE, if work::separate(&from.dir) { "Remove this copy\nYour saves in it stay. The original game is somewhere else and is not touched." } else { "Remove the new game\nThe original game and your saves stay." }.into()));
        }
        links.push((OTHER, "Use another copy of Summoner".into()));
        let mut text = format!("Your copy of Summoner:\n{}", from.dir.display());
        if !writable {
            text += "\n\nWindows does not let programs write to this folder, and the game keeps its saves and settings beside it. So it needs a copy in a folder of its own.";
        }
        if !from.tested {
            text += "\n\nThis is another version or language than the one the new game was tested with. It should work, but nobody has tried it.";
        }
        text += &format!("\n\nThis setup: version {}. A fan project, not made or supported by THQ Nordic or Volition.", env!("SETUP_VERSION"));
        let (id, link) = ask(Ask { head: "Summoner for today's computers", text: &text, links, tick: Some(("Put a shortcut on the desktop", state == State::Absent)), icon: null(), close: false });
        let to = match id {
            BESIDE => None,
            SEPARATE => own,
            REMOVE => {
                match work::remove(&from.dir) {
                    Ok(t) => say("Removed", &t, TD_INFORMATION_ICON),
                    Err(e) => say("It could not be removed", &e, TD_ERROR_ICON),
                }
                return;
            }
            OTHER => {
                match choose().map(|d| check::look(&d)) {
                    Some(Ok(f)) => from = f,
                    Some(Err(e)) => say("This copy cannot be used", &e, TD_WARNING_ICON),
                    None => {}
                }
                continue;
            }
            _ => return,
        };
        match install(&from, to.as_deref(), link) {
            Ok(d) => {
                let note = d.note.map_or(String::new(), |n| format!("\n\n{n}"));
                let text = format!("{}\n\nIn the game, F10 opens the settings. To remove the new game, start this setup again.{note}", d.exe.display());
                let links = vec![(PLAY, "Play now".to_string())];
                if ask(Ask { head: "Summoner is ready", text: &text, links, tick: None, icon: TD_INFORMATION_ICON, close: true }).0 == PLAY {
                    if let Err(e) = Command::new(&d.exe).current_dir(d.exe.parent().unwrap()).spawn() {
                        say("The game did not start", &format!("{e}\n\nWindows may have stopped it, because the program is not signed."), TD_WARNING_ICON);
                    }
                }
            }
            Err(e) if e == work::STOPPED => say("Nothing was installed", &e, TD_INFORMATION_ICON),
            Err(e) => say("It was not installed", &e, TD_ERROR_ICON),
        }
        return;
    }
}
