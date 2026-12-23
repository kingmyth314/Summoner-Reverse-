//! libjpeg 6b's public structures (jpeglib.h), in the 64-bit layout the game's library has: `boolean` is an int
//! (link-build.mjs builds the C library so, as Sum.exe's was), `long` is 32 bits (Windows). Sizes and offsets are
//! asserted here and compared with the C header's `offsetof` by tools/rust-jpeg-difftest.mjs.
//! Derived from the Independent JPEG Group's software (notes/jpeg.md, docs/credits.md).
#![allow(non_snake_case, dead_code)]

use core::ffi::{c_char, c_int, c_long, c_uint, c_void};
use core::mem::{offset_of, size_of};

pub type Boolean = c_int;
pub type JDimension = c_uint;
pub type JSample = u8;
pub type JSampRow = *mut JSample;
pub type JSampArray = *mut JSampRow;
pub type JSampImage = *mut JSampArray;
pub type JCoef = i16;
pub type JBlock = [JCoef; DCTSIZE2];
pub type JBlockRow = *mut JBlock;
pub type JBlockArray = *mut JBlockRow;

pub const TRUE: Boolean = 1;
pub const FALSE: Boolean = 0;
pub const DCTSIZE: usize = 8;
pub const DCTSIZE2: usize = 64;
pub const NUM_QUANT_TBLS: usize = 4;
pub const NUM_HUFF_TBLS: usize = 4;
pub const NUM_ARITH_TBLS: usize = 16;
pub const MAX_COMPS_IN_SCAN: usize = 4;
pub const MAX_SAMP_FACTOR: c_int = 4;
pub const C_MAX_BLOCKS_IN_MCU: usize = 10;
pub const MAX_COMPONENTS: usize = 10;
pub const JPEG_MAX_DIMENSION: c_long = 65500;
pub const BITS_IN_JSAMPLE: c_int = 8;
pub const MAXJSAMPLE: i32 = 255;
pub const CENTERJSAMPLE: i32 = 128;
pub const JPEG_LIB_VERSION: c_int = 62;

pub const CSTATE_START: c_int = 100;
pub const CSTATE_SCANNING: c_int = 101;
pub const CSTATE_RAW_OK: c_int = 102;
pub const CSTATE_WRCOEFS: c_int = 103;

// J_COLOR_SPACE
pub const JCS_UNKNOWN: c_int = 0;
pub const JCS_GRAYSCALE: c_int = 1;
pub const JCS_RGB: c_int = 2;
pub const JCS_YCBCR: c_int = 3;
pub const JCS_CMYK: c_int = 4;
pub const JCS_YCCK: c_int = 5;
// J_DCT_METHOD
pub const JDCT_ISLOW: c_int = 0;
pub const JDCT_IFAST: c_int = 1;
pub const JDCT_FLOAT: c_int = 2;

#[repr(C)]
pub struct JQuantTbl {
    pub quantval: [u16; DCTSIZE2],
    pub sent_table: Boolean,
}

#[repr(C)]
pub struct JHuffTbl {
    pub bits: [u8; 17],
    pub huffval: [u8; 256],
    pub sent_table: Boolean,
}

#[repr(C)]
pub struct ComponentInfo {
    pub component_id: c_int,
    pub component_index: c_int,
    pub h_samp_factor: c_int,
    pub v_samp_factor: c_int,
    pub quant_tbl_no: c_int,
    pub dc_tbl_no: c_int,
    pub ac_tbl_no: c_int,
    pub width_in_blocks: JDimension,
    pub height_in_blocks: JDimension,
    pub DCT_scaled_size: c_int,
    pub downsampled_width: JDimension,
    pub downsampled_height: JDimension,
    pub component_needed: Boolean,
    pub MCU_width: c_int,
    pub MCU_height: c_int,
    pub MCU_blocks: c_int,
    pub MCU_sample_width: c_int,
    pub last_col_width: c_int,
    pub last_row_height: c_int,
    pub quant_table: *mut JQuantTbl,
    pub dct_table: *mut c_void,
}

#[repr(C)]
pub struct ScanInfo {
    pub comps_in_scan: c_int,
    pub component_index: [c_int; MAX_COMPS_IN_SCAN],
    pub Ss: c_int,
    pub Se: c_int,
    pub Ah: c_int,
    pub Al: c_int,
}

pub type CMethod = Option<unsafe extern "C" fn(*mut Compress)>;

#[repr(C)]
pub struct ErrorMgr {
    pub error_exit: CMethod,
    pub emit_message: Option<unsafe extern "C" fn(*mut Compress, c_int)>,
    pub output_message: CMethod,
    pub format_message: Option<unsafe extern "C" fn(*mut Compress, *mut c_char)>,
    pub reset_error_mgr: CMethod,
    pub msg_code: c_int,
    pub msg_parm: MsgParm,
    pub trace_level: c_int,
    pub num_warnings: c_long,
    pub jpeg_message_table: *const *const c_char,
    pub last_jpeg_message: c_int,
    pub addon_message_table: *const *const c_char,
    pub first_addon_message: c_int,
    pub last_addon_message: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union MsgParm {
    pub i: [c_int; 8],
    pub s: [c_char; 80],
}

#[repr(C)]
pub struct ProgressMgr {
    pub progress_monitor: CMethod,
    pub pass_counter: c_long,
    pub pass_limit: c_long,
    pub completed_passes: c_int,
    pub total_passes: c_int,
}

#[repr(C)]
pub struct DestMgr {
    pub next_output_byte: *mut u8,
    pub free_in_buffer: usize,
    pub init_destination: CMethod,
    pub empty_output_buffer: Option<unsafe extern "C" fn(*mut Compress) -> Boolean>,
    pub term_destination: CMethod,
}

/// jpeg_compress_struct. The module links (master ... entropy) hold, in this port, one object: `master` points at the
/// Rust encoder state (host_jpeg/master.rs, `Enc`), the other eight stay NULL (no caller reads them; notes/jpeg.md).
#[repr(C)]
pub struct Compress {
    pub err: *mut ErrorMgr,
    pub mem: *mut c_void,
    pub progress: *mut ProgressMgr,
    pub client_data: *mut c_void,
    pub is_decompressor: Boolean,
    pub global_state: c_int,
    pub dest: *mut DestMgr,
    pub image_width: JDimension,
    pub image_height: JDimension,
    pub input_components: c_int,
    pub in_color_space: c_int,
    pub input_gamma: f64,
    pub data_precision: c_int,
    pub num_components: c_int,
    pub jpeg_color_space: c_int,
    pub comp_info: *mut ComponentInfo,
    pub quant_tbl_ptrs: [*mut JQuantTbl; NUM_QUANT_TBLS],
    pub dc_huff_tbl_ptrs: [*mut JHuffTbl; NUM_HUFF_TBLS],
    pub ac_huff_tbl_ptrs: [*mut JHuffTbl; NUM_HUFF_TBLS],
    pub arith_dc_L: [u8; NUM_ARITH_TBLS],
    pub arith_dc_U: [u8; NUM_ARITH_TBLS],
    pub arith_ac_K: [u8; NUM_ARITH_TBLS],
    pub num_scans: c_int,
    pub scan_info: *const ScanInfo,
    pub raw_data_in: Boolean,
    pub arith_code: Boolean,
    pub optimize_coding: Boolean,
    pub CCIR601_sampling: Boolean,
    pub smoothing_factor: c_int,
    pub dct_method: c_int,
    pub restart_interval: c_uint,
    pub restart_in_rows: c_int,
    pub write_JFIF_header: Boolean,
    pub JFIF_major_version: u8,
    pub JFIF_minor_version: u8,
    pub density_unit: u8,
    pub X_density: u16,
    pub Y_density: u16,
    pub write_Adobe_marker: Boolean,
    pub next_scanline: JDimension,
    pub progressive_mode: Boolean,
    pub max_h_samp_factor: c_int,
    pub max_v_samp_factor: c_int,
    pub total_iMCU_rows: JDimension,
    pub comps_in_scan: c_int,
    pub cur_comp_info: [*mut ComponentInfo; MAX_COMPS_IN_SCAN],
    pub MCUs_per_row: JDimension,
    pub MCU_rows_in_scan: JDimension,
    pub blocks_in_MCU: c_int,
    pub MCU_membership: [c_int; C_MAX_BLOCKS_IN_MCU],
    pub Ss: c_int,
    pub Se: c_int,
    pub Ah: c_int,
    pub Al: c_int,
    pub master: *mut c_void,
    pub main: *mut c_void,
    pub prep: *mut c_void,
    pub coef: *mut c_void,
    pub marker: *mut c_void,
    pub cconvert: *mut c_void,
    pub downsample: *mut c_void,
    pub fdct: *mut c_void,
    pub entropy: *mut c_void,
    pub script_space: *mut ScanInfo,
    pub script_space_size: c_int,
}

// The 64-bit layout of the game's library (jpeg_min.h: compress 0x208 with dct_method at +0x114, error manager 0xa8).
const _: () = assert!(size_of::<Compress>() == 0x208 && offset_of!(Compress, dct_method) == 0x114 && offset_of!(Compress, image_width) == 0x30);
const _: () = assert!(size_of::<ErrorMgr>() == 0xa8 && offset_of!(ErrorMgr, msg_code) == 0x28 && offset_of!(ErrorMgr, trace_level) == 0x7c);
const _: () = assert!(size_of::<ComponentInfo>() == 96 && size_of::<JQuantTbl>() == 132 && size_of::<JHuffTbl>() == 280);
const _: () = assert!(size_of::<DestMgr>() == 40 && size_of::<ScanInfo>() == 36 && size_of::<ProgressMgr>() == 24);

/// jpeg_natural_order (jutils.c): the natural-order position of each zigzag element, with the 16 safety entries.
pub static NATURAL_ORDER: [usize; DCTSIZE2 + 16] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35,
    42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62,
    63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63,
];

/// The offsets the layout check compares with the C header (tools/rust-jpeg-difftest.mjs): one per field, in order.
pub const LAYOUT: &[(&str, usize)] = &[
    ("compress.size", size_of::<Compress>()),
    ("compress.err", offset_of!(Compress, err)),
    ("compress.mem", offset_of!(Compress, mem)),
    ("compress.progress", offset_of!(Compress, progress)),
    ("compress.client_data", offset_of!(Compress, client_data)),
    ("compress.is_decompressor", offset_of!(Compress, is_decompressor)),
    ("compress.global_state", offset_of!(Compress, global_state)),
    ("compress.dest", offset_of!(Compress, dest)),
    ("compress.image_width", offset_of!(Compress, image_width)),
    ("compress.image_height", offset_of!(Compress, image_height)),
    ("compress.input_components", offset_of!(Compress, input_components)),
    ("compress.in_color_space", offset_of!(Compress, in_color_space)),
    ("compress.input_gamma", offset_of!(Compress, input_gamma)),
    ("compress.data_precision", offset_of!(Compress, data_precision)),
    ("compress.num_components", offset_of!(Compress, num_components)),
    ("compress.jpeg_color_space", offset_of!(Compress, jpeg_color_space)),
    ("compress.comp_info", offset_of!(Compress, comp_info)),
    ("compress.quant_tbl_ptrs", offset_of!(Compress, quant_tbl_ptrs)),
    ("compress.dc_huff_tbl_ptrs", offset_of!(Compress, dc_huff_tbl_ptrs)),
    ("compress.ac_huff_tbl_ptrs", offset_of!(Compress, ac_huff_tbl_ptrs)),
    ("compress.arith_dc_L", offset_of!(Compress, arith_dc_L)),
    ("compress.arith_dc_U", offset_of!(Compress, arith_dc_U)),
    ("compress.arith_ac_K", offset_of!(Compress, arith_ac_K)),
    ("compress.num_scans", offset_of!(Compress, num_scans)),
    ("compress.scan_info", offset_of!(Compress, scan_info)),
    ("compress.raw_data_in", offset_of!(Compress, raw_data_in)),
    ("compress.arith_code", offset_of!(Compress, arith_code)),
    ("compress.optimize_coding", offset_of!(Compress, optimize_coding)),
    ("compress.CCIR601_sampling", offset_of!(Compress, CCIR601_sampling)),
    ("compress.smoothing_factor", offset_of!(Compress, smoothing_factor)),
    ("compress.dct_method", offset_of!(Compress, dct_method)),
    ("compress.restart_interval", offset_of!(Compress, restart_interval)),
    ("compress.restart_in_rows", offset_of!(Compress, restart_in_rows)),
    ("compress.write_JFIF_header", offset_of!(Compress, write_JFIF_header)),
    ("compress.JFIF_major_version", offset_of!(Compress, JFIF_major_version)),
    ("compress.JFIF_minor_version", offset_of!(Compress, JFIF_minor_version)),
    ("compress.density_unit", offset_of!(Compress, density_unit)),
    ("compress.X_density", offset_of!(Compress, X_density)),
    ("compress.Y_density", offset_of!(Compress, Y_density)),
    ("compress.write_Adobe_marker", offset_of!(Compress, write_Adobe_marker)),
    ("compress.next_scanline", offset_of!(Compress, next_scanline)),
    ("compress.progressive_mode", offset_of!(Compress, progressive_mode)),
    ("compress.max_h_samp_factor", offset_of!(Compress, max_h_samp_factor)),
    ("compress.max_v_samp_factor", offset_of!(Compress, max_v_samp_factor)),
    ("compress.total_iMCU_rows", offset_of!(Compress, total_iMCU_rows)),
    ("compress.comps_in_scan", offset_of!(Compress, comps_in_scan)),
    ("compress.cur_comp_info", offset_of!(Compress, cur_comp_info)),
    ("compress.MCUs_per_row", offset_of!(Compress, MCUs_per_row)),
    ("compress.MCU_rows_in_scan", offset_of!(Compress, MCU_rows_in_scan)),
    ("compress.blocks_in_MCU", offset_of!(Compress, blocks_in_MCU)),
    ("compress.MCU_membership", offset_of!(Compress, MCU_membership)),
    ("compress.Ss", offset_of!(Compress, Ss)),
    ("compress.Se", offset_of!(Compress, Se)),
    ("compress.Ah", offset_of!(Compress, Ah)),
    ("compress.Al", offset_of!(Compress, Al)),
    ("compress.master", offset_of!(Compress, master)),
    ("compress.main", offset_of!(Compress, main)),
    ("compress.prep", offset_of!(Compress, prep)),
    ("compress.coef", offset_of!(Compress, coef)),
    ("compress.marker", offset_of!(Compress, marker)),
    ("compress.cconvert", offset_of!(Compress, cconvert)),
    ("compress.downsample", offset_of!(Compress, downsample)),
    ("compress.fdct", offset_of!(Compress, fdct)),
    ("compress.entropy", offset_of!(Compress, entropy)),
    ("compress.script_space", offset_of!(Compress, script_space)),
    ("compress.script_space_size", offset_of!(Compress, script_space_size)),
    ("error.size", size_of::<ErrorMgr>()),
    ("error.error_exit", offset_of!(ErrorMgr, error_exit)),
    ("error.emit_message", offset_of!(ErrorMgr, emit_message)),
    ("error.output_message", offset_of!(ErrorMgr, output_message)),
    ("error.format_message", offset_of!(ErrorMgr, format_message)),
    ("error.reset_error_mgr", offset_of!(ErrorMgr, reset_error_mgr)),
    ("error.msg_code", offset_of!(ErrorMgr, msg_code)),
    ("error.msg_parm", offset_of!(ErrorMgr, msg_parm)),
    ("error.trace_level", offset_of!(ErrorMgr, trace_level)),
    ("error.num_warnings", offset_of!(ErrorMgr, num_warnings)),
    ("error.jpeg_message_table", offset_of!(ErrorMgr, jpeg_message_table)),
    ("error.last_jpeg_message", offset_of!(ErrorMgr, last_jpeg_message)),
    ("error.addon_message_table", offset_of!(ErrorMgr, addon_message_table)),
    ("error.first_addon_message", offset_of!(ErrorMgr, first_addon_message)),
    ("error.last_addon_message", offset_of!(ErrorMgr, last_addon_message)),
    ("dest.size", size_of::<DestMgr>()),
    ("dest.next_output_byte", offset_of!(DestMgr, next_output_byte)),
    ("dest.free_in_buffer", offset_of!(DestMgr, free_in_buffer)),
    ("dest.init_destination", offset_of!(DestMgr, init_destination)),
    ("dest.empty_output_buffer", offset_of!(DestMgr, empty_output_buffer)),
    ("dest.term_destination", offset_of!(DestMgr, term_destination)),
    ("progress.size", size_of::<ProgressMgr>()),
    ("progress.pass_counter", offset_of!(ProgressMgr, pass_counter)),
    ("progress.pass_limit", offset_of!(ProgressMgr, pass_limit)),
    ("progress.completed_passes", offset_of!(ProgressMgr, completed_passes)),
    ("progress.total_passes", offset_of!(ProgressMgr, total_passes)),
    ("comp.size", size_of::<ComponentInfo>()),
    ("comp.component_id", offset_of!(ComponentInfo, component_id)),
    ("comp.component_index", offset_of!(ComponentInfo, component_index)),
    ("comp.h_samp_factor", offset_of!(ComponentInfo, h_samp_factor)),
    ("comp.v_samp_factor", offset_of!(ComponentInfo, v_samp_factor)),
    ("comp.quant_tbl_no", offset_of!(ComponentInfo, quant_tbl_no)),
    ("comp.dc_tbl_no", offset_of!(ComponentInfo, dc_tbl_no)),
    ("comp.ac_tbl_no", offset_of!(ComponentInfo, ac_tbl_no)),
    ("comp.width_in_blocks", offset_of!(ComponentInfo, width_in_blocks)),
    ("comp.height_in_blocks", offset_of!(ComponentInfo, height_in_blocks)),
    ("comp.DCT_scaled_size", offset_of!(ComponentInfo, DCT_scaled_size)),
    ("comp.downsampled_width", offset_of!(ComponentInfo, downsampled_width)),
    ("comp.downsampled_height", offset_of!(ComponentInfo, downsampled_height)),
    ("comp.component_needed", offset_of!(ComponentInfo, component_needed)),
    ("comp.MCU_width", offset_of!(ComponentInfo, MCU_width)),
    ("comp.MCU_height", offset_of!(ComponentInfo, MCU_height)),
    ("comp.MCU_blocks", offset_of!(ComponentInfo, MCU_blocks)),
    ("comp.MCU_sample_width", offset_of!(ComponentInfo, MCU_sample_width)),
    ("comp.last_col_width", offset_of!(ComponentInfo, last_col_width)),
    ("comp.last_row_height", offset_of!(ComponentInfo, last_row_height)),
    ("comp.quant_table", offset_of!(ComponentInfo, quant_table)),
    ("comp.dct_table", offset_of!(ComponentInfo, dct_table)),
    ("quant.size", size_of::<JQuantTbl>()),
    ("quant.sent_table", offset_of!(JQuantTbl, sent_table)),
    ("huff.size", size_of::<JHuffTbl>()),
    ("huff.huffval", offset_of!(JHuffTbl, huffval)),
    ("huff.sent_table", offset_of!(JHuffTbl, sent_table)),
    ("scan.size", size_of::<ScanInfo>()),
    ("scan.Ss", offset_of!(ScanInfo, Ss)),
    ("scan.Al", offset_of!(ScanInfo, Al)),
];
