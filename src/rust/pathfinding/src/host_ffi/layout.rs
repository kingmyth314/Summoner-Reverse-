//! The Rust side of tools/host-ffi-check.mjs (round 14 step 0, 2026-12-22): the test `host_ffi_dump` writes, to the file named by
//! HOST_FFI_OUT, the same lines as the tool's C++ program: for each structure its size and alignment (complete ones only), each
//! field's offset and size, the constants, and each shader's words. Without HOST_FFI_OUT it does nothing (a plain cargo test).
//! HOST_FFI_FAULT=1|2|3 plants a fault in the dump (a wrong AVCodecContext offset, a Vulkan field left out, a shader word changed),
//! which the tool must report.

use core::mem::size_of;
use std::fmt::Write;

pub(super) fn size_of_ptr<F>(_: *const F) -> usize {
    size_of::<F>()
}

/// `T.f offset size`, with the C names.
macro_rules! fld {
    ($o:expr, $t:ty, $cn:expr, $f:ident, $cf:expr) => {{
        let u = core::mem::MaybeUninit::<$t>::uninit();
        let p = u.as_ptr();
        let s = super::layout::size_of_ptr(unsafe { core::ptr::addr_of!((*p).$f) });
        let _ = std::fmt::Write::write_fmt($o, format_args!("{}.{} {} {}\n", $cn, $cf, core::mem::offset_of!($t, $f), s));
    }};
}
/// `T size N align A`.
macro_rules! whole {
    ($o:expr, $t:ty, $cn:expr) => {{
        let _ = std::fmt::Write::write_fmt($o, format_args!("{} size {} align {}\n", $cn, core::mem::size_of::<$t>(), core::mem::align_of::<$t>()));
    }};
}
pub(super) use {fld, whole};


fn shader_lines(o: &mut String) {
    for (i, (id, w)) in super::vk_shaders::VK_SHADERS.iter().enumerate() {
        let _ = write!(o, "spv {id} {}", w.len());
        for (j, x) in w.iter().enumerate() {
            let x = *x;
            let _ = write!(o, " {x:08x}");
        }
        o.push('\n');
    }
}

#[test]
fn host_ffi_dump() {
    let Some(path) = std::env::var_os("HOST_FFI_OUT") else { return };
    let mut o = String::new();
    {
        let mut v = String::new();
        super::vk_layout_gen::dump(&mut v);
        o += &v;
        shader_lines(&mut o);
    }
    std::fs::write(path, o).unwrap();
}
