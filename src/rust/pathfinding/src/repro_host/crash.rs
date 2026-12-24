//! `[Debug] PlantCrash=<frame>` (modern/repro.cpp; src/rust/notes/main_loop.md): at that frame of a repeatable run the frame hook
//! writes through a null pointer, so the crash handler writes errorlog.txt. Chained in front of whichever frame hook the harness
//! set. RustHarness 0 and 2: the C++ (a crash happens once); 1: this.
use super::api;
use core::cell::UnsafeCell;
use core::ffi::c_int;

type Hook = Option<unsafe extern "C" fn(c_int)>;
extern "C" {
    static exp_repro_virtual: c_int;
    static mut exp_repro_tick_hook: Hook;
}
struct Chain(UnsafeCell<(c_int, Hook)>);
unsafe impl Sync for Chain {} // the game thread's
static CHAIN: Chain = Chain(UnsafeCell::new((0, None)));

unsafe extern "C" fn plant_crash_tick(frame: c_int) {
    let (at, prev) = *CHAIN.0.get();
    if let Some(f) = prev {
        f(frame);
    }
    if exp_repro_virtual != 0 && frame == at {
        let mut l = api::Text::<80>::new();
        l.s(b"repro: PlantCrash at frame ").d(frame as i64).s(b" (a null write)");
        api::log(l.as_ptr());
        // the write itself: a null pointer is undefined behaviour for ptr::write
        core::arch::asm!("mov dword ptr [{p}], 0x50c4a54", p = in(reg) 0usize);
    }
}

#[export_name = "_Z23modern_plant_crash_initv"]
pub unsafe extern "C" fn modern_plant_crash_init() {
    #[cfg(not(feature = "retired_harness"))]
    if super::side() != super::RUST {
        extern "C" {
            #[link_name = "_Z27cpp_modern_plant_crash_initv"]
            fn cpp_modern_plant_crash_init();
        }
        return cpp_modern_plant_crash_init();
    }
    if api::host() == 0 {
        return;
    }
    let at = api::ini_int(c"Debug".as_ptr(), c"PlantCrash".as_ptr(), 0);
    if at <= 0 {
        return;
    }
    *CHAIN.0.get() = (at, exp_repro_tick_hook);
    exp_repro_tick_hook = Some(plant_crash_tick);
    let mut l = api::Text::<96>::new();
    l.s(b"repro: PlantCrash=").d(at as i64).s(b" (only while FixedFrameTime is on)");
    api::log(l.as_ptr());
}
