//! modern/gamma.cpp in Rust: [Display] Brightness (the OpenGL 2.0 shader pass, the monitor's gamma ramp) and the fast-mode
//! badge, drawn from modern_swap_buffers (display.rs); and the Vulkan back end's choice (modern_brightness_pass_gamma).
use super::cfmt::Buf;
use super::host::{self, log};
use super::pure;
use super::sys::*;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

type ActiveTextureFn = unsafe extern "system" fn(u32);
type UseProgramFn = unsafe extern "system" fn(u32);
type CreateShaderFn = unsafe extern "system" fn(u32) -> u32;
type ShaderSourceFn = unsafe extern "system" fn(u32, i32, *const *const c_char, *const i32);
type CompileShaderFn = unsafe extern "system" fn(u32);
type GetShaderivFn = unsafe extern "system" fn(u32, u32, *mut i32);
type CreateProgramFn = unsafe extern "system" fn() -> u32;
type AttachShaderFn = unsafe extern "system" fn(u32, u32);
type LinkProgramFn = unsafe extern "system" fn(u32);
type GetProgramivFn = unsafe extern "system" fn(u32, u32, *mut i32);
type GetUniformLocationFn = unsafe extern "system" fn(u32, *const c_char) -> i32;
type Uniform1fFn = unsafe extern "system" fn(i32, f32);
type Uniform1iFn = unsafe extern "system" fn(i32, i32);

/// The OpenGL 2.0 functions, through wglGetProcAddress (gamma.cpp's `gl2`, the same order).
#[repr(C)]
struct Gl2 {
    active_texture: *mut c_void,
    use_program: *mut c_void,
    create_shader: *mut c_void,
    shader_source: *mut c_void,
    compile_shader: *mut c_void,
    get_shaderiv: *mut c_void,
    create_program: *mut c_void,
    attach_shader: *mut c_void,
    link_program: *mut c_void,
    get_programiv: *mut c_void,
    get_uniform_location: *mut c_void,
    uniform1f: *mut c_void,
    uniform1i: *mut c_void,
}
static mut GL2: Gl2 = Gl2 {
    active_texture: null_mut(),
    use_program: null_mut(),
    create_shader: null_mut(),
    shader_source: null_mut(),
    compile_shader: null_mut(),
    get_shaderiv: null_mut(),
    create_program: null_mut(),
    attach_shader: null_mut(),
    link_program: null_mut(),
    get_programiv: null_mut(),
    get_uniform_location: null_mut(),
    uniform1f: null_mut(),
    uniform1i: null_mut(),
};
macro_rules! gl2 {
    ($f:ident, $t:ty) => {
        core::mem::transmute::<*mut c_void, $t>((*addr_of!(GL2)).$f)
    };
}

const MODE_AUTO: i32 = 0;
const MODE_SHADER: i32 = 1;
const MODE_RAMP: i32 = 2;
const MODE_OFF: i32 = 3;
static mut BRIGHT_MODE: i32 = -1;
/// 0 not tried, 1 ready, -1 unavailable.
static mut SHADER_STATE: i32 = 0;
static mut SHADER_PROG: u32 = 0;
static mut SHADER_TEX: u32 = 0;
static mut TEX_W: i32 = 0;
static mut TEX_H: i32 = 0;
static mut LOC_TEX: i32 = 0;
static mut LOC_EXP: i32 = 0;

static mut RAMP_SAVED: bool = false;
static mut RAMP_ACTIVE: bool = false;
static mut SAVED_RAMP: [[u16; 256]; 3] = [[0; 256]; 3];
static mut RAMP_GAMMA: f32 = 0.0;
static mut RAMP: [[u16; 256]; 3] = [[0; 256]; 3];
static mut RAMP_LOGGED: bool = false;

static FRAGMENT_SRC: &[u8] = b"uniform sampler2D tex;\nuniform float e;\nvoid main() {\n    vec3 c = texture2D(tex, gl_TexCoord[0].xy).rgb;\n    gl_FragColor = vec4(pow(c, vec3(e)), 1.0);\n}\n\0";

fn log_lit(s: &[u8]) {
    let mut b: Buf<2048> = Buf::new();
    b.s(s);
    log(&b);
}

unsafe fn shader_init() -> bool {
    let gpa = GetProcAddress(GetModuleHandleA(cs!("opengl32.dll")), cs!("wglGetProcAddress"));
    if gpa.is_null() {
        return false;
    }
    let gpa: unsafe extern "system" fn(*const c_char) -> *mut c_void = core::mem::transmute(gpa);
    let g = &mut *addr_of_mut!(GL2);
    g.active_texture = gpa(cs!("glActiveTexture"));
    g.use_program = gpa(cs!("glUseProgram"));
    g.create_shader = gpa(cs!("glCreateShader"));
    g.shader_source = gpa(cs!("glShaderSource"));
    g.compile_shader = gpa(cs!("glCompileShader"));
    g.get_shaderiv = gpa(cs!("glGetShaderiv"));
    g.create_program = gpa(cs!("glCreateProgram"));
    g.attach_shader = gpa(cs!("glAttachShader"));
    g.link_program = gpa(cs!("glLinkProgram"));
    g.get_programiv = gpa(cs!("glGetProgramiv"));
    g.get_uniform_location = gpa(cs!("glGetUniformLocation"));
    g.uniform1f = gpa(cs!("glUniform1f"));
    g.uniform1i = gpa(cs!("glUniform1i"));
    let all = [
        g.active_texture, g.use_program, g.create_shader, g.shader_source, g.compile_shader, g.get_shaderiv, g.create_program, g.attach_shader,
        g.link_program, g.get_programiv, g.get_uniform_location, g.uniform1f, g.uniform1i,
    ];
    if all.iter().any(|p| p.is_null()) {
        log_lit(b"brightness: OpenGL 2.0 functions missing, using the monitor gamma ramp");
        return false;
    }
    let fs = gl2!(create_shader, CreateShaderFn)(GL_FRAGMENT_SHADER_);
    let src = FRAGMENT_SRC.as_ptr() as *const c_char;
    gl2!(shader_source, ShaderSourceFn)(fs, 1, &src, null());
    gl2!(compile_shader, CompileShaderFn)(fs);
    let mut ok = 0i32;
    gl2!(get_shaderiv, GetShaderivFn)(fs, GL_COMPILE_STATUS_, &mut ok);
    if ok == 0 {
        log_lit(b"brightness: shader compile failed, using the monitor gamma ramp");
        return false;
    }
    SHADER_PROG = gl2!(create_program, CreateProgramFn)();
    gl2!(attach_shader, AttachShaderFn)(SHADER_PROG, fs);
    gl2!(link_program, LinkProgramFn)(SHADER_PROG);
    gl2!(get_programiv, GetProgramivFn)(SHADER_PROG, GL_LINK_STATUS_, &mut ok);
    if ok == 0 {
        log_lit(b"brightness: shader link failed, using the monitor gamma ramp");
        return false;
    }
    LOC_TEX = gl2!(get_uniform_location, GetUniformLocationFn)(SHADER_PROG, cs!("tex"));
    LOC_EXP = gl2!(get_uniform_location, GetUniformLocationFn)(SHADER_PROG, cs!("e"));
    glGenTextures(1, addr_of_mut!(SHADER_TEX));
    log_lit(b"brightness: OpenGL shader pass ready");
    true
}

unsafe fn shader_pass(cw: i32, ch: i32, gamma: f32) {
    let mut active_unit = GL_TEXTURE0_ as i32;
    let mut bound = 0i32;
    let mut prog = 0i32;
    glGetIntegerv(GL_ACTIVE_TEXTURE_, &mut active_unit);
    glGetIntegerv(GL_CURRENT_PROGRAM_, &mut prog);
    glPushAttrib(GL_ALL_ATTRIB_BITS);
    gl2!(active_texture, ActiveTextureFn)(GL_TEXTURE1_);
    glDisable(GL_TEXTURE_2D);
    gl2!(active_texture, ActiveTextureFn)(GL_TEXTURE0_);
    glGetIntegerv(GL_TEXTURE_BINDING_2D, &mut bound);
    glDisable(GL_DEPTH_TEST);
    glDisable(GL_BLEND);
    glDisable(GL_ALPHA_TEST);
    glDisable(GL_FOG);
    glDisable(GL_LIGHTING);
    glDisable(GL_SCISSOR_TEST);
    glDisable(GL_CULL_FACE);
    glEnable(GL_TEXTURE_2D);
    glBindTexture(GL_TEXTURE_2D, SHADER_TEX);
    if cw != TEX_W || ch != TEX_H {
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGB8_, cw, ch, 0, GL_RGB, GL_UNSIGNED_BYTE, null());
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        TEX_W = cw;
        TEX_H = ch;
    }
    glCopyTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 0, 0, cw, ch);
    glViewport(0, 0, cw, ch);
    glMatrixMode(GL_TEXTURE);
    glPushMatrix();
    glLoadIdentity();
    glMatrixMode(GL_PROJECTION);
    glPushMatrix();
    glLoadIdentity();
    glOrtho(0.0, 1.0, 0.0, 1.0, -1.0, 1.0);
    glMatrixMode(GL_MODELVIEW);
    glPushMatrix();
    glLoadIdentity();
    gl2!(use_program, UseProgramFn)(SHADER_PROG);
    gl2!(uniform1i, Uniform1iFn)(LOC_TEX, 0);
    gl2!(uniform1f, Uniform1fFn)(LOC_EXP, 1.0f32 / gamma);
    glColor4f(1.0, 1.0, 1.0, 1.0);
    glBegin(GL_QUADS);
    glTexCoord2f(0.0, 0.0);
    glVertex2f(0.0, 0.0);
    glTexCoord2f(1.0, 0.0);
    glVertex2f(1.0, 0.0);
    glTexCoord2f(1.0, 1.0);
    glVertex2f(1.0, 1.0);
    glTexCoord2f(0.0, 1.0);
    glVertex2f(0.0, 1.0);
    glEnd();
    gl2!(use_program, UseProgramFn)(prog as u32);
    glMatrixMode(GL_MODELVIEW);
    glPopMatrix();
    glMatrixMode(GL_PROJECTION);
    glPopMatrix();
    glMatrixMode(GL_TEXTURE);
    glPopMatrix();
    glBindTexture(GL_TEXTURE_2D, bound as u32);
    glPopAttrib();
    gl2!(active_texture, ActiveTextureFn)(active_unit as u32);
}

fn hash_line(b: &mut Buf<1024>, ramp: &[[u16; 256]; 3]) {
    let bytes = unsafe { core::slice::from_raw_parts(ramp.as_ptr() as *const u8, 3 * 256 * 2) };
    let h = pure::fnv1a64(bytes);
    b.x08((h >> 32) as u32).x08(h as u32);
}

unsafe fn ramp_restore() {
    if !RAMP_ACTIVE {
        return;
    }
    let dc = GetDC(null_mut());
    let ok = SetDeviceGammaRamp(dc, addr_of!(SAVED_RAMP) as *const c_void);
    ReleaseDC(null_mut(), dc);
    if dh_host_trace_on() != 0 {
        let mut b: Buf<1024> = Buf::new();
        b.s(b"SetDeviceGammaRamp restore ");
        hash_line(&mut b, &*addr_of!(SAVED_RAMP));
        b.s(b" -> ").d((ok != 0) as i64);
        dh_host_trace(b.cstr());
    }
    RAMP_ACTIVE = false;
}

unsafe fn ramp_apply(wnd: HWND, gamma: f32) {
    if GetForegroundWindow() != wnd {
        // never leave the desktop bright or dark behind the game
        ramp_restore();
        return;
    }
    if RAMP_ACTIVE && gamma == RAMP_GAMMA {
        return;
    }
    let dc = GetDC(null_mut());
    if !RAMP_SAVED {
        RAMP_SAVED = GetDeviceGammaRamp(dc, addr_of_mut!(SAVED_RAMP) as *mut c_void) != 0;
    }
    if RAMP_SAVED {
        let table = &*(dh_gamma_ramp() as *const [i32; 256]);
        pure::ramp_from(table, &mut *addr_of_mut!(RAMP));
        let set = SetDeviceGammaRamp(dc, addr_of!(RAMP) as *const c_void);
        if dh_host_trace_on() != 0 {
            let mut b: Buf<1024> = Buf::new();
            b.s(b"SetDeviceGammaRamp gamma ").f(gamma as f64, 4).s(b" ");
            hash_line(&mut b, &*addr_of!(RAMP));
            b.s(b" -> ").d((set != 0) as i64);
            dh_host_trace(b.cstr());
        }
        if set != 0 {
            RAMP_ACTIVE = true;
            RAMP_GAMMA = gamma;
        } else if !RAMP_LOGGED {
            let mut b: Buf<2048> = Buf::new();
            b.s(b"brightness: SetDeviceGammaRamp refused gamma ").f(gamma as f64, 2).s(b" (the driver limits the ramp)");
            log(&b);
            RAMP_LOGGED = true;
        }
    }
    ReleaseDC(null_mut(), dc);
}

extern "C" fn ramp_at_exit() {
    unsafe { ramp_restore() };
}

unsafe fn read_mode() {
    if BRIGHT_MODE < 0 {
        let mut mode = [0u8; 16];
        host::ini_str(cs!("Display"), cs!("Brightness"), cs!("Auto"), mode.as_mut_ptr() as *mut c_char, 16);
        let m = mode.as_ptr() as *const c_char;
        BRIGHT_MODE = if _stricmp(m, cs!("Off")) == 0 {
            MODE_OFF
        } else if _stricmp(m, cs!("Ramp")) == 0 {
            MODE_RAMP
        } else if _stricmp(m, cs!("Shader")) == 0 {
            MODE_SHADER
        } else {
            MODE_AUTO
        };
        atexit(ramp_at_exit);
    }
}

#[inline]
fn gamma_is_one(gamma: f32) -> bool {
    !(gamma > 0.0) || crate::glue::fabsf(gamma - 1.0) < 0.005
}

/// modern_brightness.
pub unsafe fn brightness(wnd: HWND, cw: i32, ch: i32) {
    read_mode();
    let gamma = dh_gamma();
    if BRIGHT_MODE == MODE_OFF || gamma_is_one(gamma) {
        ramp_restore();
        return;
    }
    if BRIGHT_MODE != MODE_RAMP && SHADER_STATE == 0 {
        SHADER_STATE = if shader_init() { 1 } else { -1 };
    }
    if BRIGHT_MODE != MODE_RAMP && SHADER_STATE == 1 {
        ramp_restore();
        shader_pass(cw, ch, gamma);
        return;
    }
    if BRIGHT_MODE == MODE_SHADER {
        return;
    }
    ramp_apply(wnd, gamma);
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_brightness(wnd: HWND, cw: c_int, ch: c_int) {
    brightness(wnd, cw, ch)
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_brightness_pass_gamma(wnd: HWND) -> f32 {
    read_mode();
    let gamma = dh_gamma();
    if BRIGHT_MODE == MODE_OFF || gamma_is_one(gamma) {
        ramp_restore();
        return 0.0;
    }
    if BRIGHT_MODE != MODE_RAMP {
        ramp_restore();
        return gamma;
    }
    ramp_apply(wnd, gamma);
    0.0
}

#[no_mangle]
pub extern "C" fn rs_host_display_speed_badge_factor() -> f32 {
    unsafe {
        let factor = dh_keys_speed_active();
        if factor > 0.0 && dh_state() == 4 && dh_keys_speed_badge() != 0 && !crate::photo::is_on() {
            factor
        } else {
            0.0
        }
    }
}

// ---- the fast-mode badge ----
static mut FONT_HEIGHT: i32 = 0;
static mut FONT_BASE: u32 = 0;

pub unsafe fn speed_badge(dc: HDC, cw: i32, ch: i32, off_x: i32, off_y: i32, scale: f64) {
    let factor = rs_host_display_speed_badge_factor();
    if factor <= 0.0 {
        return;
    }
    let fh = (18.0 * scale + 0.5) as i32;
    if fh != FONT_HEIGHT {
        let font = CreateFontA(-fh, 0, 0, 0, FW_BOLD, 0, 0, 0, ANSI_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY,
                               DEFAULT_PITCH, cs!("Arial"));
        let old = SelectObject(dc, font);
        if FONT_BASE == 0 {
            FONT_BASE = glGenLists(96);
        }
        wglUseFontBitmapsA(dc, 32, 96, FONT_BASE);
        SelectObject(dc, old);
        DeleteObject(font);
        FONT_HEIGHT = fh;
    }
    // _snprintf(text, 32, "FAST x%g"), cut at 31 bytes
    let mut t: Buf<32> = Buf::new();
    t.s(b"FAST x").g(factor as f64);
    let len = t.n as i32;
    let text = t.cstr();

    glPushAttrib(GL_ALL_ATTRIB_BITS);
    if SHADER_STATE == 1 {
        gl2!(active_texture, ActiveTextureFn)(GL_TEXTURE1_);
        glDisable(GL_TEXTURE_2D);
        gl2!(active_texture, ActiveTextureFn)(GL_TEXTURE0_);
    }
    glDisable(GL_TEXTURE_2D);
    glDisable(GL_DEPTH_TEST);
    glDisable(GL_LIGHTING);
    glDisable(GL_FOG);
    glDisable(GL_SCISSOR_TEST);
    glDisable(GL_ALPHA_TEST);
    glDisable(GL_CULL_FACE);
    glViewport(0, 0, cw, ch);
    glMatrixMode(GL_PROJECTION);
    glPushMatrix();
    glLoadIdentity();
    glOrtho(0.0, cw as f64, 0.0, ch as f64, -1.0, 1.0);
    glMatrixMode(GL_MODELVIEW);
    glPushMatrix();
    glLoadIdentity();
    let pad = 6.0f32 * scale as f32;
    let x0 = off_x as f32 + 12.0f32 * scale as f32;
    let y1 = (ch - off_y) as f32 - 12.0f32 * scale as f32;
    let w = (len * fh) as f32 * 0.62f32 + 2.0f32 * pad;
    let h = fh as f32 + 2.0f32 * pad;
    glColor4f(0.0, 0.0, 0.0, 1.0);
    glBegin(GL_QUADS);
    glVertex2f(x0, y1 - h);
    glVertex2f(x0 + w, y1 - h);
    glVertex2f(x0 + w, y1);
    glVertex2f(x0, y1);
    glEnd();
    glColor4f(1.0, 0.82, 0.25, 1.0);
    glRasterPos2i((x0 + pad) as i32, (y1 - pad - fh as f32 * 0.8f32) as i32);
    glListBase(FONT_BASE.wrapping_sub(32));
    glCallLists(len, GL_UNSIGNED_BYTE, text as *const c_void);
    glMatrixMode(GL_MODELVIEW);
    glPopMatrix();
    glMatrixMode(GL_PROJECTION);
    glPopMatrix();
    glPopAttrib();
}

#[no_mangle]
pub unsafe extern "C" fn rs_host_display_speed_badge(dc: HDC, cw: c_int, ch: c_int, off_x: c_int, off_y: c_int, scale: f64) {
    speed_badge(dc, cw, ch, off_x, off_y, scale)
}
