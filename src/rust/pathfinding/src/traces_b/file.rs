//! modern/file_trace.cpp's writer in Rust ([Debug] FileTrace; the format there and in docs/tools.md). The C++ entry
//! points (modern_ft_file_open / _write / _close, modern_ft_table_open, modern_file_trace_frame), which the game's
//! C++ and Rust file code both call, hand each event to `rs_tb_ft_*`. The records are read from the game's arrays
//! through the layout table (the C++'s offsetof / sizeof), copied, masked and printed here.
//!
//! Faults: 1 the FNV seed + 1 (every F, O and T hash); 2 the M lines of a save left out, and each item's
//! "description" P line; 3 the epoch on the E lines + 1.
use super::fmt::{self, Buf, FNV0};
use super::layout as L;
use super::sys::*;
use super::{layout_ok, log, trace_path, Out};
use core::ffi::{c_char, c_int, c_void};

extern "C" {
    static exp_repro_frame: c_int;
    static exp_repro_epochs: c_int;
}

static mut ON: c_int = -1;
static mut OUT: Out = Out::none();
static mut EPOCH_SEEN: c_int = -1;
static mut TABLES_PENDING: bool = true;

#[inline]
unsafe fn out() -> &'static Out {
    &*core::ptr::addr_of!(OUT)
}
#[inline]
unsafe fn seed() -> u64 {
    FNV0
}

unsafe fn init() {
    ON = 0;
    if tb_host() == 0 || tb_ini_int(cs!("Debug"), cs!("FileTrace"), 0) == 0 || !layout_ok() {
        return;
    }
    let mut name = [0 as c_char; MAX_PATH];
    tb_ini_str(cs!("Debug"), cs!("FileTraceFile"), cs!("agent\\filetrace.txt"), name.as_mut_ptr(), MAX_PATH as c_int);
    let mut path = [0u8; MAX_PATH + 8];
    trace_path(&mut path, name.as_ptr());
    OUT = Out::open(&path, false, 1 << 18);
    let plen = path.iter().position(|&c| c == 0).unwrap_or(0);
    let mut l: Buf<400> = Buf::new();
    if OUT.0.is_null() {
        l.s(b"file trace (Rust): cannot write ").s(&path[..plen]);
        log(l.as_bytes());
        return;
    }
    out().w(b"# filetrace 1\n");
    l.s(b"file trace (Rust): ").s(&path[..plen]);
    log(l.as_bytes());
    ON = 1;
}

unsafe fn active() -> bool {
    if ON < 0 {
        init();
    }
    ON == 1
}

/// The frame stamp ("-" before the first epoch), and an E line at each new epoch.
unsafe fn frame_str(fr: &mut Buf<16>) {
    let epoch = exp_repro_epochs;
    if epoch != EPOCH_SEEN {
        EPOCH_SEEN = epoch;
        let mut b: Buf<32> = Buf::new();
        b.s(b"E ").dec(epoch).c(b'\n');
        out().w(b.as_bytes());
    }
    fr.clear();
    if epoch == 0 {
        fr.c(b'-');
    } else {
        fr.dec(exp_repro_frame);
    }
}

// ---- Files written ------------------------------------------------------------------------------------------------

struct WFile {
    open: bool,
    name: Buf<MAX_PATH>,
    data: *mut u8,
    len: usize,
    cap: usize,
    is_save: bool,
}
const WNONE: WFile = WFile { open: false, name: Buf::new(), data: core::ptr::null_mut(), len: 0, cap: 0, is_save: false };
static mut SLOTS: [WFile; 8] = [WNONE, WNONE, WNONE, WNONE, WNONE, WNONE, WNONE, WNONE];

#[no_mangle]
pub unsafe extern "C" fn rs_tb_ft_file_open(slot: c_int, full_path: *const c_char) {
    if !active() || !(0..8).contains(&slot) {
        return;
    }
    let w = &mut *core::ptr::addr_of_mut!(SLOTS[slot as usize]);
    w.open = true;
    w.len = 0;
    w.is_save = false;
    // The path relative to the game folder.
    let dir = tb_dir();
    let dl = strlen(dir);
    let mut rel = full_path;
    if _strnicmp(full_path, dir, dl) == 0 && (*full_path.add(dl) == b'\\' as c_char || *full_path.add(dl) == b'/' as c_char) {
        rel = full_path.add(dl + 1);
    }
    w.name.clear();
    // a quicksave gets its own name when it is complete (features/quicksave.rs); the trace names it as the original does
    let n = strlen(rel);
    let n = if n > 8 && _strnicmp(rel.add(n - 8), cs!(".sav.tmp"), 8) == 0 { n - 4 } else { MAX_PATH - 1 };
    fmt::word_ft(&mut w.name, MAX_PATH, rel as *const u8, n);
}

#[no_mangle]
pub unsafe extern "C" fn rs_tb_ft_file_write(slot: c_int, buf: *const c_void, len: c_int) {
    if ON != 1 || !(0..8).contains(&slot) || !SLOTS[slot as usize].open || len <= 0 {
        return;
    }
    let w = &mut *core::ptr::addr_of_mut!(SLOTS[slot as usize]);
    let len = len as usize;
    if w.len + len > w.cap {
        let mut nc = if w.cap != 0 { w.cap } else { 1 << 16 };
        while nc < w.len + len {
            nc *= 2;
        }
        let nd = realloc(w.data as *mut c_void, nc) as *mut u8;
        if nd.is_null() {
            return;
        }
        w.data = nd;
        w.cap = nc;
    }
    core::ptr::copy_nonoverlapping(buf as *const u8, w.data.add(w.len), len);
    let sg = L::p(L::SG_ADDR);
    let sbuf = (sg.add(L::u(L::SG_BUFFER)) as *const *const u8).read_unaligned();
    let used = (sg.add(L::u(L::SG_USED)) as *const c_int).read_unaligned();
    if w.len == 0 && buf as *const u8 == sbuf && len as c_int == used {
        w.is_save = true;
    }
    w.len += len;
}

/// A save section's M line: its offset in savegame_state.buffer and its size.
unsafe fn section(name: &[u8], data: *const u8, size: c_int) {
    let sbuf = (L::p(L::SG_ADDR).add(L::u(L::SG_BUFFER)) as *const *const u8).read_unaligned();
    if data.is_null() || sbuf.is_null() {
        return;
    }
    let mut b: Buf<96> = Buf::new();
    b.s(b"M ").hex32((data as usize).wrapping_sub(sbuf as usize) as u32).c(b' ').hex32(size as u32).c(b' ').s(name).c(b'\n');
    out().w(b.as_bytes());
}
/// savegame_section at `off` in savegame_state.
unsafe fn sec_at(off: usize) -> (*const u8, c_int) {
    let s = L::p(L::SG_ADDR).add(off);
    ((s.add(L::u(L::SG_SEC_DATA)) as *const *const u8).read_unaligned(), (s.add(L::u(L::SG_SEC_SIZEF)) as *const c_int).read_unaligned())
}

#[no_mangle]
pub unsafe extern "C" fn rs_tb_ft_file_close(slot: c_int) {
    if ON != 1 || !(0..8).contains(&slot) || !SLOTS[slot as usize].open {
        return;
    }
    let w = &mut *core::ptr::addr_of_mut!(SLOTS[slot as usize]);
    w.open = false;
    let data: &[u8] = if w.len != 0 { core::slice::from_raw_parts(w.data, w.len) } else { &[] };
    let h = fmt::fnv1a(seed(), data);
    let mut fr: Buf<16> = Buf::new();
    frame_str(&mut fr);
    let mut b: Buf<{ MAX_PATH + 96 }> = Buf::new();
    b.s(b"F ").s(fr.as_bytes()).c(b' ').s(w.name.as_bytes()).s(b" size ").udec(w.len as u32).s(b" h ").hex64_16(h).c(b'\n');
    out().w(b.as_bytes());
    if w.is_save {
        let names: [&[u8]; 10] = [b"items", b"inventory", b"living", b"camera", b"item_objects", b"quest_flags", b"level_item_hashes",
            b"two_stage", b"map_labels", b"hot_buttons"];
        let (d, s) = sec_at(L::u(L::SG_HEADER));
        section(b"header", d, s);
        let (d, s) = sec_at(L::u(L::SG_THUMBNAIL));
        section(b"thumbnail", d, s);
        let sg = L::p(L::SG_ADDR);
        let nl = L::u(L::SG_NUM_LEVELS);
        let visit = (sg.add(L::u(L::SG_VISIT)) as *const *const u8).read_unaligned();
        if !visit.is_null() {
            section(b"visit_counts", visit, (nl * 4) as c_int);
        }
        let mut nm: Buf<48> = Buf::new();
        for l in 0..nl {
            let ld = sg.add(L::u(L::SG_LEVELS) + l * L::u(L::SG_LEVEL_SIZE));
            nm.clear();
            nm.s(b"level_data[").dec(l as c_int).c(b']');
            section(nm.as_bytes(), (ld.add(L::u(L::SG_LEVEL_DATA)) as *const *const u8).read_unaligned(),
                    (ld.add(L::u(L::SG_LEVEL_SIZEF)) as *const c_int).read_unaligned());
        }
        let ns = L::u(L::SG_NUM_SLOTS);
        for l in 0..nl {
            for k in 0..ns {
                let (d, s) = sec_at(L::u(L::SG_CONV) + (l * ns + k) * L::u(L::SG_SEC_SIZE));
                if s != 0 {
                    nm.clear();
                    nm.s(b"conversation[").dec(l as c_int).s(b"][").dec(k as c_int).c(b']');
                    section(nm.as_bytes(), d, s);
                }
            }
        }
        for (k, n) in names.iter().enumerate() {
            let (d, s) = sec_at(L::u(L::SG_ITEMS + k));
            section(n, d, s);
        }
    }
    // The bytes, 32 per X line.
    let mut off = 0;
    while off < data.len() {
        let m = (data.len() - off).min(32);
        let mut x: Buf<96> = Buf::new();
        x.s(b"X ").hex32(off as u32).c(b' ').hexbytes(&data[off..off + m]).c(b'\n');
        out().w(x.as_bytes());
        off += 32;
    }
    out().flush();
}

// ---- Tables -------------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_tb_ft_table_open(name: *const c_char, text: *const c_char, size: c_int) {
    if !active() {
        return;
    }
    TABLES_PENDING = true;
    let mut h = seed();
    if !text.is_null() && size > 0 {
        h = fmt::fnv1a(h, core::slice::from_raw_parts(text as *const u8, size as usize));
    }
    let mut fr: Buf<16> = Buf::new();
    frame_str(&mut fr);
    let mut nm: Buf<MAX_PATH> = Buf::new();
    fmt::word_ft(&mut nm, MAX_PATH, name as *const u8, MAX_PATH - 1);
    let mut b: Buf<{ MAX_PATH + 96 }> = Buf::new();
    b.s(b"O ").s(fr.as_bytes()).c(b' ').s(nm.as_bytes()).c(b' ').dec(size).c(b' ').hex64_16(h).c(b'\n');
    out().w(b.as_bytes());
}

/// ft_out: a growing text (malloc), so an unchanged table writes only its T line.
struct Text {
    p: *mut u8,
    len: usize,
    cap: usize,
}
impl Text {
    const fn new() -> Text {
        Text { p: core::ptr::null_mut(), len: 0, cap: 0 }
    }
    unsafe fn add(&mut self, s: &[u8]) {
        let n = s.len();
        if self.len + n + 1 > self.cap {
            let mut nc = if self.cap != 0 { self.cap } else { 1 << 16 };
            while nc < self.len + n + 1 {
                nc *= 2;
            }
            let np = realloc(self.p as *mut c_void, nc) as *mut u8;
            if np.is_null() {
                return;
            }
            self.p = np;
            self.cap = nc;
        }
        core::ptr::copy_nonoverlapping(s.as_ptr(), self.p.add(self.len), n);
        self.len += n;
        *self.p.add(self.len) = 0;
    }
    /// ft_out::addf: one formatted line through a 1200-byte buffer (`_vsnprintf`): a longer one keeps 1199 bytes.
    unsafe fn line(&mut self, b: &Buf<2400>) {
        let n = if b.n >= 1200 { 1199 } else { b.n };
        self.add(&b.b[..n]);
    }
    unsafe fn bytes(&self) -> &[u8] {
        if self.p.is_null() {
            &[]
        } else {
            core::slice::from_raw_parts(self.p, self.len)
        }
    }
}

/// ft_rec: one record's copy (at most 0x1000 bytes), its pointer fields zeroed as they are printed.
struct Rec<'a> {
    o: &'a mut Text,
    i: c_int,
    buf: [u8; 0x1000],
    size: usize,
}
impl<'a> Rec<'a> {
    unsafe fn begin(o: &'a mut Text, i: c_int, rec: *const u8, n: usize) -> Rec<'a> {
        let size = n.min(0x1000);
        let mut r = Rec { o, i, buf: [0; 0x1000], size };
        core::ptr::copy_nonoverlapping(rec, r.buf.as_mut_ptr(), size);
        r
    }
    fn zero(&mut self, off: usize, n: usize) {
        if off <= self.size && n <= self.size - off {
            for b in &mut self.buf[off..off + n] {
                *b = 0;
            }
        }
    }
    fn head(&self, b: &mut Buf<2400>, field: &[u8]) {
        b.s(b"P ").dec(self.i).c(b' ').s(field).c(b' ');
    }
    unsafe fn str(&mut self, off: usize, field: &[u8], s: *const u8) {
        self.zero(off, 8);
        let mut b: Buf<2400> = Buf::new();
        self.head(&mut b, field);
        if s.is_null() {
            b.c(b'-');
        } else {
            fmt::word_ft(&mut b, 1024, s, 1000);
        }
        b.c(b'\n');
        self.o.line(&b);
    }
    unsafe fn text(&mut self, field: &[u8], s: *const u8) {
        let mut b: Buf<2400> = Buf::new();
        self.head(&mut b, field);
        if s.is_null() {
            b.c(b'-');
        } else {
            fmt::word_ft(&mut b, 1024, s, 1000);
        }
        b.c(b'\n');
        self.o.line(&b);
    }
    /// A block without pointers: at most 299 of its bytes in hex (the C++'s 600-byte line).
    unsafe fn block(&mut self, off: usize, field: &[u8], p: *const u8, n: usize) {
        self.zero(off, 8);
        let mut b: Buf<2400> = Buf::new();
        self.head(&mut b, field);
        if p.is_null() {
            b.c(b'-');
        } else {
            b.hexbytes(core::slice::from_raw_parts(p, n.min(299)));
        }
        b.c(b'\n');
        self.o.line(&b);
    }
    unsafe fn index(&mut self, off: usize, field: &[u8], idx: i64, null: bool) {
        self.zero(off, 8);
        let mut b: Buf<2400> = Buf::new();
        self.head(&mut b, field);
        if null {
            b.c(b'-');
        } else {
            b.c(b'#').dec64(idx);
        }
        b.c(b'\n');
        self.o.line(&b);
    }
    unsafe fn end(&mut self) {
        hex(self.o, b"R", self.i, &self.buf[..self.size]);
    }
}

unsafe fn hex(o: &mut Text, tag: &[u8], i: c_int, d: &[u8]) {
    let mut off = 0;
    while off < d.len() {
        let m = (d.len() - off).min(32);
        let mut b: Buf<2400> = Buf::new();
        b.s(tag).c(b' ').dec(i).c(b' ').hexbytes(&d[off..off + m]).c(b'\n');
        o.line(&b);
        off += 32;
    }
}

static mut LAST_HASH: [u64; 16] = [0; 16];
static mut HAVE_LAST: [bool; 16] = [false; 16];

unsafe fn emit(id: usize, fr: &Buf<16>, name: &[u8], n: c_int, rs: usize, o: Text) {
    let h = fmt::fnv1a(seed(), o.bytes());
    let same = HAVE_LAST[id] && LAST_HASH[id] == h;
    let mut b: Buf<128> = Buf::new();
    b.s(b"T ").s(fr.as_bytes()).c(b' ').s(name).s(b" n ").dec(n).s(b" rs ").udec(rs as u32).s(b" h ").hex64_16(h);
    if same {
        b.s(b" same");
    }
    b.c(b'\n');
    out().w(b.as_bytes());
    if !same && !o.p.is_null() {
        out().w(o.bytes());
    }
    LAST_HASH[id] = h;
    HAVE_LAST[id] = true;
    free(o.p as *mut c_void);
}

#[inline]
unsafe fn ptr_at(base: *const u8, off: usize) -> *const u8 {
    (base.add(off) as *const *const u8).read_unaligned()
}
#[inline]
unsafe fn int_at(base: *const u8, off: usize) -> c_int {
    (base.add(off) as *const c_int).read_unaligned()
}

/// ft_sound: a sound_ref at `off`: its name's P line, its handle zeroed.
unsafe fn sound(r: &mut Rec, rec: *const u8, off: usize, field: &[u8]) {
    let mut f: Buf<64> = Buf::new();
    f.s(field).s(b".name");
    let n = f.n.min(63);
    r.str(off + L::u(L::SR_NAME), &f.b[..n], ptr_at(rec, off + L::u(L::SR_NAME)));
    r.zero(off + L::u(L::SR_HANDLE), 4);
}

unsafe fn dump_items(fr: &Buf<16>) {
    let mut o = Text::new();
    let mut n = int_at(L::p(L::IT_NUM), 0);
    if n < 0 || n as i64 > L::at(L::IT_MAX) {
        n = 0;
    }
    let size = L::u(L::IT_SIZE);
    let mut f: Buf<64> = Buf::new();
    for i in 0..n {
        let t = L::p(L::IT_ADDR).add(i as usize * size) as *const u8;
        let mut r = Rec::begin(&mut o, i, t, size);
        r.str(L::u(L::IT_NAME), b"name", ptr_at(t, L::u(L::IT_NAME)));
        r.str(L::u(L::IT_MODEL), b"model", ptr_at(t, L::u(L::IT_MODEL)));
        r.zero(L::u(L::IT_MESH), 8);
        r.str(L::u(L::IT_ANIMATION), b"animation", ptr_at(t, L::u(L::IT_ANIMATION)));
        for k in 0..4 {
            f.clear();
            f.s(b"skill_mods[").dec(k).c(b']');
            let off = L::u(L::IT_SKILL_MODS) + k as usize * 8;
            r.block(off, f.as_bytes(), ptr_at(t, off), L::u(L::SZ_ITEM_MOD));
            f.clear();
            f.s(b"resist_mods[").dec(k).c(b']');
            let off = L::u(L::IT_RESIST_MODS) + k as usize * 8;
            r.block(off, f.as_bytes(), ptr_at(t, off), L::u(L::SZ_ITEM_MOD));
        }
        for k in 0..2 {
            f.clear();
            f.s(b"stat_mods[").dec(k).c(b']');
            let off = L::u(L::IT_STAT_MODS) + k as usize * 8;
            r.block(off, f.as_bytes(), ptr_at(t, off), L::u(L::SZ_ITEM_STAT_MOD));
        }
        r.block(L::u(L::IT_CHARGE), b"charge_effect", ptr_at(t, L::u(L::IT_CHARGE)), L::u(L::SZ_CHARGE));
        if int_at(t, L::u(L::IT_KIND)) == 1 {
            // Armour: the texture names (PTR32: 4-byte pointers, zero-extended).
            let es = L::u(L::IT_ARMOUR_ELEM);
            for a in 0..2 {
                for bb in 0..4 {
                    for c in 0..4 {
                        let off = L::u(L::IT_ARMOUR) + ((a * 4 + bb) * 4 + c) as usize * es;
                        f.clear();
                        f.s(b"armour_textures[").dec(a).s(b"][").dec(bb).s(b"][").dec(c).c(b']');
                        let s = if es == 4 {
                            (t.add(off) as *const u32).read_unaligned() as usize as *const u8
                        } else {
                            ptr_at(t, off)
                        };
                        r.zero(off, es);
                        r.text(f.as_bytes(), s);
                    }
                }
            }
        } else {
            r.block(L::u(L::IT_WEAPON_TRIG), b"weapon_triggered_effect", ptr_at(t, L::u(L::IT_WEAPON_TRIG)), L::u(L::SZ_TRIG));
        }
        r.block(L::u(L::IT_ARMOUR_TRIG), b"armour_triggered_effect", ptr_at(t, L::u(L::IT_ARMOUR_TRIG)), L::u(L::SZ_TRIG));
        r.str(L::u(L::IT_DESCRIPTION), b"description", ptr_at(t, L::u(L::IT_DESCRIPTION)));
        r.end();
    }
    emit(0, fr, b"items", n, size, o);
}

/// A table of records without pointers (materials, experience).
unsafe fn dump_plain(id: usize, fr: &Buf<16>, name: &[u8], addr: *const u8, n: c_int, size: usize) {
    let mut o = Text::new();
    for i in 0..n {
        let mut r = Rec::begin(&mut o, i, addr.add(i as usize * size), size);
        r.end();
    }
    emit(id, fr, name, n, size, o);
}

unsafe fn dump_spells(fr: &Buf<16>) {
    let mut o = Text::new();
    let n = L::at(L::SP_MAX) as c_int;
    let size = L::u(L::SP_SIZE);
    for i in 0..n {
        let s = L::p(L::SP_ADDR).add(i as usize * size) as *const u8;
        let mut r = Rec::begin(&mut o, i, s, size);
        r.str(L::u(L::SP_NAME), b"name", ptr_at(s, L::u(L::SP_NAME)));
        r.str(L::u(L::SP_CAST_EFFECT), b"cast_effect", ptr_at(s, L::u(L::SP_CAST_EFFECT)));
        sound(&mut r, s, L::u(L::SP_CAST_SOUND), b"cast_sound");
        r.str(L::u(L::SP_HIT_EFFECT), b"hit_effect", ptr_at(s, L::u(L::SP_HIT_EFFECT)));
        sound(&mut r, s, L::u(L::SP_HIT_SOUND), b"hit_sound");
        r.str(L::u(L::SP_PRELOADED), b"preloaded_hit_effect", ptr_at(s, L::u(L::SP_PRELOADED)));
        r.str(L::u(L::SP_MISC_EFFECT), b"misc_effect", ptr_at(s, L::u(L::SP_MISC_EFFECT)));
        sound(&mut r, s, L::u(L::SP_MISC_SOUND), b"misc_sound");
        r.str(L::u(L::SP_BANISH_EFFECT), b"banish_effect", ptr_at(s, L::u(L::SP_BANISH_EFFECT)));
        sound(&mut r, s, L::u(L::SP_BANISH_SOUND), b"banish_sound");
        r.end();
    }
    emit(2, fr, b"spells", n, size, o);
}

unsafe fn dump_charinfo(fr: &Buf<16>) {
    let mut o = Text::new();
    let mut n = int_at(L::p(L::CI_NUM), 0);
    if !(0..=256).contains(&n) {
        n = 0;
    }
    let size = L::u(L::CI_SIZE);
    let base = L::p(L::CI_ADDR) as *const u8;
    let mut f: Buf<64> = Buf::new();
    for i in 0..n {
        let c = base.add(i as usize * size);
        let mut r = Rec::begin(&mut o, i, c, size);
        r.str(L::u(L::CI_NAME), b"name", ptr_at(c, L::u(L::CI_NAME)));
        r.str(L::u(L::CI_PORTRAIT), b"portrait", ptr_at(c, L::u(L::CI_PORTRAIT)));
        r.str(L::u(L::CI_TEXTURE_EFFECT), b"texture_effect", ptr_at(c, L::u(L::CI_TEXTURE_EFFECT)));
        r.str(L::u(L::CI_VFX), b"vfx", ptr_at(c, L::u(L::CI_VFX)));
        sound(&mut r, c, L::u(L::CI_ALERT_SOUND), b"alert_sound");
        for k in 0..0x10 {
            f.clear();
            f.s(b"prop_tags[").dec(k).c(b']');
            let off = L::u(L::CI_PROP_TAGS) + k as usize * 8;
            r.str(off, f.as_bytes(), ptr_at(c, off));
        }
        let cs = ptr_at(c, L::u(L::CI_CAST_SPELLS));
        let csi = if cs.is_null() { 0 } else { (cs as isize - L::at(L::CAST_BASE) as isize) as i64 / 4 };
        r.index(L::u(L::CI_CAST_SPELLS), b"cast_spells", csi, cs.is_null());
        r.str(L::u(L::CI_LIGHT_POS), b"light_pos", ptr_at(c, L::u(L::CI_LIGHT_POS)));
        r.zero(L::u(L::CI_ALT_TEXTURES), 8);
        let at = ptr_at(c, L::u(L::CI_ALT_TEXTURES));
        r.text(b"alt_textures", if at.is_null() { at } else { at.add(L::u(L::ATS_NAME)) });
        let ap = ptr_at(c, L::u(L::CI_ALT_PARENT));
        let api = if ap.is_null() { 0 } else { (ap as isize - base as isize) as i64 / size as i64 };
        r.index(L::u(L::CI_ALT_PARENT), b"alt_parent", api, ap.is_null());
        // The move lists.
        let ms = L::u(L::MV_SIZE);
        for k in 0..0x10 {
            r.zero(L::u(L::CI_MOVES) + k * 8, 8);
            let mut j = 0;
            let mut m = ptr_at(c, L::u(L::CI_MOVES) + k * 8);
            while !m.is_null() && j < 512 {
                let mut copy = [0u8; 0x200];
                let cn = ms.min(0x200);
                core::ptr::copy_nonoverlapping(m, copy.as_mut_ptr(), cn);
                for &(off, w) in &[(L::MV_ACTION, 8), (L::MV_ANIM_FILE, 8), (L::MV_ANIM, 4), (L::MV_NEXT, 8), (L::MV_HIT_TAG, 8),
                    (L::MV_EFFECT, 8)] {
                    for b in &mut copy[L::u(off)..L::u(off) + w] {
                        *b = 0;
                    }
                }
                let so = L::u(L::MV_SOUND);
                for b in &mut copy[so + L::u(L::SR_NAME)..so + L::u(L::SR_NAME) + 8] {
                    *b = 0;
                }
                for b in &mut copy[so + L::u(L::SR_HANDLE)..so + L::u(L::SR_HANDLE) + 4] {
                    *b = 0;
                }
                f.clear();
                f.s(b"moves[").dec(k as c_int).s(b"][").dec(j).c(b']');
                r.block(usize::MAX, f.as_bytes(), copy.as_ptr(), cn);
                let mut b: Buf<2400> = Buf::new();
                b.s(b"P ").dec(i).s(b" moves[").dec(k as c_int).s(b"][").dec(j).s(b"].s");
                for &off in &[L::MV_ACTION, L::MV_ANIM_FILE, L::MV_HIT_TAG, L::MV_EFFECT] {
                    let s = ptr_at(m, L::u(off));
                    b.c(b' ');
                    if s.is_null() {
                        b.c(b'-');
                    } else {
                        fmt::word_ft(&mut b, 300, s, 280);
                    }
                }
                let sn = ptr_at(m, so + L::u(L::SR_NAME));
                b.c(b' ');
                if sn.is_null() {
                    b.c(b'-');
                } else {
                    fmt::word_ft(&mut b, 300, sn, 280);
                }
                b.c(b'\n');
                r.o.line(&b);
                m = ptr_at(m, L::u(L::MV_NEXT));
                j += 1;
            }
        }
        r.end();
    }
    emit(4, fr, b"charinfo", n, size, o);
}

unsafe fn dump_music(fr: &Buf<16>) {
    let mut o = Text::new();
    let mut n = int_at(L::p(L::MU_NUM), 0);
    if n < 0 || n as i64 > L::at(L::MU_MAX) {
        n = 0;
    }
    let size = L::u(L::MU_SIZE);
    for i in 0..n {
        let t = L::p(L::MU_ADDR).add(i as usize * size) as *const u8;
        let mut r = Rec::begin(&mut o, i, t, size);
        r.str(L::u(L::MU_NAME), b"name", ptr_at(t, L::u(L::MU_NAME)));
        r.str(L::u(L::MU_FILENAME), b"filename", ptr_at(t, L::u(L::MU_FILENAME)));
        r.end();
    }
    emit(5, fr, b"music", n, size, o);
}

/// ft_hashes: a hash array's P lines, 64 hashes each.
unsafe fn hashes(r: &mut Rec, off: usize, field: &[u8], h: *const u8, n: c_int) {
    r.zero(off, 8);
    if h.is_null() || n <= 0 || n > 4096 {
        let mut b: Buf<2400> = Buf::new();
        r.head(&mut b, field);
        b.c(if h.is_null() { b'-' } else { b'?' }).c(b'\n');
        r.o.line(&b);
        return;
    }
    let mut f: Buf<64> = Buf::new();
    let mut k = 0;
    while k < n {
        f.clear();
        f.s(field).c(b'[').dec(k).c(b']');
        let cnt = (n - k).min(64) as usize;
        let fl = f.n.min(63);
        let mut fb = [0u8; 64];
        fb[..fl].copy_from_slice(&f.b[..fl]);
        r.block(usize::MAX, &fb[..fl], h.add(k as usize * 4), cnt * 4);
        k += 64;
    }
}

unsafe fn dump_level_scripts(fr: &Buf<16>) {
    let mut o = Text::new();
    let n = L::at(L::LV_NUM) as c_int;
    let size = L::u(L::LV_SIZE);
    for i in 0..n {
        let l = L::p(L::LV_ADDR).add(i as usize * size) as *const u8;
        let mut r = Rec::begin(&mut o, i, l, size);
        r.str(L::u(L::LV_NAME), b"name", ptr_at(l, L::u(L::LV_NAME)));
        for &(row, nm) in &[(L::LV_INIT, &b"init"[..]), (L::LV_FRAME, b"frame"), (L::LV_LEAVE, b"leave"), (L::LV_USE, b"use"),
            (L::LV_UNUSED14, b"unused14"), (L::LV_ACTION, b"action")] {
            r.index(L::u(row), nm, 1, ptr_at(l, L::u(row)).is_null());
        }
        r.str(L::u(L::LV_MUSIC), b"music", ptr_at(l, L::u(L::LV_MUSIC)));
        hashes(&mut r, L::u(L::LV_FLAG_HASHES), b"flag_hashes", ptr_at(l, L::u(L::LV_FLAG_HASHES)), int_at(l, L::u(L::LV_NUM_FLAGS)));
        hashes(&mut r, L::u(L::LV_INT_HASHES), b"int_hashes", ptr_at(l, L::u(L::LV_INT_HASHES)), int_at(l, L::u(L::LV_NUM_INTS)));
        hashes(&mut r, L::u(L::LV_FLOAT_HASHES), b"float_hashes", ptr_at(l, L::u(L::LV_FLOAT_HASHES)),
               int_at(l, L::u(L::LV_NUM_FLOATS)));
        r.end();
    }
    emit(7, fr, b"level_scripts", n, size, o);
}

unsafe fn dump_strings(fr: &Buf<16>) {
    let mut o = Text::new();
    let base = L::p(L::LS_ADDR) as *const u8;
    for i in 0..1000 {
        let mut r = Rec::begin(&mut o, i, base.add(i as usize * 8), 8);
        r.str(0, b"text", ptr_at(base, i as usize * 8));
    }
    emit(6, fr, b"strings", 1000, 8, o);
}

unsafe fn dump_tables() {
    let mut fr: Buf<16> = Buf::new();
    frame_str(&mut fr);
    dump_items(&fr);
    dump_plain(1, &fr, b"materials", L::p(L::MAT_ADDR), L::at(L::MAT_MAX) as c_int, L::u(L::MAT_SIZE));
    dump_spells(&fr);
    dump_plain(3, &fr, b"experience", L::p(L::XP_ADDR), L::at(L::XP_NUM) as c_int, L::u(L::XP_SIZE));
    dump_charinfo(&fr);
    dump_music(&fr);
    dump_strings(&fr);
    dump_level_scripts(&fr);
    out().flush();
}

/// modern_file_trace_frame (exp_frame_end), once per frame.
#[no_mangle]
pub unsafe extern "C" fn rs_tb_ft_frame() {
    if !active() {
        return;
    }
    if TABLES_PENDING {
        TABLES_PENDING = false;
        dump_tables();
    }
}
