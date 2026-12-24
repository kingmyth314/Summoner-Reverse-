# Round 12, step 0: the devices for frame objects, virtual tables and variable arguments (helper_a, 2026-12-20)

Why these functions stayed C++ until round 12: objects with a constructor and destructor in their frame, virtual tables,
variable arguments, and the allocators (round12-plan.md, "Step 0"). This page is the interface the porters of round 12
use; the code is in `src/decomp/include/engine/rust/file_objects_rust.h` (devices 1 to 3) and the two modules
[file_objects.md](file_objects.md) and [allocators.md](allocators.md) (device 4: [allocators.md](allocators.md)).
All claims Observed on 2026-12-20 unless tagged otherwise.

## Device 1: objects that live in a frame

**What changes.** Under `RUST_FILE_OBJECTS` the public constructors and destructors of `TextFile`, `File`, `FileReader`,
`LineFile`, `StringPool`, `TextBuffer`, `GameTimer` and `RealtimeTimer` (and under `RUST_ALLOCATORS` those of
`NoRlsAllocPool`) are defined in the glue and forward to the Rust. C++ that holds such an object in its frame, a struct or
a global keeps compiling and working: the compiler calls the public constructor and destructor. The x64 layouts are
asserted in the headers (the class headers only had `LAYOUT_CHECK_32`).

**The C names** (`extern "C"`, `p` = storage of the class's size and alignment), for Rust that owns such an object:

| Class | x64 size | constructor | destructor |
|---|---|---|---|
| `TextFile` | 0x58 | `file_objects_TextFile_ctor(p)` | `file_objects_TextFile_dtor(p)`; also `_Open(p, name, path_id)`, `_Checksum(p)` |
| `File` | 0x118 | `file_objects_File_ctor(p)` | `file_objects_File_dtor(p)` (closes an open file) |
| `FileReader` | 0x20 | `file_objects_FileReader_ctor(p)` | none |
| `LineFile` | 0x30 | `file_objects_LineFile_ctor(p)` | `file_objects_LineFile_dtor(p)` |
| `StringPool` | 0x18 | `file_objects_StringPool_ctor(p)`, `_ctor_buf(p, pool, max, allocated)`, `_ctor_size(p, max)` | `file_objects_StringPool_dtor(p)` |
| `TextBuffer` | 0x20 | `file_objects_TextBuffer_ctor(p, buf, size, max_lines)` | `file_objects_TextBuffer_dtor(p)` |
| `GameTimer`, `RealtimeTimer` | 4 | `file_objects_GameTimer_ctor(p)`, `file_objects_RealtimeTimer_ctor(p)` | none |
| `NoRlsAllocPool` | 0x30 | `allocators_NoRlsAllocPool_ctor(p)` | `allocators_NoRlsAllocPool_dtor(p)`; also `_InitBlocks`, `_Init`, `_Alloc`, `_Reset`, `_Release` |

They go through the public constructors, so check mode and the counters see these calls too. Offsets: the headers'
`static_assert`s.

**Owning one in Rust.** No `Drop` on the storage: the order of destruction is written out on every exit path, in reverse
order of construction, as the C++ compiler does. `TextFile::Open` in `file_objects.rs` is the model (its local `File`):

```rust
#[repr(C, align(8))] pub struct TextFileStore([u8; 0x58]);
extern "C" { fn file_objects_TextFile_ctor(p: *mut TextFileStore); fn file_objects_TextFile_dtor(p: *mut TextFileStore);
             fn file_objects_TextFile_Open(p: *mut TextFileStore, name: *const c_char, path_id: c_int) -> c_int; }
let mut tf = core::mem::MaybeUninit::<TextFileStore>::uninit();
let tf = tf.as_mut_ptr();
file_objects_TextFile_ctor(tf);
if file_objects_TextFile_Open(tf, name, 0) < 0 { file_objects_TextFile_dtor(tf); return -1; }
/* ... */
file_objects_TextFile_dtor(tf);
```

Never move a constructed object. A `DebugError` (it never returns in the game; a `longjmp` in difftests) skips the
destructors on both sides, as the C++ frame does.

**The C++ reference of a constructor.** The rename window `#define X X_m_cpp` turns `X::X()` into the constructor of a
derived class `X_m_cpp`, which first runs the base's constructor (the public one, now Rust). The device makes that base
call a no-op for the reference run only: the glue's public constructor and destructor start with
`FO_REF_SKIP(this, X)`, and the reference runs as `FO_CPP_CONSTRUCT(X, X_m_cpp, p, args...)` (placement new under
`fo_ref_guard`; `FO_CPP_CONSTRUCT_EXPR` is the expression form) or `FO_CPP_DESTRUCT(X, X_m_cpp, p)`. The skip matches
the object's address and the class's tag (`fo_tag<X>`), so a member of `X` that is itself a frame object (constructed by
the compiler before the body, as in the original) is not skipped, even at offset 0.

- **A class whose default constructor is the public one** (`File`, `TextFile`, `StringPool` ...): nothing else.
- **A class with no default constructor** (`TextBuffer`; console_saves' `console_command`, `savegame`, `CmdLineParam`):
  the derived class needs a base constructor to call. Under the module's define the class gets an empty protected one
  (`vstring.h` for `TextBuffer`, 2026-12-20): `protected: X() {} public:` under `#ifdef RUST_<MODULE>`, layout unchanged
  (the header's `static_assert`). It writes nothing; for a class with a vtable the compiler stores the table pointer,
  which `FO_VT_FIX` puts right after the reference run.
- **The sweep:** the `#ifdef` goes above the `// 0xADDR` comment and nothing stands between the comment and the definition
  head (Observed: the six units of file_objects kept 251 of 251 matches).

**Check mode.** Constructors that only write their object are compared in game (`FO_CHECK_CTOR` in
`modern/rust_file_objects.cpp`: Rust, the object kept, restored, the reference, compared byte for byte, the C++'s bytes
stay). Constructors and destructors that reach the heap, a file or another unit are trace-only; the difftest covers them.

## Device 2: virtual tables

A Rust constructor stores the table pointer it gets from a C++ accessor; the table is never copied.
`FO_VTABLE_ACCESSOR(module_vt_name, "_ZTV<mangled class>")` in a glue file defines
`extern "C" const void *module_vt_name(void)`: the symbol plus 16 (Itanium ABI: offset to top and the type info come
first; single inheritance, as all 26 live tables). `fo_vt_verify(obj, vt)` compares with a C++-built object's pointer.

- The table is emitted where the class's key function (its first non-inline virtual function) is defined. Check with
  `llvm-nm` that it is in the exe under `--rust` and under `--retire <module>`; if a retired unit took the key function
  with it, the glue keeps a definition (as `Character::deinit` in char_records' glue, round 11).
- (a) C++ `new Derived` whose base constructor is now Rust: harmless, the compiler stores the derived table after the base
  constructor returns. (b) Rust building a derived object: the base constructor first, then the derived table, then the
  fields.
- Virtual calls from Rust: the slot index from the built table, not from the declaration order (a virtual destructor
  takes two slots in the Itanium ABI).
- **Test** (difftest row `device2_vtable`): `VtProbe` (a class with a virtual `get` and a virtual destructor) built by a
  Rust constructor with the accessor's pointer, then `get()` called virtually from C++: 9,000 calls, 0 differences, and
  the accessor equals the pointer of a C++-built `VtProbe`. A local class, not one of the game's 26 (Inferred: the
  mechanism does not depend on the class).

## Device 3: functions with variable arguments

The Rust defines the variadic function itself; the public C++ name is a naked jump to it (no register or stack touched,
so the `...` arrives as the caller passed it):

```cpp
FO_VARIADIC_JMP(void TextBuffer_printf(TextBuffer *tb, const char *fmt, ...), rs_file_objects_TextBuffer_printf)
```
```rust
pub unsafe extern "C" fn rs_file_objects_TextBuffer_printf(tb: *mut TextBuffer, fmt: *const c_char, args: ...) {
    let mut tmp = [0 as c_char; 1024];
    crate::glue::cfmt::vsprintf(tmp.as_mut_ptr(), fmt, args);     // the VaList read in Rust (until 2026-12-23 it passed on as the C va_list)
    file_objects_cb_TextBuffer_append(tb, tmp.as_ptr());
}
```

- Pass the `VaList` to a C++ shim that calls `vsprintf` (as the reference does), not to the import library's `vsprintf`:
  the UCRT's `vsprintf` is an inline function of the headers, so the shim keeps the C++'s exact path.
- `wvsprintfA` (user32, the form `hprintf` needs) takes the `VaList` directly: difftest row `device3_wvsprintfA`, 9,000
  calls with strings, `%08x`, `%d`, `%lu`, `%c` and `%%`, 0 differences against C's `wvsprintfA` with a `va_list`.
- Check mode: variadic functions are trace-only in game (a `...` cannot be handed on to the variadic C++ reference). The
  difftest calls the public name and the `cpp_` reference with the same literal argument list (`FO_VA_BOTH`).

## Device 4: the allocators, `[Debug] FillAlloc`, `[Debug] AllocTrace`

[allocators.md](allocators.md). For porters: allocate through the game's `operator new` (a shim in your glue), with the
same sizes in the same order; the current `Mempool` decides where a block lies.
