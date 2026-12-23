//! libjpeg 6b's message table (jerror.h, the Independent JPEG Group's software; README of the release: docs/credits.md),
//! generated from jerror.h and jversion.h by the jpeg lane's script on 2026-12-22, unchanged. Codes are the index.

pub const JMSG_NOMESSAGE: i32 = 0;
pub const JERR_ARITH_NOTIMPL: i32 = 1;
pub const JERR_BAD_ALIGN_TYPE: i32 = 2;
pub const JERR_BAD_ALLOC_CHUNK: i32 = 3;
pub const JERR_BAD_BUFFER_MODE: i32 = 4;
pub const JERR_BAD_COMPONENT_ID: i32 = 5;
pub const JERR_BAD_DCT_COEF: i32 = 6;
pub const JERR_BAD_DCTSIZE: i32 = 7;
pub const JERR_BAD_HUFF_TABLE: i32 = 8;
pub const JERR_BAD_IN_COLORSPACE: i32 = 9;
pub const JERR_BAD_J_COLORSPACE: i32 = 10;
pub const JERR_BAD_LENGTH: i32 = 11;
pub const JERR_BAD_LIB_VERSION: i32 = 12;
pub const JERR_BAD_MCU_SIZE: i32 = 13;
pub const JERR_BAD_POOL_ID: i32 = 14;
pub const JERR_BAD_PRECISION: i32 = 15;
pub const JERR_BAD_PROGRESSION: i32 = 16;
pub const JERR_BAD_PROG_SCRIPT: i32 = 17;
pub const JERR_BAD_SAMPLING: i32 = 18;
pub const JERR_BAD_SCAN_SCRIPT: i32 = 19;
pub const JERR_BAD_STATE: i32 = 20;
pub const JERR_BAD_STRUCT_SIZE: i32 = 21;
pub const JERR_BAD_VIRTUAL_ACCESS: i32 = 22;
pub const JERR_BUFFER_SIZE: i32 = 23;
pub const JERR_CANT_SUSPEND: i32 = 24;
pub const JERR_CCIR601_NOTIMPL: i32 = 25;
pub const JERR_COMPONENT_COUNT: i32 = 26;
pub const JERR_CONVERSION_NOTIMPL: i32 = 27;
pub const JERR_DAC_INDEX: i32 = 28;
pub const JERR_DAC_VALUE: i32 = 29;
pub const JERR_DHT_INDEX: i32 = 30;
pub const JERR_DQT_INDEX: i32 = 31;
pub const JERR_EMPTY_IMAGE: i32 = 32;
pub const JERR_EMS_READ: i32 = 33;
pub const JERR_EMS_WRITE: i32 = 34;
pub const JERR_EOI_EXPECTED: i32 = 35;
pub const JERR_FILE_READ: i32 = 36;
pub const JERR_FILE_WRITE: i32 = 37;
pub const JERR_FRACT_SAMPLE_NOTIMPL: i32 = 38;
pub const JERR_HUFF_CLEN_OVERFLOW: i32 = 39;
pub const JERR_HUFF_MISSING_CODE: i32 = 40;
pub const JERR_IMAGE_TOO_BIG: i32 = 41;
pub const JERR_INPUT_EMPTY: i32 = 42;
pub const JERR_INPUT_EOF: i32 = 43;
pub const JERR_MISMATCHED_QUANT_TABLE: i32 = 44;
pub const JERR_MISSING_DATA: i32 = 45;
pub const JERR_MODE_CHANGE: i32 = 46;
pub const JERR_NOTIMPL: i32 = 47;
pub const JERR_NOT_COMPILED: i32 = 48;
pub const JERR_NO_BACKING_STORE: i32 = 49;
pub const JERR_NO_HUFF_TABLE: i32 = 50;
pub const JERR_NO_IMAGE: i32 = 51;
pub const JERR_NO_QUANT_TABLE: i32 = 52;
pub const JERR_NO_SOI: i32 = 53;
pub const JERR_OUT_OF_MEMORY: i32 = 54;
pub const JERR_QUANT_COMPONENTS: i32 = 55;
pub const JERR_QUANT_FEW_COLORS: i32 = 56;
pub const JERR_QUANT_MANY_COLORS: i32 = 57;
pub const JERR_SOF_DUPLICATE: i32 = 58;
pub const JERR_SOF_NO_SOS: i32 = 59;
pub const JERR_SOF_UNSUPPORTED: i32 = 60;
pub const JERR_SOI_DUPLICATE: i32 = 61;
pub const JERR_SOS_NO_SOF: i32 = 62;
pub const JERR_TFILE_CREATE: i32 = 63;
pub const JERR_TFILE_READ: i32 = 64;
pub const JERR_TFILE_SEEK: i32 = 65;
pub const JERR_TFILE_WRITE: i32 = 66;
pub const JERR_TOO_LITTLE_DATA: i32 = 67;
pub const JERR_UNKNOWN_MARKER: i32 = 68;
pub const JERR_VIRTUAL_BUG: i32 = 69;
pub const JERR_WIDTH_OVERFLOW: i32 = 70;
pub const JERR_XMS_READ: i32 = 71;
pub const JERR_XMS_WRITE: i32 = 72;
pub const JMSG_COPYRIGHT: i32 = 73;
pub const JMSG_VERSION: i32 = 74;
pub const JTRC_16BIT_TABLES: i32 = 75;
pub const JTRC_ADOBE: i32 = 76;
pub const JTRC_APP0: i32 = 77;
pub const JTRC_APP14: i32 = 78;
pub const JTRC_DAC: i32 = 79;
pub const JTRC_DHT: i32 = 80;
pub const JTRC_DQT: i32 = 81;
pub const JTRC_DRI: i32 = 82;
pub const JTRC_EMS_CLOSE: i32 = 83;
pub const JTRC_EMS_OPEN: i32 = 84;
pub const JTRC_EOI: i32 = 85;
pub const JTRC_HUFFBITS: i32 = 86;
pub const JTRC_JFIF: i32 = 87;
pub const JTRC_JFIF_BADTHUMBNAILSIZE: i32 = 88;
pub const JTRC_JFIF_EXTENSION: i32 = 89;
pub const JTRC_JFIF_THUMBNAIL: i32 = 90;
pub const JTRC_MISC_MARKER: i32 = 91;
pub const JTRC_PARMLESS_MARKER: i32 = 92;
pub const JTRC_QUANTVALS: i32 = 93;
pub const JTRC_QUANT_3_NCOLORS: i32 = 94;
pub const JTRC_QUANT_NCOLORS: i32 = 95;
pub const JTRC_QUANT_SELECTED: i32 = 96;
pub const JTRC_RECOVERY_ACTION: i32 = 97;
pub const JTRC_RST: i32 = 98;
pub const JTRC_SMOOTH_NOTIMPL: i32 = 99;
pub const JTRC_SOF: i32 = 100;
pub const JTRC_SOF_COMPONENT: i32 = 101;
pub const JTRC_SOI: i32 = 102;
pub const JTRC_SOS: i32 = 103;
pub const JTRC_SOS_COMPONENT: i32 = 104;
pub const JTRC_SOS_PARAMS: i32 = 105;
pub const JTRC_TFILE_CLOSE: i32 = 106;
pub const JTRC_TFILE_OPEN: i32 = 107;
pub const JTRC_THUMB_JPEG: i32 = 108;
pub const JTRC_THUMB_PALETTE: i32 = 109;
pub const JTRC_THUMB_RGB: i32 = 110;
pub const JTRC_UNKNOWN_IDS: i32 = 111;
pub const JTRC_XMS_CLOSE: i32 = 112;
pub const JTRC_XMS_OPEN: i32 = 113;
pub const JWRN_ADOBE_XFORM: i32 = 114;
pub const JWRN_BOGUS_PROGRESSION: i32 = 115;
pub const JWRN_EXTRANEOUS_DATA: i32 = 116;
pub const JWRN_HIT_MARKER: i32 = 117;
pub const JWRN_HUFF_BAD_CODE: i32 = 118;
pub const JWRN_JFIF_MAJOR: i32 = 119;
pub const JWRN_JPEG_EOF: i32 = 120;
pub const JWRN_MUST_RESYNC: i32 = 121;
pub const JWRN_NOT_SEQUENTIAL: i32 = 122;
pub const JWRN_TOO_MUCH_DATA: i32 = 123;
pub const JMSG_LASTMSGCODE: i32 = 124;

/// The message strings, NUL-terminated, in code order.
pub static MESSAGES: [&[u8]; 124] = [
    b"Bogus message code %d\0",
    b"Sorry, there are legal restrictions on arithmetic coding\0",
    b"ALIGN_TYPE is wrong, please fix\0",
    b"MAX_ALLOC_CHUNK is wrong, please fix\0",
    b"Bogus buffer control mode\0",
    b"Invalid component ID %d in SOS\0",
    b"DCT coefficient out of range\0",
    b"IDCT output block size %d not supported\0",
    b"Bogus Huffman table definition\0",
    b"Bogus input colorspace\0",
    b"Bogus JPEG colorspace\0",
    b"Bogus marker length\0",
    b"Wrong JPEG library version: library is %d, caller expects %d\0",
    b"Sampling factors too large for interleaved scan\0",
    b"Invalid memory pool code %d\0",
    b"Unsupported JPEG data precision %d\0",
    b"Invalid progressive parameters Ss=%d Se=%d Ah=%d Al=%d\0",
    b"Invalid progressive parameters at scan script entry %d\0",
    b"Bogus sampling factors\0",
    b"Invalid scan script at entry %d\0",
    b"Improper call to JPEG library in state %d\0",
    b"JPEG parameter struct mismatch: library thinks size is %u, caller expects %u\0",
    b"Bogus virtual array access\0",
    b"Buffer passed to JPEG library is too small\0",
    b"Suspension not allowed here\0",
    b"CCIR601 sampling not implemented yet\0",
    b"Too many color components: %d, max %d\0",
    b"Unsupported color conversion request\0",
    b"Bogus DAC index %d\0",
    b"Bogus DAC value 0x%x\0",
    b"Bogus DHT index %d\0",
    b"Bogus DQT index %d\0",
    b"Empty JPEG image (DNL not supported)\0",
    b"Read from EMS failed\0",
    b"Write to EMS failed\0",
    b"Didn't expect more than one scan\0",
    b"Input file read error\0",
    b"Output file write error --- out of disk space?\0",
    b"Fractional sampling not implemented yet\0",
    b"Huffman code size table overflow\0",
    b"Missing Huffman code table entry\0",
    b"Maximum supported image dimension is %u pixels\0",
    b"Empty input file\0",
    b"Premature end of input file\0",
    b"Cannot transcode due to multiple use of quantization table %d\0",
    b"Scan script does not transmit all data\0",
    b"Invalid color quantization mode change\0",
    b"Not implemented yet\0",
    b"Requested feature was omitted at compile time\0",
    b"Backing store not supported\0",
    b"Huffman table 0x%02x was not defined\0",
    b"JPEG datastream contains no image\0",
    b"Quantization table 0x%02x was not defined\0",
    b"Not a JPEG file: starts with 0x%02x 0x%02x\0",
    b"Insufficient memory (case %d)\0",
    b"Cannot quantize more than %d color components\0",
    b"Cannot quantize to fewer than %d colors\0",
    b"Cannot quantize to more than %d colors\0",
    b"Invalid JPEG file structure: two SOF markers\0",
    b"Invalid JPEG file structure: missing SOS marker\0",
    b"Unsupported JPEG process: SOF type 0x%02x\0",
    b"Invalid JPEG file structure: two SOI markers\0",
    b"Invalid JPEG file structure: SOS before SOF\0",
    b"Failed to create temporary file %s\0",
    b"Read failed on temporary file\0",
    b"Seek failed on temporary file\0",
    b"Write failed on temporary file --- out of disk space?\0",
    b"Application transferred too few scanlines\0",
    b"Unsupported marker type 0x%02x\0",
    b"Virtual array controller messed up\0",
    b"Image too wide for this implementation\0",
    b"Read from XMS failed\0",
    b"Write to XMS failed\0",
    b"Copyright (C) 1998, Thomas G. Lane\0",
    b"6b  27-Mar-1998\0",
    b"Caution: quantization tables are too coarse for baseline JPEG\0",
    b"Adobe APP14 marker: version %d, flags 0x%04x 0x%04x, transform %d\0",
    b"Unknown APP0 marker (not JFIF), length %u\0",
    b"Unknown APP14 marker (not Adobe), length %u\0",
    b"Define Arithmetic Table 0x%02x: 0x%02x\0",
    b"Define Huffman Table 0x%02x\0",
    b"Define Quantization Table %d  precision %d\0",
    b"Define Restart Interval %u\0",
    b"Freed EMS handle %u\0",
    b"Obtained EMS handle %u\0",
    b"End Of Image\0",
    b"        %3d %3d %3d %3d %3d %3d %3d %3d\0",
    b"JFIF APP0 marker: version %d.%02d, density %dx%d  %d\0",
    b"Warning: thumbnail image size does not match data length %u\0",
    b"JFIF extension marker: type 0x%02x, length %u\0",
    b"    with %d x %d thumbnail image\0",
    b"Miscellaneous marker 0x%02x, length %u\0",
    b"Unexpected marker 0x%02x\0",
    b"        %4u %4u %4u %4u %4u %4u %4u %4u\0",
    b"Quantizing to %d = %d*%d*%d colors\0",
    b"Quantizing to %d colors\0",
    b"Selected %d colors for quantization\0",
    b"At marker 0x%02x, recovery action %d\0",
    b"RST%d\0",
    b"Smoothing not supported with nonstandard sampling ratios\0",
    b"Start Of Frame 0x%02x: width=%u, height=%u, components=%d\0",
    b"    Component %d: %dhx%dv q=%d\0",
    b"Start of Image\0",
    b"Start Of Scan: %d components\0",
    b"    Component %d: dc=%d ac=%d\0",
    b"  Ss=%d, Se=%d, Ah=%d, Al=%d\0",
    b"Closed temporary file %s\0",
    b"Opened temporary file %s\0",
    b"JFIF extension marker: JPEG-compressed thumbnail image, length %u\0",
    b"JFIF extension marker: palette thumbnail image, length %u\0",
    b"JFIF extension marker: RGB thumbnail image, length %u\0",
    b"Unrecognized component IDs %d %d %d, assuming YCbCr\0",
    b"Freed XMS handle %u\0",
    b"Obtained XMS handle %u\0",
    b"Unknown Adobe color transform code %d\0",
    b"Inconsistent progression sequence for component %d coefficient %d\0",
    b"Corrupt JPEG data: %u extraneous bytes before marker 0x%02x\0",
    b"Corrupt JPEG data: premature end of data segment\0",
    b"Corrupt JPEG data: bad Huffman code\0",
    b"Warning: unknown JFIF revision number %d.%02d\0",
    b"Premature end of JPEG file\0",
    b"Corrupt JPEG data: found marker 0x%02x instead of RST%d\0",
    b"Invalid SOS parameters for sequential JPEG\0",
    b"Application transferred too many scanlines\0",
];
