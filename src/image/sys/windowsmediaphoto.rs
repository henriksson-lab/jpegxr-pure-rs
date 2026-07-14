// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::jxrgluelib::jxrglue::COLORFORMAT;
use crate::{Bool, CccOpaque, CccTodo, ERR, I8, U32, U8};

pub type ORIENTATION = libc::c_int;
pub type BITDEPTH = libc::c_int;
pub type BITSTREAMFORMAT = libc::c_int;
pub type SUBBAND = libc::c_int;

pub const BD_SHORT: BITDEPTH = 0;
pub const BD_LONG: BITDEPTH = 1;
pub const BD_MAX: BITDEPTH = 2;

pub const O_NONE: ORIENTATION = 0;
pub const O_FLIPV: ORIENTATION = 1;
pub const O_FLIPH: ORIENTATION = 2;
pub const O_FLIPVH: ORIENTATION = 3;
pub const O_RCW: ORIENTATION = 4;
pub const O_RCW_FLIPV: ORIENTATION = 5;
pub const O_RCW_FLIPH: ORIENTATION = 6;
pub const O_RCW_FLIPVH: ORIENTATION = 7;
pub const O_MAX: ORIENTATION = 8;

pub const SPATIAL: BITSTREAMFORMAT = 0;
pub const FREQUENCY: BITSTREAMFORMAT = 1;

pub type OVERLAP = libc::c_int;
pub const OL_NONE: OVERLAP = 0;
pub const OL_ONE: OVERLAP = 1;
pub const OL_TWO: OVERLAP = 2;
pub const OL_MAX: OVERLAP = 3;

pub const SB_ALL: SUBBAND = 0;
pub const SB_NO_FLEXBITS: SUBBAND = 1;
pub const SB_NO_HIGHPASS: SUBBAND = 2;
pub const SB_DC_ONLY: SUBBAND = 3;
pub const SB_ISOLATED: SUBBAND = 4;
pub const SB_MAX: SUBBAND = 5;

pub const LOG_MAX_TILES: U32 = 12;
pub const MAX_TILES: U32 = 1 << LOG_MAX_TILES;

pub type WMPStreamCloseFn = unsafe fn(*mut *mut WMPStream) -> ERR;
pub type WMPStreamEosFn = unsafe fn(*mut WMPStream) -> Bool;
pub type WMPStreamReadFn = unsafe fn(*mut WMPStream, *mut libc::c_void, usize) -> ERR;
pub type WMPStreamWriteFn = unsafe fn(*mut WMPStream, *const libc::c_void, usize) -> ERR;
pub type WMPStreamSetPosFn = unsafe fn(*mut WMPStream, usize) -> ERR;
pub type WMPStreamGetPosFn = unsafe fn(*mut WMPStream, *mut usize) -> ERR;

#[repr(C)]
#[derive(Copy, Clone)]
pub union WMPStreamState {
    pub file: tagFile,
    pub buf: tagBuf,
    pub pvObj: *mut libc::c_void,
}

/// Original struct: `WMPStream` at `original/jxrlib/image/sys/windowsmediaphoto.h:282`.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMPStream {
    pub state: WMPStreamState,
    pub fMem: Bool,
    pub Close: Option<WMPStreamCloseFn>,
    pub EOS: Option<WMPStreamEosFn>,
    pub Read: Option<WMPStreamReadFn>,
    pub Write: Option<WMPStreamWriteFn>,
    pub SetPos: Option<WMPStreamSetPosFn>,
    pub GetPos: Option<WMPStreamGetPosFn>,
}

/// Original struct: `tagFile` at `original/jxrlib/image/sys/windowsmediaphoto.h:286`.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct tagFile {
    pub pFile: *mut libc::FILE,
}

/// Original struct: `tagBuf` at `original/jxrlib/image/sys/windowsmediaphoto.h:291`.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct tagBuf {
    pub pbBuf: *mut U8,
    pub cbBuf: usize,
    pub cbCur: usize,
    pub cbBufCount: usize,
}

/// Original struct: `tagCWMImageInfo` at `original/jxrlib/image/sys/windowsmediaphoto.h:326`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagCWMImageInfo {
    pub cWidth: usize,
    pub cHeight: usize,
    pub cfColorFormat: libc::c_int,
    pub bdBitDepth: libc::c_int,
    pub cBitsPerUnit: usize,
    pub cLeadingPadding: usize,
    pub bRGB: Bool,
    pub cChromaCenteringX: U8,
    pub cChromaCenteringY: U8,
    pub cROILeftX: usize,
    pub cROIWidth: usize,
    pub cROITopY: usize,
    pub cROIHeight: usize,
    pub bSkipFlexbits: Bool,
    pub cThumbnailWidth: usize,
    pub cThumbnailHeight: usize,
    pub oOrientation: ORIENTATION,
    pub cPostProcStrength: U8,
    pub fPaddedUserBuffer: Bool,
}

/// Original struct: `tagCWMIStrCodecParam` at `original/jxrlib/image/sys/windowsmediaphoto.h:358`.
#[derive(Debug, Clone, Copy)]
pub struct tagCWMIStrCodecParam {
    pub bVerbose: Bool,
    pub uiDefaultQPIndex: U8,
    pub uiDefaultQPIndexYLP: U8,
    pub uiDefaultQPIndexYHP: U8,
    pub uiDefaultQPIndexU: U8,
    pub uiDefaultQPIndexULP: U8,
    pub uiDefaultQPIndexUHP: U8,
    pub uiDefaultQPIndexV: U8,
    pub uiDefaultQPIndexVLP: U8,
    pub uiDefaultQPIndexVHP: U8,
    pub uiDefaultQPIndexAlpha: U8,
    pub cfColorFormat: COLORFORMAT,
    pub bdBitDepth: BITDEPTH,
    pub olOverlap: OVERLAP,
    pub bfBitstreamFormat: BITSTREAMFORMAT,
    pub cChannel: usize,
    pub uAlphaMode: U8,
    pub sbSubband: SUBBAND,
    pub uiTrimFlexBits: U8,
    pub pWStream: *mut WMPStream,
    pub cbStream: usize,
    pub cNumOfSliceMinus1V: U32,
    pub uiTileX: [U32; MAX_TILES as usize],
    pub cNumOfSliceMinus1H: U32,
    pub uiTileY: [U32; MAX_TILES as usize],
    pub nLenMantissaOrShift: U8,
    pub nExpBias: I8,
    pub bBlackWhite: Bool,
    pub bUseHardTileBoundaries: Bool,
    pub bProgressiveMode: Bool,
    pub bYUVData: Bool,
    pub bUnscaledArith: Bool,
    pub fMeasurePerf: Bool,
}

impl Default for tagCWMIStrCodecParam {
    fn default() -> Self {
        Self {
            bVerbose: 0,
            uiDefaultQPIndex: 0,
            uiDefaultQPIndexYLP: 0,
            uiDefaultQPIndexYHP: 0,
            uiDefaultQPIndexU: 0,
            uiDefaultQPIndexULP: 0,
            uiDefaultQPIndexUHP: 0,
            uiDefaultQPIndexV: 0,
            uiDefaultQPIndexVLP: 0,
            uiDefaultQPIndexVHP: 0,
            uiDefaultQPIndexAlpha: 0,
            cfColorFormat: 0,
            bdBitDepth: 0,
            olOverlap: 0,
            bfBitstreamFormat: 0,
            cChannel: 0,
            uAlphaMode: 0,
            sbSubband: 0,
            uiTrimFlexBits: 0,
            pWStream: std::ptr::null_mut(),
            cbStream: 0,
            cNumOfSliceMinus1V: 0,
            uiTileX: [0; MAX_TILES as usize],
            cNumOfSliceMinus1H: 0,
            uiTileY: [0; MAX_TILES as usize],
            nLenMantissaOrShift: 0,
            nExpBias: 0,
            bBlackWhite: 0,
            bUseHardTileBoundaries: 0,
            bProgressiveMode: 0,
            bYUVData: 0,
            bUnscaledArith: 0,
            fMeasurePerf: 0,
        }
    }
}

/// Original struct: `tagCWMImageBufferInfo` at `original/jxrlib/image/sys/windowsmediaphoto.h:409`.
#[derive(Debug, Clone, Copy, Default)]
pub struct tagCWMImageBufferInfo {
    pub pv: *mut libc::c_void,
    pub cLine: usize,
    pub cbStride: usize,
}

/// Original struct: `tagCWMTranscodingParam` at `original/jxrlib/image/sys/windowsmediaphoto.h:472`.
#[derive(Debug, Clone, Default)]
pub struct tagCWMTranscodingParam {
    pub cLeftX: usize,
    pub cWidth: usize,
    pub cTopY: usize,
    pub cHeight: usize,
    pub bfBitstreamFormat: BITSTREAMFORMAT,
    pub uAlphaMode: U8,
    pub sbSubband: SUBBAND,
    pub oOrientation: ORIENTATION,
    pub bIgnoreOverlap: Bool,
}

/// Original struct: `tagCWMDetilingParam` at `original/jxrlib/image/sys/windowsmediaphoto.h:492`.
#[derive(Debug, Clone, Default)]
pub struct tagCWMDetilingParam {
    pub cWidth: CccOpaque,
    pub cHeight: CccOpaque,
    pub cChannel: CccOpaque,
    pub olOverlap: CccOpaque,
    pub bdBitdepth: CccOpaque,
    pub cNumOfSliceMinus1V: CccOpaque,
    pub uiTileX: CccOpaque,
    pub cNumOfSliceMinus1H: CccOpaque,
    pub uiTileY: CccOpaque,
    pub pImage: CccOpaque,
    pub cbStride: CccOpaque,
}
