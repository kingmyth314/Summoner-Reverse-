//! STAND-IN (round 19, agent "pages"): the agent "live" writes this file; the merge takes theirs. Nothing can change while the game runs here, so
//! every display setting goes the way of the restart. `[Debug] LiveStub=1` (tests of the pages): the settings the real one takes are taken and
//! only noted in the log.
use alloc::string::String;

#[cfg(not(test))]
unsafe fn on() -> bool {
    crate::features::config::ini_int(c"Debug".as_ptr(), c"LiveStub".as_ptr(), 0) != 0
}
#[cfg(test)]
unsafe fn on() -> bool {
    false
}

pub unsafe fn can_apply(key: &str) -> bool {
    on() && ["Display.Mode", "Display.WindowWidth", "Display.WindowHeight", "Experimental.VSync", "Experimental.FrameRateCap", "Display.FieldOfView",
             "Display.RenderScale", "Display.FsrSharpness"].contains(&key)
}

pub unsafe fn apply(changes: &[(&str, &str)]) -> Result<(), String> {
    for c in changes {
        super::game_page::log(&alloc::format!("live stand-in: {}={}", c.0, c.1));
    }
    Ok(())
}
