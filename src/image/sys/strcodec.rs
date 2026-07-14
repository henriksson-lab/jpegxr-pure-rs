// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use super::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMImageBufferInfo, tagCWMImageInfo, WMPStream, MAX_TILES, SB_DC_ONLY,
    SB_NO_FLEXBITS, SB_NO_HIGHPASS, SPATIAL,
};
use crate::image::decode::decode::CWMDecoderParameters;
use crate::image::sys::common::{
    CAdaptiveHuffman, CAdaptiveModel, CCBPModel, CBLK_CHROMAS, NUMVLCTABLES,
};
use crate::image::sys::perf_timer::{PERFTIMERRESULTS, PERFTIMERSTATE};
use crate::image::sys::perf_timer_ansi::perf_timer_get_results;
use crate::image::sys::str_pred_quant::{remap_qp, SHIFTZERO};
use crate::jxrgluelib::jxrglue::{
    BD_1, BD_32S, BITDEPTH_BITS, COLORFORMAT, YUV_420, YUV_422, YUV_444,
};
use crate::{
    Bool, CccOpaque, CccTodo, Int, PixelI, WMP_errBufferOverflow, WMP_errFileIO,
    WMP_errOutOfMemory, WMP_errSuccess, ERR, FALSE, I32, ICERR_ERROR, ICERR_OK, TRUE, U16, U32, U8,
};

pub const PACKETLENGTH: usize = 1 << 12;
pub const MAX_CHANNELS: usize = 16;

pub const dct_index: [[Int; 16]; 3] = [
    [0, 5, 1, 6, 10, 12, 8, 14, 2, 4, 3, 7, 9, 13, 11, 15],
    [0, 5, 1, 6, 10, 12, 8, 14, 2, 4, 3, 7, 9, 13, 11, 15],
    [
        0, 128, 64, 208, 32, 240, 48, 224, 16, 192, 80, 144, 112, 176, 96, 160,
    ],
];
pub const blk_offset: [Int; 16] = [
    0, 64, 16, 80, 128, 192, 144, 208, 32, 96, 48, 112, 160, 224, 176, 240,
];
pub const blk_offset_uv: [Int; 4] = [0, 32, 16, 48];
pub const blk_offset_uv_422: [Int; 8] = [0, 64, 16, 80, 32, 96, 48, 112];

pub const idx_cc: [[U8; 16]; 16] = [
    [
        0x00, 0x01, 0x05, 0x04, 0x40, 0x41, 0x45, 0x44, 0x80, 0x81, 0x85, 0x84, 0xc0, 0xc1, 0xc5,
        0xc4,
    ],
    [
        0x02, 0x03, 0x07, 0x06, 0x42, 0x43, 0x47, 0x46, 0x82, 0x83, 0x87, 0x86, 0xc2, 0xc3, 0xc7,
        0xc6,
    ],
    [
        0x0a, 0x0b, 0x0f, 0x0e, 0x4a, 0x4b, 0x4f, 0x4e, 0x8a, 0x8b, 0x8f, 0x8e, 0xca, 0xcb, 0xcf,
        0xce,
    ],
    [
        0x08, 0x09, 0x0d, 0x0c, 0x48, 0x49, 0x4d, 0x4c, 0x88, 0x89, 0x8d, 0x8c, 0xc8, 0xc9, 0xcd,
        0xcc,
    ],
    [
        0x10, 0x11, 0x15, 0x14, 0x50, 0x51, 0x55, 0x54, 0x90, 0x91, 0x95, 0x94, 0xd0, 0xd1, 0xd5,
        0xd4,
    ],
    [
        0x12, 0x13, 0x17, 0x16, 0x52, 0x53, 0x57, 0x56, 0x92, 0x93, 0x97, 0x96, 0xd2, 0xd3, 0xd7,
        0xd6,
    ],
    [
        0x1a, 0x1b, 0x1f, 0x1e, 0x5a, 0x5b, 0x5f, 0x5e, 0x9a, 0x9b, 0x9f, 0x9e, 0xda, 0xdb, 0xdf,
        0xde,
    ],
    [
        0x18, 0x19, 0x1d, 0x1c, 0x58, 0x59, 0x5d, 0x5c, 0x98, 0x99, 0x9d, 0x9c, 0xd8, 0xd9, 0xdd,
        0xdc,
    ],
    [
        0x20, 0x21, 0x25, 0x24, 0x60, 0x61, 0x65, 0x64, 0xa0, 0xa1, 0xa5, 0xa4, 0xe0, 0xe1, 0xe5,
        0xe4,
    ],
    [
        0x22, 0x23, 0x27, 0x26, 0x62, 0x63, 0x67, 0x66, 0xa2, 0xa3, 0xa7, 0xa6, 0xe2, 0xe3, 0xe7,
        0xe6,
    ],
    [
        0x2a, 0x2b, 0x2f, 0x2e, 0x6a, 0x6b, 0x6f, 0x6e, 0xaa, 0xab, 0xaf, 0xae, 0xea, 0xeb, 0xef,
        0xee,
    ],
    [
        0x28, 0x29, 0x2d, 0x2c, 0x68, 0x69, 0x6d, 0x6c, 0xa8, 0xa9, 0xad, 0xac, 0xe8, 0xe9, 0xed,
        0xec,
    ],
    [
        0x30, 0x31, 0x35, 0x34, 0x70, 0x71, 0x75, 0x74, 0xb0, 0xb1, 0xb5, 0xb4, 0xf0, 0xf1, 0xf5,
        0xf4,
    ],
    [
        0x32, 0x33, 0x37, 0x36, 0x72, 0x73, 0x77, 0x76, 0xb2, 0xb3, 0xb7, 0xb6, 0xf2, 0xf3, 0xf7,
        0xf6,
    ],
    [
        0x3a, 0x3b, 0x3f, 0x3e, 0x7a, 0x7b, 0x7f, 0x7e, 0xba, 0xbb, 0xbf, 0xbe, 0xfa, 0xfb, 0xff,
        0xfe,
    ],
    [
        0x38, 0x39, 0x3d, 0x3c, 0x78, 0x79, 0x7d, 0x7c, 0xb8, 0xb9, 0xbd, 0xbc, 0xf8, 0xf9, 0xfd,
        0xfc,
    ],
];

pub const idx_cc_420: [[U8; 8]; 8] = [
    [0x00, 0x01, 0x05, 0x04, 0x20, 0x21, 0x25, 0x24],
    [0x02, 0x03, 0x07, 0x06, 0x22, 0x23, 0x27, 0x26],
    [0x0a, 0x0b, 0x0f, 0x0e, 0x2a, 0x2b, 0x2f, 0x2e],
    [0x08, 0x09, 0x0d, 0x0c, 0x28, 0x29, 0x2d, 0x2c],
    [0x10, 0x11, 0x15, 0x14, 0x30, 0x31, 0x35, 0x34],
    [0x12, 0x13, 0x17, 0x16, 0x32, 0x33, 0x37, 0x36],
    [0x1a, 0x1b, 0x1f, 0x1e, 0x3a, 0x3b, 0x3f, 0x3e],
    [0x18, 0x19, 0x1d, 0x1c, 0x38, 0x39, 0x3d, 0x3c],
];

/// Original struct: `tagIOContext` at `original/jxrlib/image/sys/strcodec.h:125`.
#[derive(Debug, Clone, Default)]
pub struct tagIOContext {
    pub P0: CccOpaque,
    pub P1: CccOpaque,
    pub P2Info: CccOpaque,
    pub P3: CccOpaque,
}

/// Original struct: `tagMemReadState` at `original/jxrlib/image/sys/strcodec.h:158`.
#[derive(Debug, Clone, Default)]
pub struct tagMemReadState {
    pub pbBuf: CccOpaque,
    pub cbBuf: CccOpaque,
    pub cbCur: CccOpaque,
}

/// Original struct: `tagBitIOInfo` at `original/jxrlib/image/sys/strcodec.h:165`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagBitIOInfo {
    pub uiShadow: U32,
    pub uiAccumulator: U32,
    pub cBitsUsed: U32,
    pub iMask: I32,
    pub pbStart: *mut U8,
    pub pbCurrent: *mut U8,
    pub pWS: *mut WMPStream,
    pub offRef: usize,
}

/// Original struct: `tagCWMIQuantizer` at `original/jxrlib/image/sys/strcodec.h:191`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagCWMIQuantizer {
    pub iIndex: U8,
    pub iQP: I32,
    pub iOffset: I32,
    pub iMan: I32,
    pub iExp: I32,
}

/// Original struct: `tagCWMIMBInfo` at `original/jxrlib/image/sys/strcodec.h:204`.
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct tagCWMIMBInfo {
    pub iBlockDC: [[I32; 16]; MAX_CHANNELS],
    pub iOrientation: I32,
    pub iCBP: [Int; MAX_CHANNELS],
    pub iDiffCBP: [Int; MAX_CHANNELS],
    pub iQIndexLP: U8,
    pub iQIndexHP: U8,
}

pub type ImageDataProc = unsafe fn(*mut CWMImageStrCodec) -> Int;

/// Original struct: `CAdaptiveScan` at `original/jxrlib/image/sys/strcodec.h:218`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CAdaptiveScan {
    pub uTotal: U32,
    pub uScan: U32,
}

/// Original struct: `CCodingContext` at `original/jxrlib/image/sys/strcodec.h:224`.
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct CCodingContext {
    pub m_pIODC: *mut tagBitIOInfo,
    pub m_pIOLP: *mut tagBitIOInfo,
    pub m_pIOAC: *mut tagBitIOInfo,
    pub m_pIOFL: *mut tagBitIOInfo,
    pub m_pAdaptHuffCBPCY: *mut CAdaptiveHuffman,
    pub m_pAdaptHuffCBPCY1: *mut CAdaptiveHuffman,
    pub m_pAHexpt: [*mut CAdaptiveHuffman; NUMVLCTABLES as usize],
    pub m_aScanLowpass: [CAdaptiveScan; 16],
    pub m_aScanHoriz: [CAdaptiveScan; 16],
    pub m_aScanVert: [CAdaptiveScan; 16],
    pub m_aModelAC: CAdaptiveModel,
    pub m_aModelLP: CAdaptiveModel,
    pub m_aModelDC: CAdaptiveModel,
    pub m_iCBPCountZero: Int,
    pub m_iCBPCountMax: Int,
    pub m_aCBPModel: CCBPModel,
    pub m_iTrimFlexBits: Int,
    pub m_bInROI: Bool,
}

/// Original struct: `tagCWMIPredInfo` at `original/jxrlib/image/sys/strcodec.h:260`.
#[derive(Debug, Clone, Default)]
pub struct tagCWMIPredInfo {
    pub iQPIndex: Int,
    pub iCBP: Int,
    pub iDC: PixelI,
    pub iAD: [PixelI; 6],
    pub piAD: *mut PixelI,
}

/// Original struct: `CWMImageStrCodecParameters` at `original/jxrlib/image/sys/strcodec.h:269`.
#[derive(Debug, Clone, Default)]
pub struct CWMImageStrCodecParameters {
    pub cVersion: usize,
    pub cSubVersion: usize,
    pub cfColorFormat: COLORFORMAT,
    pub bRBSwapped: Bool,
    pub bAlphaChannel: Bool,
    pub bScaledArith: Bool,
    pub bIndexTable: Bool,
    pub bTrimFlexbitsFlag: Bool,
    pub bUseHardTileBoundaries: Bool,
    pub cNumChannels: usize,
    pub cExtraPixelsTop: usize,
    pub cExtraPixelsLeft: usize,
    pub cExtraPixelsBottom: usize,
    pub cExtraPixelsRight: usize,
    pub bTranscode: Bool,
    pub uQPMode: U32,
    pub uiQPIndexDC: [U8; MAX_CHANNELS],
    pub uiQPIndexLP: [U8; MAX_CHANNELS],
    pub uiQPIndexHP: [U8; MAX_CHANNELS],
}

/// Original struct: `CWMITile` at `original/jxrlib/image/sys/strcodec.h:291`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CWMITile {
    pub pQuantizerDC: [*mut tagCWMIQuantizer; MAX_CHANNELS],
    pub pQuantizerLP: [*mut tagCWMIQuantizer; MAX_CHANNELS],
    pub pQuantizerHP: [*mut tagCWMIQuantizer; MAX_CHANNELS],
    pub cNumQPLP: U8,
    pub cNumQPHP: U8,
    pub cBitsLP: U8,
    pub cBitsHP: U8,
    pub bUseDC: Bool,
    pub bUseLP: Bool,
    pub cChModeDC: U8,
    pub cChModeLP: [U8; 16],
    pub cChModeHP: [U8; 16],
}

/// Original struct: `tagPostProcInfo` at `original/jxrlib/image/sys/strcodec.h:312`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagPostProcInfo {
    pub iMBDC: Int,
    pub ucMBTexture: U8,
    pub iBlockDC: [[Int; 4]; 4],
    pub ucBlockTexture: [[U8; 4]; 4],
}

/// Original struct: `CWMImageStrCodec` at `original/jxrlib/image/sys/strcodec.h:319`.
#[derive(Debug, Clone, Default)]
pub struct CWMImageStrCodec {
    pub cbStruct: usize,
    pub WMII: tagCWMImageInfo,
    pub WMISCP: tagCWMIStrCodecParam,
    pub WMIBI: tagCWMImageBufferInfo,
    pub MBInfo: tagCWMIMBInfo,
    pub m_param: CWMImageStrCodecParameters,
    pub m_Dparam: *mut CWMDecoderParameters,
    pub cSB: U8,
    pub m_bUVResolutionChange: Bool,
    pub bTileExtraction: Bool,
    pub pIOHeader: *mut tagBitIOInfo,
    pub bUseHardTileBoundaries: Bool,
    pub pInterU: CccOpaque,
    pub pInterV: CccOpaque,
    pub pIndexTable: *mut usize,
    pub cTileRow: usize,
    pub cTileColumn: usize,
    pub m_bCtxLeft: Bool,
    pub m_bCtxTop: Bool,
    pub m_bResetRGITotals: Bool,
    pub m_bResetContext: Bool,
    pub pTile: *mut CWMITile,
    pub m_ppBitIO: *mut *mut tagBitIOInfo,
    pub cNumBitIO: usize,
    pub cHeaderSize: usize,
    pub m_pCodingContext: *mut CCodingContext,
    pub cNumCodingContext: usize,
    pub cNumOfQPIndex: CccOpaque,
    pub cBitsDQUANT: CccOpaque,
    pub cRow: usize,
    pub cColumn: usize,
    pub cmbWidth: usize,
    pub cmbHeight: usize,
    pub cbChannel: usize,
    pub mbX: usize,
    pub mbY: usize,
    pub tileX: usize,
    pub tileY: usize,
    pub bVertTileBoundary: Bool,
    pub bHoriTileBoundary: Bool,
    pub bOneMBLeftVertTB: Bool,
    pub bOneMBRightVertTB: Bool,
    pub iPredBefore: [[PixelI; 2]; 2],
    pub iPredAfter: [[PixelI; 2]; 2],
    pub Load: Option<ImageDataProc>,
    pub Transform: Option<ImageDataProc>,
    pub TransformCenter: Option<ImageDataProc>,
    pub Quantize: Option<ImageDataProc>,
    pub ProcessTopLeft: Option<ImageDataProc>,
    pub ProcessTop: Option<ImageDataProc>,
    pub ProcessTopRight: Option<ImageDataProc>,
    pub ProcessLeft: Option<ImageDataProc>,
    pub ProcessCenter: Option<ImageDataProc>,
    pub ProcessRight: Option<ImageDataProc>,
    pub ProcessBottomLeft: Option<ImageDataProc>,
    pub ProcessBottom: Option<ImageDataProc>,
    pub ProcessBottomRight: Option<ImageDataProc>,
    pub pPlane: [*mut PixelI; MAX_CHANNELS],
    pub a0MBbuffer: [*mut PixelI; MAX_CHANNELS],
    pub a1MBbuffer: [*mut PixelI; MAX_CHANNELS],
    pub p0MBbuffer: [*mut PixelI; MAX_CHANNELS],
    pub p1MBbuffer: [*mut PixelI; MAX_CHANNELS],
    pub pResU: *mut PixelI,
    pub pResV: *mut PixelI,
    pub PredInfo: [*mut tagCWMIPredInfo; MAX_CHANNELS],
    pub PredInfoPrevRow: [*mut tagCWMIPredInfo; MAX_CHANNELS],
    pub pPredInfoMemory: *mut tagCWMIPredInfo,
    pub ppWStream: *mut *mut WMPStream,
    pub ppTempFile: *mut *mut libc::c_char,
    pub m_pNextSC: *mut CWMImageStrCodec,
    pub m_bSecondary: Bool,
    pub m_fMeasurePerf: Bool,
    pub m_ptEndToEndPerf: *mut PERFTIMERSTATE,
    pub m_ptEncDecPerf: *mut PERFTIMERSTATE,
    pub pPostProcInfo: [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
}

/// Original struct: `tagSimpleBitIO` at `original/jxrlib/image/sys/strcodec.h:560`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagSimpleBitIO {
    pub pWS: *mut WMPStream,
    pub cbRead: U32,
    pub bAccumulator: U8,
    pub cBitLeft: U32,
}

/// Original struct: `PacketInfo` at `original/jxrlib/image/sys/strcodec.h:609`.
#[derive(Debug, Clone, Default)]
pub struct PacketInfo {
    pub m_iBand: CccOpaque,
    pub m_iSize: CccOpaque,
    pub m_iOffset: CccOpaque,
    pub m_pNext: CccOpaque,
}

/// Original function: `checkImageBuffer` at `original/jxrlib/image/sys/strcodec.c:96`.
pub unsafe fn check_image_buffer(
    p_sc: *mut CWMImageStrCodec,
    mut c_width: usize,
    mut c_rows: usize,
) -> Int {
    let bd: BITDEPTH_BITS = if (*p_sc).WMISCP.bYUVData != 0 {
        BD_32S
    } else {
        (*p_sc).WMII.bdBitDepth
    };
    let cf: COLORFORMAT = if (*p_sc).WMISCP.bYUVData != 0 {
        (*p_sc).m_param.cfColorFormat
    } else {
        (*p_sc).WMII.cfColorFormat
    };
    let b_less_than_64_bit = std::mem::size_of::<*mut libc::c_void>() < 8;

    if cf == YUV_420 {
        c_rows = (c_rows + 1) / 2;
    }
    if c_rows > (*p_sc).WMIBI.cLine {
        return ICERR_ERROR;
    }

    if cf == YUV_422 || cf == YUV_420 {
        c_width = (c_width + 1) / 2;
    }

    if b_less_than_64_bit && (c_width >> (std::mem::size_of::<usize>() * 8 - 5)) != 0 {
        return ICERR_ERROR;
    }

    let c_bytes = if (*p_sc).WMISCP.bYUVData != 0 {
        c_width
            * std::mem::size_of::<PixelI>()
            * if cf == YUV_420 {
                6
            } else if cf == YUV_422 {
                4
            } else if cf == YUV_444 {
                3
            } else {
                1
            }
    } else if bd == BD_1 {
        ((*p_sc).WMII.cBitsPerUnit * c_width + 7) / 8
    } else {
        ((*p_sc).WMII.cBitsPerUnit + 7) / 8 * c_width
    };

    if c_bytes > (*p_sc).WMIBI.cbStride {
        ICERR_ERROR
    } else {
        ICERR_OK
    }
}

/// Original function: `writeQPIndex` at `original/jxrlib/image/sys/strcodec.c:126`.
pub unsafe fn write_qp_index(pIO: *mut tagBitIOInfo, uiIndex: U8, cBits: U32) {
    if uiIndex == 0 {
        put_bit16(pIO, 1, 1);
    } else {
        put_bit16(pIO, 0, 1);
        put_bit16(pIO, (uiIndex - 1) as U32, cBits);
    }
}

/// Original function: `readQPIndex` at `original/jxrlib/image/sys/strcodec.c:136`.
pub unsafe fn read_qp_index(pIO: *mut tagBitIOInfo, cBits: U32) -> U8 {
    if get_bit16(pIO, 1) != 0 {
        return 0;
    }

    get_bit16(pIO, cBits) as U8 + 1
}

/// Original function: `getTilePos` at `original/jxrlib/image/sys/strcodec.c:144`.
pub unsafe fn get_tile_pos(p_sc: *mut CWMImageStrCodec, mb_x: usize, mb_y: usize) {
    if mb_x == 0 {
        (*p_sc).cTileColumn = 0;
    } else if (*p_sc).cTileColumn < (*p_sc).WMISCP.cNumOfSliceMinus1V as usize
        && mb_x == (*p_sc).WMISCP.uiTileX[(*p_sc).cTileColumn + 1] as usize
    {
        (*p_sc).cTileColumn += 1;
    }

    if mb_y == 0 {
        (*p_sc).cTileRow = 0;
    } else if (*p_sc).cTileRow < (*p_sc).WMISCP.cNumOfSliceMinus1H as usize
        && mb_y == (*p_sc).WMISCP.uiTileY[(*p_sc).cTileRow + 1] as usize
    {
        (*p_sc).cTileRow += 1;
    }

    (*p_sc).m_bCtxLeft = (mb_x == (*p_sc).WMISCP.uiTileX[(*p_sc).cTileColumn] as usize) as i32;
    (*p_sc).m_bCtxTop = (mb_y == (*p_sc).WMISCP.uiTileY[(*p_sc).cTileRow] as usize) as i32;

    (*p_sc).m_bResetRGITotals =
        (((mb_x - (*p_sc).WMISCP.uiTileX[(*p_sc).cTileColumn] as usize) & 0xf) == 0) as i32;
    (*p_sc).m_bResetContext = (*p_sc).m_bResetRGITotals;
    if (*p_sc).cTileColumn == (*p_sc).WMISCP.cNumOfSliceMinus1V as usize {
        if mb_x + 1 == (*p_sc).cmbWidth {
            (*p_sc).m_bResetContext = TRUE;
        }
    } else if mb_x + 1 == (*p_sc).WMISCP.uiTileX[(*p_sc).cTileColumn + 1] as usize {
        (*p_sc).m_bResetContext = TRUE;
    }
}

/// Original function: `initMRPtr` at `original/jxrlib/image/sys/strcodec.c:175`.
pub unsafe fn init_mr_ptr(mut p_sc: *mut CWMImageStrCodec) {
    let jend = if !(*p_sc).m_pNextSC.is_null() { 1 } else { 0 };

    let mut j = 0;
    while j <= jend {
        (*p_sc).p0MBbuffer = (*p_sc).a0MBbuffer;
        (*p_sc).p1MBbuffer = (*p_sc).a1MBbuffer;
        p_sc = (*p_sc).m_pNextSC;
        j += 1;
    }
}

/// Original function: `advanceMRPtr` at `original/jxrlib/image/sys/strcodec.c:186`.
pub unsafe fn advance_mr_ptr(mut p_sc: *mut CWMImageStrCodec) {
    let cf = (*p_sc).m_param.cfColorFormat;
    let cp_chroma = CBLK_CHROMAS[cf as usize] * 16;
    let jend = if !(*p_sc).m_pNextSC.is_null() { 1 } else { 0 };

    debug_assert!((*p_sc).m_bSecondary == FALSE);
    let mut j = 0;
    while j <= jend {
        let mut cp_stride = 16 * 16;
        let mut i = 0;
        while i < (*p_sc).m_param.cNumChannels {
            (*p_sc).pPlane[i] = (*p_sc).p0MBbuffer[i];

            (*p_sc).p0MBbuffer[i] = (*p_sc).p0MBbuffer[i].add(cp_stride as usize);
            (*p_sc).p1MBbuffer[i] = (*p_sc).p1MBbuffer[i].add(cp_stride as usize);

            cp_stride = cp_chroma;
            i += 1;
        }
        p_sc = (*p_sc).m_pNextSC;
        j += 1;
    }
}

/// Original function: `advanceOneMBRow` at `original/jxrlib/image/sys/strcodec.c:208`.
pub unsafe fn advance_one_mb_row(mut p_sc: *mut CWMImageStrCodec) {
    let jend = if !(*p_sc).m_pNextSC.is_null() { 1 } else { 0 };

    let mut j = 0;
    while j <= jend {
        let mut i = 0;
        while i < (*p_sc).m_param.cNumChannels {
            let p_pred_info = (*p_sc).PredInfo[i];
            (*p_sc).PredInfo[i] = (*p_sc).PredInfoPrevRow[i];
            (*p_sc).PredInfoPrevRow[i] = p_pred_info;
            i += 1;
        }
        p_sc = (*p_sc).m_pNextSC;
        j += 1;
    }
}

/// Original function: `swapMRPtr` at `original/jxrlib/image/sys/strcodec.c:223`.
pub unsafe fn swap_mr_ptr(mut p_sc: *mut CWMImageStrCodec) {
    let jend = if !(*p_sc).m_pNextSC.is_null() { 1 } else { 0 };

    let mut j = 0;
    while j <= jend {
        let p_temp = (*p_sc).a0MBbuffer;
        (*p_sc).a0MBbuffer = (*p_sc).a1MBbuffer;
        (*p_sc).a1MBbuffer = p_temp;
        p_sc = (*p_sc).m_pNextSC;
        j += 1;
    }
}

/// Original function: `IDPEmpty` at `original/jxrlib/image/sys/strcodec.c:239`.
pub unsafe fn idp_empty(_pSC: CccOpaque) -> Int {
    ICERR_OK
}

/// Original function: `WMPAlloc` at `original/jxrlib/image/sys/strcodec.c:246`.
pub unsafe fn wmp_alloc(ppv: *mut *mut libc::c_void, cb: usize) -> ERR {
    *ppv = libc::calloc(1, cb);
    if (*ppv).is_null() {
        WMP_errOutOfMemory
    } else {
        WMP_errSuccess
    }
}

/// Original function: `WMPFree` at `original/jxrlib/image/sys/strcodec.c:252`.
pub unsafe fn wmp_free(ppv: *mut *mut libc::c_void) -> ERR {
    if !(*ppv).is_null() {
        libc::free(*ppv);
        *ppv = std::ptr::null_mut();
    }
    WMP_errSuccess
}

/// Original function: `CreateWS_File` at `original/jxrlib/image/sys/strcodec.c:266`.
pub unsafe fn create_ws_file(
    ppWS: *mut *mut WMPStream,
    szFilename: *const libc::c_char,
    szMode: *const libc::c_char,
) -> ERR {
    let err = wmp_alloc(
        ppWS.cast::<*mut libc::c_void>(),
        std::mem::size_of::<WMPStream>(),
    );
    if err < 0 {
        return err;
    }
    let pWS = *ppWS;

    (*pWS).Close = Some(close_ws_file);
    (*pWS).EOS = Some(eos_ws_file);
    (*pWS).Read = Some(read_ws_file);
    (*pWS).Write = Some(write_ws_file);
    (*pWS).SetPos = Some(set_pos_ws_file);
    (*pWS).GetPos = Some(get_pos_ws_file);

    (*pWS).state.file.pFile = libc::fopen(szFilename, szMode);
    if (*pWS).state.file.pFile.is_null() {
        return WMP_errFileIO;
    }

    err
}

/// Original function: `CloseWS_File` at `original/jxrlib/image/sys/strcodec.c:295`.
pub unsafe fn close_ws_file(ppWS: *mut *mut WMPStream) -> ERR {
    let err: ERR;
    let pWS = *ppWS;

    libc::fclose((*pWS).state.file.pFile);
    err = wmp_free(ppWS.cast::<*mut libc::c_void>());
    if err < 0 {
        return err;
    }

    err
}

/// Original function: `EOSWS_File` at `original/jxrlib/image/sys/strcodec.c:307`.
pub unsafe fn eos_ws_file(pWS: *mut WMPStream) -> Bool {
    libc::feof((*pWS).state.file.pFile)
}

/// Original function: `ReadWS_File` at `original/jxrlib/image/sys/strcodec.c:312`.
pub unsafe fn read_ws_file(pWS: *mut WMPStream, pv: *mut libc::c_void, cb: usize) -> ERR {
    if libc::fread(pv, cb, 1, (*pWS).state.file.pFile) == 1 {
        WMP_errSuccess
    } else {
        WMP_errFileIO
    }
}

/// Original function: `WriteWS_File` at `original/jxrlib/image/sys/strcodec.c:319`.
pub unsafe fn write_ws_file(pWS: *mut WMPStream, pv: *const libc::c_void, cb: usize) -> ERR {
    let mut err = WMP_errSuccess;

    if cb != 0 && libc::fwrite(pv, cb, 1, (*pWS).state.file.pFile) != 1 {
        err = WMP_errFileIO;
    }

    err
}

/// Original function: `SetPosWS_File` at `original/jxrlib/image/sys/strcodec.c:332`.
pub unsafe fn set_pos_ws_file(pWS: *mut WMPStream, offPos: usize) -> ERR {
    let mut err = WMP_errSuccess;

    if libc::fseek(
        (*pWS).state.file.pFile,
        offPos as libc::c_long,
        libc::SEEK_SET,
    ) != 0
    {
        err = WMP_errFileIO;
    }

    err
}

/// Original function: `GetPosWS_File` at `original/jxrlib/image/sys/strcodec.c:342`.
pub unsafe fn get_pos_ws_file(pWS: *mut WMPStream, poffPos: *mut usize) -> ERR {
    let mut err = WMP_errSuccess;

    let lOff = libc::ftell((*pWS).state.file.pFile);
    if lOff == -1 {
        err = WMP_errFileIO;
    } else {
        *poffPos = lOff as usize;
    }

    err
}

/// Original function: `CreateWS_Memory` at `original/jxrlib/image/sys/strcodec.c:355`.
pub unsafe fn create_ws_memory(ppWS: *mut *mut WMPStream, pv: *mut libc::c_void, cb: usize) -> ERR {
    let err = wmp_alloc(
        ppWS.cast::<*mut libc::c_void>(),
        std::mem::size_of::<WMPStream>(),
    );
    if err < 0 {
        return err;
    }

    let pWS = *ppWS;
    (*pWS).state.buf.pbBuf = pv.cast::<u8>();
    (*pWS).state.buf.cbBuf = cb;
    (*pWS).state.buf.cbCur = 0;

    (*pWS).Close = Some(close_ws_memory);
    (*pWS).EOS = Some(eos_ws_memory);
    (*pWS).Read = Some(read_ws_memory);
    (*pWS).Write = Some(write_ws_memory);
    (*pWS).SetPos = Some(set_pos_ws_memory);
    (*pWS).GetPos = Some(get_pos_ws_memory);

    err
}

/// Original function: `CloseWS_Memory` at `original/jxrlib/image/sys/strcodec.c:380`.
pub unsafe fn close_ws_memory(ppWS: *mut *mut WMPStream) -> ERR {
    wmp_free(ppWS.cast::<*mut libc::c_void>())
}

/// Original function: `EOSWS_Memory` at `original/jxrlib/image/sys/strcodec.c:390`.
pub unsafe fn eos_ws_memory(pWS: *mut WMPStream) -> Bool {
    if (*pWS).state.buf.cbBuf <= (*pWS).state.buf.cbCur {
        TRUE
    } else {
        FALSE
    }
}

/// Original function: `ReadWS_Memory` at `original/jxrlib/image/sys/strcodec.c:395`.
pub unsafe fn read_ws_memory(pWS: *mut WMPStream, pv: *mut libc::c_void, mut cb: usize) -> ERR {
    let err = WMP_errSuccess;

    if (*pWS).state.buf.cbBuf < (*pWS).state.buf.cbCur {
        return err;
    }

    let Some(end) = (*pWS).state.buf.cbCur.checked_add(cb) else {
        return WMP_errBufferOverflow;
    };
    if (*pWS).state.buf.cbBuf < end {
        cb = (*pWS).state.buf.cbBuf - (*pWS).state.buf.cbCur;
    }

    if cb != 0 {
        std::ptr::copy_nonoverlapping(
            (*pWS).state.buf.pbBuf.add((*pWS).state.buf.cbCur),
            pv.cast::<u8>(),
            cb,
        );
    }
    (*pWS).state.buf.cbCur += cb;

    err
}

/// Original function: `WriteWS_Memory` at `original/jxrlib/image/sys/strcodec.c:416`.
pub unsafe fn write_ws_memory(pWS: *mut WMPStream, pv: *const libc::c_void, cb: usize) -> ERR {
    let Some(end) = (*pWS).state.buf.cbCur.checked_add(cb) else {
        return WMP_errBufferOverflow;
    };
    if (*pWS).state.buf.cbBuf < end {
        return WMP_errBufferOverflow;
    }

    if cb != 0 {
        std::ptr::copy_nonoverlapping(
            pv.cast::<u8>(),
            (*pWS).state.buf.pbBuf.add((*pWS).state.buf.cbCur),
            cb,
        );
    }
    (*pWS).state.buf.cbCur += cb;

    WMP_errSuccess
}

/// Original function: `SetPosWS_Memory` at `original/jxrlib/image/sys/strcodec.c:430`.
pub unsafe fn set_pos_ws_memory(pWS: *mut WMPStream, offPos: usize) -> ERR {
    (*pWS).state.buf.cbCur = offPos;
    WMP_errSuccess
}

/// Original function: `GetPosWS_Memory` at `original/jxrlib/image/sys/strcodec.c:443`.
pub unsafe fn get_pos_ws_memory(pWS: *mut WMPStream, poffPos: *mut usize) -> ERR {
    *poffPos = (*pWS).state.buf.cbCur;
    WMP_errSuccess
}

/// Original function: `CreateWS_List` at `original/jxrlib/image/sys/strcodec.c:455`.
pub unsafe fn create_ws_list(ppWS: *mut *mut WMPStream) -> ERR {
    let err = wmp_alloc(
        ppWS.cast::<*mut libc::c_void>(),
        std::mem::size_of::<WMPStream>() + PACKETLENGTH + std::mem::size_of::<*mut libc::c_void>(),
    );
    if err != WMP_errSuccess {
        return err;
    }
    let pWS = *ppWS;

    (*pWS).state.buf.pbBuf = pWS
        .cast::<U8>()
        .add(std::mem::size_of::<WMPStream>() + std::mem::size_of::<*mut libc::c_void>());
    std::ptr::write(
        (*pWS)
            .state
            .buf
            .pbBuf
            .sub(std::mem::size_of::<*mut libc::c_void>())
            .cast::<*mut libc::c_void>(),
        std::ptr::null_mut(),
    );
    (*pWS).state.buf.cbBuf = PACKETLENGTH;
    (*pWS).state.buf.cbCur = 0;
    (*pWS).state.buf.cbBufCount = 0;

    (*pWS).Close = Some(close_ws_list);
    (*pWS).EOS = None;
    (*pWS).Read = Some(read_ws_list);
    (*pWS).Write = Some(write_ws_list);
    (*pWS).SetPos = Some(set_pos_ws_list);
    (*pWS).GetPos = Some(get_pos_ws_list);

    err
}

/// Original function: `CloseWS_List` at `original/jxrlib/image/sys/strcodec.c:485`.
pub unsafe fn close_ws_list(ppWS: *mut *mut WMPStream) -> ERR {
    let mut err: ERR;

    if !ppWS.is_null() {
        let mut pBuf = (*ppWS).add(1).cast::<U8>();
        let mut pNext = *(pBuf.cast::<*mut U8>());
        while !pNext.is_null() {
            pBuf = pNext;
            pNext = *(pBuf.cast::<*mut U8>());
            err = wmp_free(std::ptr::addr_of_mut!(pBuf).cast::<*mut libc::c_void>());
            if err != WMP_errSuccess {
                return err;
            }
        }
    }
    err = wmp_free(ppWS.cast::<*mut libc::c_void>());
    if err != WMP_errSuccess {
        return err;
    }

    err
}

/// Original function: `ReadWS_List` at `original/jxrlib/image/sys/strcodec.c:506`.
pub unsafe fn read_ws_list(pWS: *mut WMPStream, mut pv: *mut libc::c_void, mut cb: usize) -> ERR {
    let err = WMP_errSuccess;

    let Some(end) = (*pWS).state.buf.cbCur.checked_add(cb) else {
        return WMP_errBufferOverflow;
    };
    if end < (*pWS).state.buf.cbCur {
        return WMP_errBufferOverflow;
    }
    let logical_end = (*pWS)
        .state
        .buf
        .cbCur
        .wrapping_add(PACKETLENGTH.wrapping_mul((*pWS).state.buf.cbBufCount))
        .wrapping_add(cb);
    if (*pWS).state.buf.cbBuf < logical_end {
        cb = (*pWS)
            .state
            .buf
            .cbBuf
            .wrapping_sub((*pWS).state.buf.cbCur)
            .wrapping_sub(PACKETLENGTH.wrapping_mul((*pWS).state.buf.cbBufCount));
    }

    while cb != 0 {
        let mut cl = PACKETLENGTH - (*pWS).state.buf.cbCur;
        if cl > cb {
            cl = cb;
        }
        std::ptr::copy_nonoverlapping(
            (*pWS).state.buf.pbBuf.add((*pWS).state.buf.cbCur),
            pv.cast::<U8>(),
            cl,
        );
        (*pWS).state.buf.cbCur += cl;
        pv = pv.cast::<U8>().add(cl).cast::<libc::c_void>();
        cb -= cl;
        if (*pWS).state.buf.cbCur == PACKETLENGTH {
            let pNext = *((*pWS)
                .state
                .buf
                .pbBuf
                .sub(std::mem::size_of::<*mut libc::c_void>())
                .cast::<*mut U8>());
            (*pWS).state.buf.pbBuf = pNext.add(std::mem::size_of::<*mut libc::c_void>());
            (*pWS).state.buf.cbCur = 0;
            (*pWS).state.buf.cbBufCount += 1;
        }
    }

    err
}

/// Original function: `WriteWS_List` at `original/jxrlib/image/sys/strcodec.c:537`.
pub unsafe fn write_ws_list(
    pWS: *mut WMPStream,
    mut pv: *const libc::c_void,
    mut cb: usize,
) -> ERR {
    let mut err = WMP_errSuccess;

    let Some(end) = (*pWS).state.buf.cbCur.checked_add(cb) else {
        return WMP_errBufferOverflow;
    };
    if end < (*pWS).state.buf.cbCur {
        return WMP_errBufferOverflow;
    }
    if (*pWS).state.buf.cbBuf < (*pWS).state.buf.cbCur + cb {
        return WMP_errBufferOverflow;
    }

    while cb != 0 {
        let mut cl = PACKETLENGTH - (*pWS).state.buf.cbCur;
        if cl > cb {
            cl = cb;
        }
        std::ptr::copy_nonoverlapping(
            pv.cast::<U8>(),
            (*pWS).state.buf.pbBuf.add((*pWS).state.buf.cbCur),
            cl,
        );
        (*pWS).state.buf.cbCur += cl;
        pv = pv.cast::<U8>().add(cl).cast::<libc::c_void>();
        cb -= cl;
        if (*pWS).state.buf.cbCur == PACKETLENGTH {
            let mut pBuf: *mut U8 = std::ptr::null_mut();
            let pPtrLoc = (*pWS)
                .state
                .buf
                .pbBuf
                .sub(std::mem::size_of::<*mut libc::c_void>())
                .cast::<*mut libc::c_void>();
            err = wmp_alloc(
                std::ptr::addr_of_mut!(pBuf).cast::<*mut libc::c_void>(),
                PACKETLENGTH + std::mem::size_of::<*mut libc::c_void>(),
            );
            if err != WMP_errSuccess {
                return err;
            }
            *pPtrLoc = pBuf.cast::<libc::c_void>();
            (*pWS).state.buf.pbBuf = pBuf.add(std::mem::size_of::<*mut libc::c_void>());
            (*pWS).state.buf.cbBuf += PACKETLENGTH;
            std::ptr::write(pBuf.cast::<*mut libc::c_void>(), std::ptr::null_mut());
            (*pWS).state.buf.cbCur = 0;
            (*pWS).state.buf.cbBufCount += 1;
        }
    }

    err
}

/// Original function: `SetPosWS_List` at `original/jxrlib/image/sys/strcodec.c:571`.
pub unsafe fn set_pos_ws_list(pWS: *mut WMPStream, mut offPos: usize) -> ERR {
    let err = WMP_errSuccess;

    let mut pBuf = pWS.add(1).cast::<U8>();
    (*pWS).state.buf.cbCur = 0;
    (*pWS).state.buf.cbBufCount = 0;

    while offPos >= PACKETLENGTH && !pBuf.is_null() {
        pBuf = *(pBuf.cast::<*mut U8>());
        offPos -= PACKETLENGTH;
        (*pWS).state.buf.cbBufCount += 1;
    }

    if pBuf.is_null() {
        return err;
    }

    (*pWS).state.buf.cbCur = offPos;
    (*pWS).state.buf.pbBuf = pBuf.add(std::mem::size_of::<*mut libc::c_void>());

    err
}

/// Original function: `GetPosWS_List` at `original/jxrlib/image/sys/strcodec.c:597`.
pub unsafe fn get_pos_ws_list(pWS: *mut WMPStream, poffPos: *mut usize) -> ERR {
    *poffPos = (*pWS).state.buf.cbCur + PACKETLENGTH * (*pWS).state.buf.cbBufCount;

    WMP_errSuccess
}

/// Original function: `attach_SB` at `original/jxrlib/image/sys/strcodec.c:608`.
pub unsafe fn attach_sb(pSB: *mut tagSimpleBitIO, pWS: *mut WMPStream) -> ERR {
    (*pSB).pWS = pWS;
    (*pSB).cbRead = 0;
    (*pSB).bAccumulator = 0;
    (*pSB).cBitLeft = 0;

    WMP_errSuccess
}

/// Original function: `getBit32_SB` at `original/jxrlib/image/sys/strcodec.c:619`.
pub unsafe fn get_bit32_sb(pSB: *mut tagSimpleBitIO, mut cBits: U32) -> U32 {
    let mut rc: U32 = 0;

    while (*pSB).cBitLeft < cBits {
        rc <<= (*pSB).cBitLeft;
        rc |= ((*pSB).bAccumulator as U32) >> (8 - (*pSB).cBitLeft);

        cBits -= (*pSB).cBitLeft;

        ((*(*pSB).pWS).Read.unwrap_unchecked())(
            (*pSB).pWS,
            std::ptr::addr_of_mut!((*pSB).bAccumulator).cast::<libc::c_void>(),
            1,
        );
        (*pSB).cbRead += 1;
        (*pSB).cBitLeft = 8;
    }

    rc <<= cBits;
    rc |= ((*pSB).bAccumulator as U32) >> (8 - cBits);
    (*pSB).bAccumulator = ((*pSB).bAccumulator as U32).wrapping_shl(cBits) as U8;
    (*pSB).cBitLeft -= cBits;

    rc
}

/// Original function: `flushToByte_SB` at `original/jxrlib/image/sys/strcodec.c:644`.
pub unsafe fn flush_to_byte_sb(pSB: *mut tagSimpleBitIO) {
    (*pSB).bAccumulator = 0;
    (*pSB).cBitLeft = 0;
}

/// Original function: `getByteRead_SB` at `original/jxrlib/image/sys/strcodec.c:651`.
pub unsafe fn get_byte_read_sb(pSB: *mut tagSimpleBitIO) -> U32 {
    (*pSB).cbRead
}

/// Original function: `detach_SB` at `original/jxrlib/image/sys/strcodec.c:656`.
pub unsafe fn detach_sb(pSB: *mut tagSimpleBitIO) -> ERR {
    debug_assert_eq!(0, (*pSB).cBitLeft);
    (*pSB).pWS = std::ptr::null_mut();

    WMP_errSuccess
}

/// Original function: `_byteswap_ulong` at `original/jxrlib/image/sys/strcodec.c:674`.
/// Rust identifier adjusted from original name `_byteswap_ulong`.
pub unsafe fn byteswap_ulong(bits: U32) -> U32 {
    let mut r = (bits & 0xff_u32) << 24;
    r |= (bits << 8) & 0xff0000_u32;
    r |= (bits >> 8) & 0xff00_u32;
    r |= (bits >> 24) & 0xff_u32;
    r
}

/// Original function: `load4BE` at `original/jxrlib/image/sys/strcodec.c:686`.
pub unsafe fn load4_be(pv: *const libc::c_void) -> U32 {
    let bits = std::ptr::read_unaligned(pv.cast::<U32>());
    #[cfg(target_endian = "big")]
    {
        bits
    }
    #[cfg(not(target_endian = "big"))]
    {
        byteswap_ulong(bits)
    }
}

/// Original function: `allocateBitIOInfo` at `original/jxrlib/image/sys/strcodec.c:713`.
pub unsafe fn allocate_bit_io_info(p_sc: *mut CWMImageStrCodec) -> Int {
    let sb_subband = (*p_sc).WMISCP.sbSubband;

    (*p_sc).cSB = if sb_subband == SB_DC_ONLY {
        1
    } else if sb_subband == SB_NO_HIGHPASS {
        2
    } else if sb_subband == SB_NO_FLEXBITS {
        3
    } else {
        4
    };

    let c_num_bit_io: usize;
    if (*p_sc).m_param.bIndexTable == 0 {
        debug_assert!(
            (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL
                && (*p_sc)
                    .WMISCP
                    .cNumOfSliceMinus1H
                    .wrapping_add((*p_sc).WMISCP.cNumOfSliceMinus1V)
                    == 0
        );
        c_num_bit_io = 0;
    } else if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
        c_num_bit_io = (*p_sc).WMISCP.cNumOfSliceMinus1V as usize + 1;
    } else {
        c_num_bit_io = ((*p_sc).WMISCP.cNumOfSliceMinus1V as usize + 1) * (*p_sc).cSB as usize;
    }

    if c_num_bit_io > (MAX_TILES * 4) as usize {
        return ICERR_ERROR;
    }

    if c_num_bit_io > 0 {
        let cb = std::mem::size_of::<tagBitIOInfo>()
            .wrapping_mul(c_num_bit_io)
            .wrapping_add(PACKETLENGTH * 4 - 1)
            .wrapping_add(PACKETLENGTH * 4 * c_num_bit_io);
        let mut pb = libc::malloc(cb).cast::<U8>();

        if pb.is_null() {
            return ICERR_ERROR;
        }
        std::ptr::write_bytes(pb, 0, cb);

        (*p_sc).m_ppBitIO = pb.cast::<*mut tagBitIOInfo>();
        pb = pb.add(std::mem::size_of::<tagBitIOInfo>() * c_num_bit_io);

        let align = PACKETLENGTH * 4;
        pb = (((pb as usize + align - 1) & !(align - 1)) + PACKETLENGTH * 2) as *mut U8;
        let mut i = 0;
        while i < c_num_bit_io {
            *(*p_sc).m_ppBitIO.add(i) = pb.cast::<tagBitIOInfo>();
            pb = pb.add(PACKETLENGTH * 4);
            i += 1;
        }

        if c_num_bit_io > (MAX_TILES * 4) as usize || (*p_sc).WMISCP.cNumOfSliceMinus1H >= MAX_TILES
        {
            return ICERR_ERROR;
        }
        (*p_sc).pIndexTable = libc::malloc(
            c_num_bit_io
                .wrapping_mul((*p_sc).WMISCP.cNumOfSliceMinus1H as usize + 1)
                .wrapping_mul(std::mem::size_of::<usize>()),
        )
        .cast::<usize>();
        if (*p_sc).pIndexTable.is_null() {
            return ICERR_ERROR;
        }
    }

    (*p_sc).cNumBitIO = c_num_bit_io;

    ICERR_OK
}

/// Original function: `setBitIOPointers` at `original/jxrlib/image/sys/strcodec.c:763`.
pub unsafe fn set_bit_io_pointers(p_sc: *mut CWMImageStrCodec) -> Int {
    if (*p_sc).cNumBitIO > 0 {
        let mut i = 0;

        while i <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
            let p_context = (*p_sc).m_pCodingContext.add(i as usize);
            if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
                (*p_context).m_pIODC = *(*p_sc).m_ppBitIO.add(i as usize);
                (*p_context).m_pIOLP = (*p_context).m_pIODC;
                (*p_context).m_pIOAC = (*p_context).m_pIODC;
                (*p_context).m_pIOFL = (*p_context).m_pIODC;
            } else {
                let j = (*p_sc).cSB as U32;

                (*p_context).m_pIODC = *(*p_sc).m_ppBitIO.add((i * j) as usize);
                if j > 1 {
                    (*p_context).m_pIOLP = *(*p_sc).m_ppBitIO.add((i * j + 1) as usize);
                }
                if j > 2 {
                    (*p_context).m_pIOAC = *(*p_sc).m_ppBitIO.add((i * j + 2) as usize);
                }
                if j > 3 {
                    (*p_context).m_pIOFL = *(*p_sc).m_ppBitIO.add((i * j + 3) as usize);
                }
            }
            i += 1;
        }
    } else {
        let p_context = (*p_sc).m_pCodingContext;
        (*p_context).m_pIODC = (*p_sc).pIOHeader;
        (*p_context).m_pIOLP = (*p_sc).pIOHeader;
        (*p_context).m_pIOAC = (*p_sc).pIOHeader;
        (*p_context).m_pIOFL = (*p_sc).pIOHeader;
    }

    ICERR_OK
}

/// Original function: `allocateTileInfo` at `original/jxrlib/image/sys/strcodec.c:794`.
pub unsafe fn allocate_tile_info(p_sc: *mut CWMImageStrCodec) -> Int {
    if (*p_sc).WMISCP.cNumOfSliceMinus1V >= MAX_TILES {
        return ICERR_ERROR;
    }

    let count = (*p_sc).WMISCP.cNumOfSliceMinus1V as usize + 1;
    (*p_sc).pTile =
        libc::malloc(count.wrapping_mul(std::mem::size_of::<CWMITile>())).cast::<CWMITile>();
    if (*p_sc).pTile.is_null() {
        return ICERR_ERROR;
    }
    std::ptr::write_bytes((*p_sc).pTile, 0, count);

    let mut i = 0;
    while i <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
        (*(*p_sc).pTile.add(i as usize)).cNumQPHP = 1;
        (*(*p_sc).pTile.add(i as usize)).cNumQPLP = 1;
        (*(*p_sc).pTile.add(i as usize)).cBitsHP = 0;
        (*(*p_sc).pTile.add(i as usize)).cBitsLP = 0;
        i += 1;
    }

    ICERR_OK
}

/// Original function: `freeTileInfo` at `original/jxrlib/image/sys/strcodec.c:811`.
pub unsafe fn free_tile_info(p_sc: *mut CWMImageStrCodec) {
    if ((*p_sc).m_param.uQPMode & 1) != 0 {
        let mut i_tile = 0;
        while i_tile <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
            free_quantizer(
                (*(*p_sc).pTile.add(i_tile as usize))
                    .pQuantizerDC
                    .as_mut_ptr(),
            );
            i_tile += 1;
        }
    } else {
        free_quantizer((*(*p_sc).pTile.add(0)).pQuantizerDC.as_mut_ptr());
    }

    if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
        if ((*p_sc).m_param.uQPMode & 2) != 0 {
            let mut i_tile = 0;
            while i_tile <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
                free_quantizer(
                    (*(*p_sc).pTile.add(i_tile as usize))
                        .pQuantizerLP
                        .as_mut_ptr(),
                );
                i_tile += 1;
            }
        } else {
            free_quantizer((*(*p_sc).pTile.add(0)).pQuantizerLP.as_mut_ptr());
        }
    }

    if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY && (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS {
        if ((*p_sc).m_param.uQPMode & 4) != 0 {
            let mut i_tile = 0;
            while i_tile <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
                free_quantizer(
                    (*(*p_sc).pTile.add(i_tile as usize))
                        .pQuantizerHP
                        .as_mut_ptr(),
                );
                i_tile += 1;
            }
        } else {
            free_quantizer((*(*p_sc).pTile.add(0)).pQuantizerHP.as_mut_ptr());
        }
    }

    if !(*p_sc).pTile.is_null() {
        libc::free((*p_sc).pTile.cast::<libc::c_void>());
    }
}

/// Original function: `allocateQuantizer` at `original/jxrlib/image/sys/strcodec.c:839`.
pub unsafe fn allocate_quantizer(
    pQuantizer: *mut *mut tagCWMIQuantizer,
    cChannel: usize,
    cQP: usize,
) -> Int {
    if cQP > 16 || cChannel > MAX_CHANNELS {
        return ICERR_ERROR;
    }

    *pQuantizer = libc::malloc(cQP * std::mem::size_of::<tagCWMIQuantizer>() * cChannel)
        .cast::<tagCWMIQuantizer>();
    if (*pQuantizer).is_null() {
        return ICERR_ERROR;
    }

    let mut iCh = 1;
    while iCh < cChannel {
        *pQuantizer.add(iCh) = (*pQuantizer.add(iCh - 1)).add(cQP);
        iCh += 1;
    }

    ICERR_OK
}

/// Original function: `freeQuantizer` at `original/jxrlib/image/sys/strcodec.c:855`.
pub unsafe fn free_quantizer(pQuantizer: *mut *mut tagCWMIQuantizer) {
    if !(*pQuantizer).is_null() {
        libc::free((*pQuantizer).cast::<libc::c_void>());
    }
}

/// Original function: `formatQuantizer` at `original/jxrlib/image/sys/strcodec.c:861`.
pub unsafe fn format_quantizer(
    pQuantizer: *mut *mut tagCWMIQuantizer,
    cChMode: U8,
    cCh: usize,
    iPos: usize,
    bShiftedUV: Bool,
    bScaledArith: Bool,
) {
    let mut iCh = 0usize;

    while iCh < cCh {
        if iCh > 0 {
            if cChMode == 0 {
                *(*pQuantizer.add(iCh)).add(iPos) = *(*pQuantizer).add(iPos);
            } else if cChMode == 1 {
                *(*pQuantizer.add(iCh)).add(iPos) = *(*pQuantizer.add(1)).add(iPos);
            }
        }
        remap_qp(
            (*pQuantizer.add(iCh)).add(iPos),
            if iCh > 0 && bShiftedUV == TRUE {
                SHIFTZERO - 1
            } else {
                SHIFTZERO
            },
            bScaledArith,
        );
        iCh += 1;
    }
}

/// Original function: `setUniformQuantizer` at `original/jxrlib/image/sys/strcodec.c:876`.
pub unsafe fn set_uniform_quantizer(p_sc: *mut CWMImageStrCodec, sb: usize) {
    let mut i_ch = 0;
    while i_ch < (*p_sc).m_param.cNumChannels {
        let mut i_tile = 1;
        while i_tile <= (*p_sc).WMISCP.cNumOfSliceMinus1V as usize {
            if sb == 0 {
                (*(*p_sc).pTile.add(i_tile)).pQuantizerDC[i_ch] =
                    (*(*p_sc).pTile.add(0)).pQuantizerDC[i_ch];
            } else if sb == 1 {
                (*(*p_sc).pTile.add(i_tile)).pQuantizerLP[i_ch] =
                    (*(*p_sc).pTile.add(0)).pQuantizerLP[i_ch];
            } else {
                (*(*p_sc).pTile.add(i_tile)).pQuantizerHP[i_ch] =
                    (*(*p_sc).pTile.add(0)).pQuantizerHP[i_ch];
            }
            i_tile += 1;
        }
        i_ch += 1;
    }
}

/// Original function: `useDCQuantizer` at `original/jxrlib/image/sys/strcodec.c:890`.
pub unsafe fn use_dc_quantizer(p_sc: *mut CWMImageStrCodec, i_tile: usize) {
    let mut i_ch = 0;

    while i_ch < (*p_sc).m_param.cNumChannels {
        *(*(*p_sc).pTile.add(i_tile)).pQuantizerLP[i_ch].add(0) =
            *(*(*p_sc).pTile.add(i_tile)).pQuantizerDC[i_ch];
        i_ch += 1;
    }
}

/// Original function: `useLPQuantizer` at `original/jxrlib/image/sys/strcodec.c:898`.
pub unsafe fn use_lp_quantizer(p_sc: *mut CWMImageStrCodec, c_qp: usize, i_tile: usize) {
    let mut i_ch = 0;

    while i_ch < (*p_sc).m_param.cNumChannels {
        let mut i_qp = 0;
        while i_qp < c_qp {
            *(*(*p_sc).pTile.add(i_tile)).pQuantizerHP[i_ch].add(i_qp) =
                *(*(*p_sc).pTile.add(i_tile)).pQuantizerLP[i_ch].add(i_qp);
            i_qp += 1;
        }
        i_ch += 1;
    }
}

/// Original function: `dquantBits` at `original/jxrlib/image/sys/strcodec.c:907`.
pub unsafe fn dquant_bits(cQP: U8) -> U8 {
    if cQP < 2 {
        0
    } else if cQP < 4 {
        1
    } else if cQP < 6 {
        2
    } else if cQP < 10 {
        3
    } else {
        4
    }
}

/// Original function: `peekBit16` at `original/jxrlib/image/sys/strcodec.c:913`.
pub unsafe fn peek_bit16(pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    debug_assert!(cBits <= 16);
    (*pIO)
        .uiAccumulator
        .wrapping_shr(32_u32.wrapping_sub(cBits))
}

/// Original function: `flushBit16` at `original/jxrlib/image/sys/strcodec.c:918`.
pub unsafe fn flush_bit16(pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    debug_assert!(cBits <= 16);
    debug_assert_eq!((*pIO).iMask & 1, 0);

    (*pIO).cBitsUsed = (*pIO).cBitsUsed.wrapping_add(cBits);
    (*pIO).pbCurrent = (((*pIO).pbCurrent.add(((*pIO).cBitsUsed >> 3) as usize) as isize)
        & ((*pIO).iMask as isize)) as *mut U8;
    (*pIO).cBitsUsed &= 16 - 1;
    (*pIO).uiAccumulator =
        load4_be((*pIO).pbCurrent.cast::<libc::c_void>()).wrapping_shl((*pIO).cBitsUsed);

    0
}

/// Original function: `getBit16` at `original/jxrlib/image/sys/strcodec.c:923`.
pub unsafe fn get_bit16(pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    let uiRet = peek_bit16(pIO, cBits);
    flush_bit16(pIO, cBits);
    uiRet
}

/// Original function: `getBool16` at `original/jxrlib/image/sys/strcodec.c:931`.
pub unsafe fn get_bool16(pIO: *mut tagBitIOInfo) -> U32 {
    let uiRet = peek_bit16(pIO, 1);
    flush_bit16(pIO, 1);
    uiRet
}

/// Original function: `getBit16s` at `original/jxrlib/image/sys/strcodec.c:939`.
pub unsafe fn get_bit16s(pIO: *mut tagBitIOInfo, cBits: U32) -> I32 {
    let uiRet = peek_bit16(pIO, cBits + 1);
    if uiRet < 2 {
        flush_bit16(pIO, cBits);
        0
    } else {
        flush_bit16(pIO, cBits + 1);
        if uiRet & 1 != 0 {
            -((uiRet >> 1) as I32)
        } else {
            (uiRet >> 1) as I32
        }
    }
}

/// Original function: `getBit32` at `original/jxrlib/image/sys/strcodec.c:955`.
pub unsafe fn get_bit32(pIO: *mut tagBitIOInfo, mut cBits: U32) -> U32 {
    let mut uiRet = 0;
    if 16 < cBits {
        uiRet = get_bit16(pIO, 16);
        cBits -= 16;
        uiRet <<= cBits;
    }
    uiRet |= get_bit16(pIO, cBits);
    uiRet
}

/// Original function: `flushToByte` at `original/jxrlib/image/sys/strcodec.c:973`.
pub unsafe fn flush_to_byte(pIO: *mut tagBitIOInfo) -> U32 {
    flush_bit16(pIO, (16 - (*pIO).cBitsUsed) & 7)
}

/// Original function: `putBit16z` at `original/jxrlib/image/sys/strcodec.c:980`.
pub unsafe fn put_bit16z(pIO: *mut tagBitIOInfo, uiBits: U32, cBits: U32) {
    debug_assert!(cBits <= 16);
    debug_assert_eq!(0, uiBits.wrapping_shr(cBits));

    (*pIO).uiAccumulator = ((*pIO).uiAccumulator << cBits) | uiBits;
    (*pIO).cBitsUsed += cBits;

    let bits = (*pIO)
        .uiAccumulator
        .wrapping_shl(32_u32.wrapping_sub((*pIO).cBitsUsed));
    #[cfg(target_endian = "big")]
    let write_bits = bits >> 16;
    #[cfg(not(target_endian = "big"))]
    let write_bits = byteswap_ulong(bits);
    std::ptr::write_unaligned((*pIO).pbCurrent.cast::<U16>(), write_bits as U16);

    (*pIO).pbCurrent = (((*pIO).pbCurrent.add((((*pIO).cBitsUsed >> 3) & 2) as usize) as isize)
        & ((*pIO).iMask as isize)) as *mut U8;
    (*pIO).cBitsUsed &= 16 - 1;
}

/// Original function: `putBit16` at `original/jxrlib/image/sys/strcodec.c:994`.
pub unsafe fn put_bit16(pIO: *mut tagBitIOInfo, mut uiBits: U32, cBits: U32) {
    debug_assert!(cBits <= 16);

    uiBits &= !(!0_u32 << cBits);
    put_bit16z(pIO, uiBits, cBits);
}

/// Original function: `putBit32` at `original/jxrlib/image/sys/strcodec.c:1002`.
pub unsafe fn put_bit32(pIO: *mut tagBitIOInfo, uiBits: U32, mut cBits: U32) {
    debug_assert!(cBits <= 32);

    if 16 < cBits {
        put_bit16(pIO, uiBits >> (cBits - 16), 16);
        cBits -= 16;
    }

    put_bit16(pIO, uiBits, cBits);
}

/// Original function: `fillToByte` at `original/jxrlib/image/sys/strcodec.c:1015`.
pub unsafe fn fill_to_byte(pIO: *mut tagBitIOInfo) {
    put_bit16z(pIO, 0, (16 - (*pIO).cBitsUsed) & 7);
}

/// Original function: `getBit16_S` at `original/jxrlib/image/sys/strcodec.c:1021`.
pub unsafe fn get_bit16_s(pSC: *mut CWMImageStrCodec, pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    let rc = get_bit16(pIO, cBits);
    read_is(pSC, pIO);

    rc
}

/// Original function: `putBit16_S` at `original/jxrlib/image/sys/strcodec.c:1029`.
pub unsafe fn put_bit16_s(
    pSC: *mut CWMImageStrCodec,
    pIO: *mut tagBitIOInfo,
    uiBits: U32,
    cBits: U32,
) -> U32 {
    put_bit16(pIO, uiBits, cBits);
    write_is(pSC, pIO);

    0
}

/// Original function: `getSizeRead` at `original/jxrlib/image/sys/strcodec.c:1042`.
pub unsafe fn get_size_read(pIO: *mut tagBitIOInfo) -> U32 {
    ((*pIO).pbStart as usize + PACKETLENGTH * 2 - (*pIO).pbCurrent as usize) as U32
        - (*pIO).cBitsUsed / 8
}

/// Original function: `getSizeWrite` at `original/jxrlib/image/sys/strcodec.c:1047`.
pub unsafe fn get_size_write(pIO: *mut tagBitIOInfo) -> U32 {
    ((*pIO).pbCurrent as usize
        + if (*pIO).pbStart as usize <= (*pIO).pbCurrent as usize {
            0
        } else {
            PACKETLENGTH * 2
        }
        - (*pIO).pbStart as usize) as U32
        + (*pIO).cBitsUsed / 8
}

/// Original function: `getPosRead` at `original/jxrlib/image/sys/strcodec.c:1055`.
pub unsafe fn get_pos_read(pIO: *mut tagBitIOInfo) -> U32 {
    let cbCached = ((*pIO).pbStart as usize + PACKETLENGTH * 2 - (*pIO).pbCurrent as usize)
        - ((*pIO).cBitsUsed / 8) as usize;
    ((*pIO).offRef - cbCached) as U32
}

/// Original function: `attachISRead` at `original/jxrlib/image/sys/strcodec.c:1065`.
pub unsafe fn attach_is_read(
    pIO: *mut tagBitIOInfo,
    pWS: *mut WMPStream,
    _pSC: *mut CWMImageStrCodec,
) -> ERR {
    ((*pWS).GetPos.unwrap_unchecked())(pWS, std::ptr::addr_of_mut!((*pIO).offRef));

    (*pIO).pbStart = pIO.cast::<U8>().wrapping_sub(PACKETLENGTH * 2);
    (*pIO).pbCurrent = (*pIO).pbStart;

    ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pIO).offRef);
    ((*pWS).Read.unwrap_unchecked())(pWS, (*pIO).pbStart.cast::<libc::c_void>(), PACKETLENGTH * 2);
    (*pIO).offRef += PACKETLENGTH * 2;

    (*pIO).uiAccumulator = load4_be((*pIO).pbStart.cast::<libc::c_void>());

    (*pIO).cBitsUsed = 0;
    (*pIO).iMask = !((PACKETLENGTH * 2) as I32);
    (*pIO).iMask &= !1;

    (*pIO).pWS = pWS;
    WMP_errSuccess
}

/// Original function: `readIS` at `original/jxrlib/image/sys/strcodec.c:1090`.
pub unsafe fn read_is(_pSC: *mut CWMImageStrCodec, pIO: *mut tagBitIOInfo) -> ERR {
    let err = WMP_errSuccess;

    if (((*pIO).pbStart as isize ^ (*pIO).pbCurrent as isize) & PACKETLENGTH as isize) != 0 {
        let pWS = (*pIO).pWS;

        ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pIO).offRef);
        ((*pWS).Read.unwrap_unchecked())(pWS, (*pIO).pbStart.cast::<libc::c_void>(), PACKETLENGTH);
        (*pIO).offRef += PACKETLENGTH;

        (*pIO).uiShadow = std::ptr::read_unaligned((*pIO).pbStart.cast::<U32>());

        (*pIO).pbStart =
            (((*pIO).pbStart.add(PACKETLENGTH) as isize) & ((*pIO).iMask as isize)) as *mut U8;
    }

    err
}

/// Original function: `detachISRead` at `original/jxrlib/image/sys/strcodec.c:1119`.
pub unsafe fn detach_is_read(pSC: *mut CWMImageStrCodec, pIO: *mut tagBitIOInfo) -> ERR {
    let err = WMP_errSuccess;
    let pWS = (*pIO).pWS;

    flush_to_byte(pIO);
    debug_assert_eq!(0, (*pIO).cBitsUsed % 8);
    let read_err = read_is(pSC, pIO);
    if read_err != WMP_errSuccess {
        return read_err;
    }

    let cbRemain = ((*pIO).pbStart as usize + PACKETLENGTH * 2)
        .wrapping_sub((*pIO).pbCurrent as usize + ((*pIO).cBitsUsed / 8) as usize);
    ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pIO).offRef.wrapping_sub(cbRemain));

    (*pIO).pWS = std::ptr::null_mut();
    err
}

/// Original function: `attachISWrite` at `original/jxrlib/image/sys/strcodec.c:1142`.
pub unsafe fn attach_is_write(pIO: *mut tagBitIOInfo, pWS: *mut WMPStream) -> ERR {
    ((*pWS).GetPos.unwrap_unchecked())(pWS, std::ptr::addr_of_mut!((*pIO).offRef));

    (*pIO).pbStart = pIO.cast::<U8>().wrapping_sub(PACKETLENGTH * 2);
    (*pIO).pbCurrent = (*pIO).pbStart;

    (*pIO).uiAccumulator = 0;
    (*pIO).cBitsUsed = 0;
    (*pIO).iMask = !((PACKETLENGTH * 2) as I32);

    (*pIO).pWS = pWS;
    WMP_errSuccess
}

/// Original function: `writeIS` at `original/jxrlib/image/sys/strcodec.c:1158`.
pub unsafe fn write_is(_pSC: *mut CWMImageStrCodec, pIO: *mut tagBitIOInfo) -> ERR {
    let mut err = WMP_errSuccess;

    if (((*pIO).pbStart as isize ^ (*pIO).pbCurrent as isize) & PACKETLENGTH as isize) != 0 {
        err = ((*(*pIO).pWS).Write.unwrap_unchecked())(
            (*pIO).pWS,
            (*pIO).pbStart.cast::<libc::c_void>(),
            PACKETLENGTH,
        );
        if err != WMP_errSuccess {
            return err;
        }

        (*pIO).pbStart =
            (((*pIO).pbStart.add(PACKETLENGTH) as isize) & ((*pIO).iMask as isize)) as *mut U8;
    }

    err
}

/// Original function: `detachISWrite` at `original/jxrlib/image/sys/strcodec.c:1180`.
pub unsafe fn detach_is_write(pSC: *mut CWMImageStrCodec, pIO: *mut tagBitIOInfo) -> ERR {
    debug_assert_eq!(0, (*pIO).cBitsUsed % 8);

    let mut err = write_is(pSC, pIO);
    if err != WMP_errSuccess {
        return err;
    }

    err = ((*(*pIO).pWS).Write.unwrap_unchecked())(
        (*pIO).pWS,
        (*pIO).pbStart.cast::<libc::c_void>(),
        (*pIO).pbCurrent as usize + ((*pIO).cBitsUsed / 8) as usize - (*pIO).pbStart as usize,
    );
    if err != WMP_errSuccess {
        return err;
    }

    (*pIO).pWS = std::ptr::null_mut();
    err
}

/// Original function: `OutputIndivPerfTimer` at `original/jxrlib/image/sys/strcodec.c:1203`.
pub unsafe fn output_indiv_perf_timer(
    pPerfTimer: *mut PERFTIMERSTATE,
    pszTimerName: *mut libc::c_char,
    pszDescription: *mut libc::c_char,
    fltMegaPixels: libc::c_float,
) {
    let mut rResults = PERFTIMERRESULTS::default();
    let mut fResult = FALSE;

    libc::printf(
        b"%s (%s): \0".as_ptr() as *const libc::c_char,
        pszTimerName,
        pszDescription,
    );
    if !pPerfTimer.is_null() {
        fResult = perf_timer_get_results(pPerfTimer, std::ptr::addr_of_mut!(rResults));
        if fResult != 0 {
            libc::printf(
                b"%.3f milliseconds, %.6f MP/sec\n\0".as_ptr() as *const libc::c_char,
                rResults.iElapsedTime as f64 / 1_000_000.0_f64,
                1_000_000_000.0_f64 * fltMegaPixels as f64 / rResults.iElapsedTime as f64,
            );
            if rResults.iZeroTimeIntervals > 0 {
                libc::printf(
                    b"   *** WARNING: %d time intervals were measured as zero. This perf timer has insufficient precision!\n\n\0"
                        .as_ptr() as *const libc::c_char,
                    rResults.iZeroTimeIntervals as libc::c_int,
                );
            }
        }
    }
    if FALSE == fResult {
        libc::printf(b"Results not available!\n\0".as_ptr() as *const libc::c_char);
    }
}

/// Original function: `OutputPerfTimerReport` at `original/jxrlib/image/sys/strcodec.c:1233`.
pub unsafe fn output_perf_timer_report(pState: *mut CWMImageStrCodec) {
    debug_assert!((*pState).m_fMeasurePerf != 0);

    libc::printf(
        b"***************************************************************************\n\0".as_ptr()
            as *const libc::c_char,
    );
    libc::printf(b"* Perf Report\n\0".as_ptr() as *const libc::c_char);
    libc::printf(
        b"***************************************************************************\n\n\0"
            .as_ptr() as *const libc::c_char,
    );

    let fltMegaPixels = ((*pState).WMII.cWidth as libc::c_float
        * (*pState).WMII.cHeight as libc::c_float)
        / 1_000_000.0_f32;
    libc::printf(
        b"Image Width = %d, Height = %d, total MegaPixels = %.1f MP\n\0".as_ptr()
            as *const libc::c_char,
        (*pState).WMII.cWidth as libc::c_int,
        (*pState).WMII.cHeight as libc::c_int,
        fltMegaPixels as f64,
    );

    output_indiv_perf_timer(
        (*pState).m_ptEncDecPerf,
        b"m_ptEncDecPerf\0".as_ptr() as *mut libc::c_char,
        b"excl I/O\0".as_ptr() as *mut libc::c_char,
        fltMegaPixels,
    );
    output_indiv_perf_timer(
        (*pState).m_ptEndToEndPerf,
        b"m_ptEndToEndPerf\0".as_ptr() as *mut libc::c_char,
        b"incl I/O\0".as_ptr() as *mut libc::c_char,
        fltMegaPixels,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        WMP_errBufferOverflow, WMP_errFileIO, WMP_errOutOfMemory, WMP_errSuccess, FALSE, ICERR_OK,
        TRUE,
    };

    #[test]
    fn idp_empty_returns_icerr_ok() {
        unsafe {
            assert_eq!(idp_empty(CccOpaque), ICERR_OK);
        }
    }

    #[test]
    fn wmpalloc_zero_initializes_and_wmpfree_nulls_pointer() {
        let mut ptr: *mut libc::c_void = std::ptr::null_mut();

        unsafe {
            assert_eq!(wmp_alloc(&mut ptr, 16), WMP_errSuccess);
            assert!(!ptr.is_null());
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), 16);
            assert!(bytes.iter().all(|&byte| byte == 0));

            assert_eq!(wmp_free(&mut ptr), WMP_errSuccess);
            assert!(ptr.is_null());
            assert_eq!(wmp_free(&mut ptr), WMP_errSuccess);
            assert!(ptr.is_null());
        }
    }

    #[test]
    fn wmpalloc_reports_out_of_memory_for_impossible_size() {
        let mut ptr = std::ptr::null_mut();

        unsafe {
            assert_eq!(wmp_alloc(&mut ptr, usize::MAX), WMP_errOutOfMemory);
            assert!(ptr.is_null());
        }
    }

    #[test]
    fn memory_stream_reads_partial_eof_and_tracks_position() {
        let mut backing = [10_u8, 20, 30, 40];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut out = [0_u8; 8];

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert!(!stream.is_null());
            assert_eq!((*stream).state.buf.cbBuf, backing.len());
            assert_eq!(eos_ws_memory(stream), FALSE);

            assert_eq!(
                read_ws_memory(stream, out.as_mut_ptr().cast(), 6),
                WMP_errSuccess
            );
            assert_eq!(&out[..4], &backing);
            assert_eq!((*stream).state.buf.cbCur, backing.len());
            assert_eq!(eos_ws_memory(stream), TRUE);

            let mut pos = 0;
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, backing.len());

            assert_eq!(set_pos_ws_memory(stream, 2), WMP_errSuccess);
            assert_eq!(
                read_ws_memory(stream, out.as_mut_ptr().cast(), 1),
                WMP_errSuccess
            );
            assert_eq!(out[0], 30);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
            assert!(stream.is_null());
        }
    }

    #[test]
    fn memory_stream_writes_and_reports_overflow() {
        let mut backing = [0_u8; 4];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let input = [1_u8, 2, 3, 4, 5];

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(
                write_ws_memory(stream, input.as_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(backing, [1, 2, 3, 4]);
            assert_eq!(
                write_ws_memory(stream, input.as_ptr().cast(), 1),
                WMP_errBufferOverflow
            );
            assert_eq!((*stream).state.buf.cbCur, backing.len());

            assert_eq!(set_pos_ws_memory(stream, usize::MAX), WMP_errSuccess);
            assert_eq!(
                write_ws_memory(stream, input.as_ptr().cast(), 1),
                WMP_errBufferOverflow
            );

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn list_stream_writes_reads_seeks_across_packets_and_closes() {
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut input = vec![0_u8; PACKETLENGTH + 3];
        let mut output = [0_u8; 5];
        let mut pos = 0;

        for (idx, byte) in input.iter_mut().enumerate() {
            *byte = (idx & 0xff) as u8;
        }

        unsafe {
            assert_eq!(create_ws_list(&mut stream), WMP_errSuccess);
            assert!(!stream.is_null());
            assert!((*stream).EOS.is_none());
            assert_eq!((*stream).state.buf.cbBuf, PACKETLENGTH);

            assert_eq!(
                ((*stream).Write.unwrap_unchecked())(stream, input.as_ptr().cast(), PACKETLENGTH),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).Write.unwrap_unchecked())(
                    stream,
                    input.as_ptr().add(PACKETLENGTH).cast(),
                    3
                ),
                WMP_errSuccess
            );
            assert_eq!((*stream).state.buf.cbBuf, PACKETLENGTH * 2);
            assert_eq!(
                ((*stream).GetPos.unwrap_unchecked())(stream, &mut pos),
                WMP_errSuccess
            );
            assert_eq!(pos, PACKETLENGTH + 3);

            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, PACKETLENGTH - 2),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).Read.unwrap_unchecked())(
                    stream,
                    output.as_mut_ptr().cast(),
                    output.len()
                ),
                WMP_errSuccess
            );
            assert_eq!(
                output,
                [
                    input[PACKETLENGTH - 2],
                    input[PACKETLENGTH - 1],
                    input[PACKETLENGTH],
                    input[PACKETLENGTH + 1],
                    input[PACKETLENGTH + 2],
                ]
            );
            assert_eq!(
                ((*stream).GetPos.unwrap_unchecked())(stream, &mut pos),
                WMP_errSuccess
            );
            assert_eq!(pos, PACKETLENGTH + 3);

            assert_eq!(close_ws_list(&mut stream), WMP_errSuccess);
            assert!(stream.is_null());
        }
    }

    #[test]
    fn simple_bit_io_reads_msb_first_and_tracks_bytes_read() {
        let mut backing = [0b1011_0010_u8, 0b0110_0000];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut bit_io = tagSimpleBitIO {
            pWS: std::ptr::null_mut(),
            cbRead: 99,
            bAccumulator: 0xff,
            cBitLeft: 99,
        };

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(attach_sb(&mut bit_io, stream), WMP_errSuccess);
            assert_eq!(bit_io.pWS, stream);
            assert_eq!(bit_io.cbRead, 0);
            assert_eq!(bit_io.bAccumulator, 0);
            assert_eq!(bit_io.cBitLeft, 0);

            assert_eq!(get_bit32_sb(&mut bit_io, 3), 0b101);
            assert_eq!(bit_io.cbRead, 1);
            assert_eq!(bit_io.cBitLeft, 5);
            assert_eq!(get_bit32_sb(&mut bit_io, 5), 0b10010);
            assert_eq!(bit_io.cbRead, 1);
            assert_eq!(bit_io.cBitLeft, 0);
            assert_eq!(get_bit32_sb(&mut bit_io, 4), 0b0110);
            assert_eq!(get_byte_read_sb(&mut bit_io), 2);

            flush_to_byte_sb(&mut bit_io);
            assert_eq!(bit_io.bAccumulator, 0);
            assert_eq!(bit_io.cBitLeft, 0);
            assert_eq!(detach_sb(&mut bit_io), WMP_errSuccess);
            assert!(bit_io.pWS.is_null());
            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn byteswap_and_load4be_match_original_little_endian_branch() {
        let buffer = [0x12_u8, 0x34, 0x56, 0x78];

        unsafe {
            assert_eq!(byteswap_ulong(0x7856_3412), 0x1234_5678);
            assert_eq!(load4_be(buffer.as_ptr().cast()), 0x1234_5678);
        }
    }

    #[test]
    fn bit_io_read_functions_follow_original_accumulator_rules() {
        let mut backing = [0b1011_0010_u8, 0b0110_0101, 0xf0, 0x0f, 0, 0];
        let mut bit_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: backing.as_mut_ptr(),
            pbCurrent: backing.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            bit_io.uiAccumulator = load4_be(bit_io.pbStart.cast());

            assert_eq!(peek_bit16(&mut bit_io, 4), 0b1011);
            assert_eq!(bit_io.cBitsUsed, 0);
            assert_eq!(get_bit16(&mut bit_io, 4), 0b1011);
            assert_eq!(bit_io.cBitsUsed, 4);
            assert_eq!(get_bool16(&mut bit_io), 0);
            assert_eq!(bit_io.cBitsUsed, 5);
            assert_eq!(flush_to_byte(&mut bit_io), 0);
            assert_eq!(bit_io.cBitsUsed, 8);
        }

        let mut negative = [0b1010_0000_u8, 0, 0, 0];
        let mut negative_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: negative.as_mut_ptr(),
            pbCurrent: negative.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };
        let mut positive = [0b1000_0000_u8, 0, 0, 0];
        let mut positive_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: positive.as_mut_ptr(),
            pbCurrent: positive.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };
        let mut zero = [0_u8; 4];
        let mut zero_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: zero.as_mut_ptr(),
            pbCurrent: zero.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            negative_io.uiAccumulator = load4_be(negative_io.pbStart.cast());
            positive_io.uiAccumulator = load4_be(positive_io.pbStart.cast());
            zero_io.uiAccumulator = load4_be(zero_io.pbStart.cast());

            assert_eq!(get_bit16s(&mut negative_io, 2), -2);
            assert_eq!(get_bit16s(&mut positive_io, 2), 2);
            assert_eq!(get_bit16s(&mut zero_io, 2), 0);
        }

        let mut thirty_two = [0x12_u8, 0x34, 0x56, 0x78, 0, 0];
        let mut thirty_two_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: thirty_two.as_mut_ptr(),
            pbCurrent: thirty_two.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            thirty_two_io.uiAccumulator = load4_be(thirty_two_io.pbStart.cast());
            assert_eq!(get_bit32(&mut thirty_two_io, 24), 0x123456);
        }
    }

    #[test]
    fn bit_io_write_functions_follow_original_accumulator_rules() {
        let mut halfword_backing = [0_u16; 4];
        let mut halfword_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: halfword_backing.as_mut_ptr().cast::<U8>(),
            pbCurrent: halfword_backing.as_mut_ptr().cast::<U8>(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            put_bit16(&mut halfword_io, 0xabcd, 16);
            let bytes = std::slice::from_raw_parts(halfword_backing.as_ptr().cast::<U8>(), 8);
            assert_eq!(&bytes[..2], &[0xab, 0xcd]);
            assert_eq!(halfword_io.cBitsUsed, 0);
            assert_eq!(halfword_io.pbCurrent, halfword_io.pbStart.add(2));
        }

        let mut masked_backing = [0_u16; 2];
        let mut masked_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: masked_backing.as_mut_ptr().cast::<U8>(),
            pbCurrent: masked_backing.as_mut_ptr().cast::<U8>(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            put_bit16(&mut masked_io, 0xff, 4);
            fill_to_byte(&mut masked_io);
            let bytes = std::slice::from_raw_parts(masked_backing.as_ptr().cast::<U8>(), 4);
            assert_eq!(&bytes[..2], &[0xf0, 0]);
            assert_eq!(masked_io.cBitsUsed, 8);
            assert_eq!(masked_io.pbCurrent, masked_io.pbStart);
        }

        let mut split_backing = [0_u16; 4];
        let mut split_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: split_backing.as_mut_ptr().cast::<U8>(),
            pbCurrent: split_backing.as_mut_ptr().cast::<U8>(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            put_bit32(&mut split_io, 0x123456, 24);
            let bytes = std::slice::from_raw_parts(split_backing.as_ptr().cast::<U8>(), 8);
            assert_eq!(&bytes[..4], &[0x12, 0x34, 0x56, 0]);
            assert_eq!(split_io.cBitsUsed, 8);
            assert_eq!(split_io.pbCurrent, split_io.pbStart.add(2));
        }
    }

    #[test]
    fn bit_io_size_and_position_queries_follow_original_pointer_arithmetic() {
        let mut backing = [0_u8; 32];
        let mut read_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 16,
            iMask: -2,
            pbStart: backing.as_mut_ptr(),
            pbCurrent: unsafe { backing.as_mut_ptr().add(10) },
            pWS: std::ptr::null_mut(),
            offRef: 10_000,
        };
        let mut write_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 8,
            iMask: -2,
            pbStart: backing.as_mut_ptr(),
            pbCurrent: unsafe { backing.as_mut_ptr().add(6) },
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };
        let mut wrapped_write_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 16,
            iMask: -2,
            pbStart: backing.as_mut_ptr(),
            pbCurrent: (backing.as_mut_ptr() as usize - 4) as *mut U8,
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            assert_eq!(get_size_read(&mut read_io), (PACKETLENGTH * 2 - 12) as U32);
            assert_eq!(
                get_pos_read(&mut read_io),
                10_000 - (PACKETLENGTH * 2 - 12) as U32
            );
            assert_eq!(get_size_write(&mut write_io), 7);
            assert_eq!(
                get_size_write(&mut wrapped_write_io),
                (PACKETLENGTH * 2 - 2) as U32
            );
        }
    }

    #[test]
    fn attach_is_write_initializes_bit_io_state_from_stream_position() {
        let mut backing = [0_u8; 8];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut bit_io = tagBitIOInfo {
            uiShadow: 77,
            uiAccumulator: 0xffff,
            cBitsUsed: 13,
            iMask: 123,
            pbStart: backing.as_mut_ptr(),
            pbCurrent: backing.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(set_pos_ws_memory(stream, 3), WMP_errSuccess);
            assert_eq!(attach_is_write(&mut bit_io, stream), WMP_errSuccess);

            let expected_start = (&mut bit_io as *mut tagBitIOInfo)
                .cast::<U8>()
                .wrapping_sub(PACKETLENGTH * 2);
            assert_eq!(bit_io.offRef, 3);
            assert_eq!(bit_io.pbStart, expected_start);
            assert_eq!(bit_io.pbCurrent, expected_start);
            assert_eq!(bit_io.uiAccumulator, 0);
            assert_eq!(bit_io.cBitsUsed, 0);
            assert_eq!(bit_io.iMask, !((PACKETLENGTH * 2) as I32));
            assert_eq!(bit_io.pWS, stream);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn write_is_writes_full_packet_when_packet_bit_changes() {
        let mut packet = vec![0_u8; PACKETLENGTH * 2];
        let mut output = vec![0_u8; PACKETLENGTH];
        let mut stream: *mut WMPStream = std::ptr::null_mut();

        for (idx, byte) in packet.iter_mut().take(PACKETLENGTH).enumerate() {
            *byte = (idx & 0xff) as U8;
        }

        let mut bit_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -1,
            pbStart: packet.as_mut_ptr(),
            pbCurrent: unsafe { packet.as_mut_ptr().add(PACKETLENGTH) },
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, output.as_mut_ptr().cast(), output.len()),
                WMP_errSuccess
            );
            bit_io.pWS = stream;
            assert_eq!(write_is(std::ptr::null_mut(), &mut bit_io), WMP_errSuccess);
            assert_eq!(&output[..], &packet[..PACKETLENGTH]);
            assert_eq!(bit_io.pbStart, packet.as_mut_ptr().add(PACKETLENGTH));
            assert_eq!((*stream).state.buf.cbCur, PACKETLENGTH);
            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }

        let mut no_write_output = [0_u8; 4];
        let mut no_write_stream: *mut WMPStream = std::ptr::null_mut();
        let mut no_write_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -1,
            pbStart: packet.as_mut_ptr(),
            pbCurrent: packet.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            assert_eq!(
                create_ws_memory(
                    &mut no_write_stream,
                    no_write_output.as_mut_ptr().cast(),
                    no_write_output.len()
                ),
                WMP_errSuccess
            );
            no_write_io.pWS = no_write_stream;
            assert_eq!(
                write_is(std::ptr::null_mut(), &mut no_write_io),
                WMP_errSuccess
            );
            assert_eq!((*no_write_stream).state.buf.cbCur, 0);
            assert_eq!(no_write_io.pbStart, packet.as_mut_ptr());
            assert_eq!(close_ws_memory(&mut no_write_stream), WMP_errSuccess);
        }
    }

    #[test]
    fn detach_is_write_flushes_partial_buffer_and_clears_stream() {
        let mut packet = [1_u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let mut output = [0_u8; 12];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut bit_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 8,
            iMask: -1,
            pbStart: packet.as_mut_ptr(),
            pbCurrent: unsafe { packet.as_mut_ptr().add(10) },
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, output.as_mut_ptr().cast(), output.len()),
                WMP_errSuccess
            );
            bit_io.pWS = stream;
            assert_eq!(
                detach_is_write(std::ptr::null_mut(), &mut bit_io),
                WMP_errSuccess
            );
            assert_eq!(&output[..11], &packet[..11]);
            assert_eq!((*stream).state.buf.cbCur, 11);
            assert!(bit_io.pWS.is_null());
            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn attach_read_and_read_is_fill_original_pre_object_packet_buffer() {
        let alloc_size = PACKETLENGTH * 2 + std::mem::size_of::<tagBitIOInfo>();
        let base = unsafe { libc::calloc(1, alloc_size).cast::<U8>() };
        assert!(!base.is_null());
        let pio = unsafe { base.add(PACKETLENGTH * 2).cast::<tagBitIOInfo>() };
        let mut input = vec![0_u8; PACKETLENGTH * 3];
        let mut stream: *mut WMPStream = std::ptr::null_mut();

        for (idx, byte) in input.iter_mut().enumerate() {
            *byte = (idx & 0xff) as U8;
        }

        unsafe {
            std::ptr::write(
                pio,
                tagBitIOInfo {
                    uiShadow: 0,
                    uiAccumulator: 0,
                    cBitsUsed: 99,
                    iMask: 0,
                    pbStart: std::ptr::null_mut(),
                    pbCurrent: std::ptr::null_mut(),
                    pWS: std::ptr::null_mut(),
                    offRef: 0,
                },
            );
            assert_eq!(
                create_ws_memory(&mut stream, input.as_mut_ptr().cast(), input.len()),
                WMP_errSuccess
            );
            assert_eq!(
                attach_is_read(pio, stream, std::ptr::null_mut()),
                WMP_errSuccess
            );
            assert_eq!((*pio).pbStart, base);
            assert_eq!((*pio).pbCurrent, base);
            assert_eq!((*pio).offRef, PACKETLENGTH * 2);
            assert_eq!((*pio).uiAccumulator, load4_be(base.cast()));
            assert_eq!((*pio).uiAccumulator, 0x0001_0203);
            assert_eq!((*pio).cBitsUsed, 0);
            assert_eq!((*pio).iMask, (!((PACKETLENGTH * 2) as I32)) & !1);
            assert_eq!((*pio).pWS, stream);
            assert_eq!(&std::slice::from_raw_parts(base, 8)[..], &input[..8]);

            (*pio).pbCurrent = (*pio).pbStart.add(PACKETLENGTH);
            let expected_start =
                (((*pio).pbStart.add(PACKETLENGTH) as isize) & ((*pio).iMask as isize)) as *mut U8;
            assert_eq!(read_is(std::ptr::null_mut(), pio), WMP_errSuccess);
            assert_eq!((*pio).offRef, PACKETLENGTH * 3);
            assert_eq!(
                (*pio).uiShadow,
                std::ptr::read_unaligned(base.cast::<U32>())
            );
            assert_eq!((*pio).pbStart, expected_start);
            assert_eq!(
                &std::slice::from_raw_parts(base, 8)[..],
                &input[PACKETLENGTH * 2..][..8]
            );

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
            libc::free(base.cast::<libc::c_void>());
        }
    }

    #[test]
    fn detach_is_read_flushes_to_byte_restores_stream_position_and_clears_stream() {
        let alloc_size = PACKETLENGTH * 2 + std::mem::size_of::<tagBitIOInfo>();
        let base = unsafe { libc::calloc(1, alloc_size).cast::<U8>() };
        assert!(!base.is_null());
        let pio = unsafe { base.add(PACKETLENGTH * 2).cast::<tagBitIOInfo>() };
        let mut input = vec![0_u8; PACKETLENGTH * 2];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut pos = usize::MAX;

        for (idx, byte) in input.iter_mut().enumerate() {
            *byte = (idx & 0xff) as U8;
        }

        unsafe {
            std::ptr::write(
                pio,
                tagBitIOInfo {
                    uiShadow: 0,
                    uiAccumulator: 0,
                    cBitsUsed: 0,
                    iMask: 0,
                    pbStart: std::ptr::null_mut(),
                    pbCurrent: std::ptr::null_mut(),
                    pWS: std::ptr::null_mut(),
                    offRef: 0,
                },
            );
            assert_eq!(
                create_ws_memory(&mut stream, input.as_mut_ptr().cast(), input.len()),
                WMP_errSuccess
            );
            assert_eq!(
                attach_is_read(pio, stream, std::ptr::null_mut()),
                WMP_errSuccess
            );
            assert_eq!(detach_is_read(std::ptr::null_mut(), pio), WMP_errSuccess);
            assert!((*pio).pWS.is_null());
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
            let cb_remain = ((*pio).pbStart as usize + PACKETLENGTH * 2)
                .wrapping_sub((*pio).pbCurrent as usize + ((*pio).cBitsUsed / 8) as usize);
            assert_eq!(pos, (*pio).offRef.wrapping_sub(cb_remain));

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
            libc::free(base.cast::<libc::c_void>());
        }
    }

    #[test]
    fn bit_io_stream_wrappers_delegate_to_bit_and_packet_functions() {
        let mut read_backing = [0b1101_0101_u8, 0, 0, 0, 0, 0];
        let mut read_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: read_backing.as_mut_ptr(),
            pbCurrent: read_backing.as_mut_ptr(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };
        let mut write_backing = [0_u16; 2];
        let mut write_io = tagBitIOInfo {
            uiShadow: 0,
            uiAccumulator: 0,
            cBitsUsed: 0,
            iMask: -2,
            pbStart: write_backing.as_mut_ptr().cast::<U8>(),
            pbCurrent: write_backing.as_mut_ptr().cast::<U8>(),
            pWS: std::ptr::null_mut(),
            offRef: 0,
        };

        unsafe {
            read_io.uiAccumulator = load4_be(read_io.pbStart.cast());
            assert_eq!(get_bit16_s(std::ptr::null_mut(), &mut read_io, 4), 0b1101);
            assert_eq!(read_io.cBitsUsed, 4);

            assert_eq!(
                put_bit16_s(std::ptr::null_mut(), &mut write_io, 0b1010, 4),
                0
            );
            let bytes = std::slice::from_raw_parts(write_backing.as_ptr().cast::<U8>(), 4);
            assert_eq!(&bytes[..2], &[0xa0, 0]);
            assert_eq!(write_io.cBitsUsed, 4);
        }
    }

    #[test]
    fn quantizer_allocation_sets_channel_pointers_and_free_releases_base() {
        let mut quantizers = [std::ptr::null_mut::<tagCWMIQuantizer>(); MAX_CHANNELS];

        unsafe {
            assert_eq!(allocate_quantizer(quantizers.as_mut_ptr(), 3, 2), ICERR_OK);
            assert!(!quantizers[0].is_null());
            assert_eq!(quantizers[1], quantizers[0].add(2));
            assert_eq!(quantizers[2], quantizers[1].add(2));
            assert!(quantizers[3].is_null());

            (*quantizers[0]).iIndex = 7;
            (*quantizers[1]).iQP = 42;
            assert_eq!((*quantizers[0]).iIndex, 7);
            assert_eq!((*quantizers[1]).iQP, 42);

            free_quantizer(quantizers.as_mut_ptr());
        }
    }

    #[test]
    fn quantizer_allocation_rejects_original_bounds() {
        let mut quantizers = [std::ptr::null_mut::<tagCWMIQuantizer>(); MAX_CHANNELS + 1];

        unsafe {
            assert_eq!(
                allocate_quantizer(quantizers.as_mut_ptr(), MAX_CHANNELS + 1, 1),
                ICERR_ERROR
            );
            assert!(quantizers[0].is_null());
            assert_eq!(
                allocate_quantizer(quantizers.as_mut_ptr(), 1, 17),
                ICERR_ERROR
            );
            assert!(quantizers[0].is_null());
        }
    }

    #[test]
    fn dquant_bits_matches_original_thresholds() {
        unsafe {
            assert_eq!(dquant_bits(0), 0);
            assert_eq!(dquant_bits(1), 0);
            assert_eq!(dquant_bits(2), 1);
            assert_eq!(dquant_bits(3), 1);
            assert_eq!(dquant_bits(4), 2);
            assert_eq!(dquant_bits(5), 2);
            assert_eq!(dquant_bits(6), 3);
            assert_eq!(dquant_bits(9), 3);
            assert_eq!(dquant_bits(10), 4);
            assert_eq!(dquant_bits(u8::MAX), 4);
        }
    }

    #[test]
    fn file_stream_writes_reads_seeks_and_closes() {
        let path = std::env::temp_dir().join(format!(
            "jpegxr-translated-file-stream-{}-{}.bin",
            std::process::id(),
            1
        ));
        let path_c = std::ffi::CString::new(path.to_string_lossy().as_bytes()).unwrap();
        let mode = std::ffi::CString::new("w+b").unwrap();
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let input = [5_u8, 6, 7, 8];
        let mut output = [0_u8; 4];
        let mut pos = 0;

        unsafe {
            assert_eq!(
                create_ws_file(&mut stream, path_c.as_ptr(), mode.as_ptr()),
                WMP_errSuccess
            );
            assert!(!stream.is_null());
            assert_eq!(
                write_ws_file(stream, input.as_ptr().cast(), input.len()),
                WMP_errSuccess
            );
            assert_eq!(get_pos_ws_file(stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, input.len());
            assert_eq!(set_pos_ws_file(stream, 0), WMP_errSuccess);
            assert_eq!(
                read_ws_file(stream, output.as_mut_ptr().cast(), output.len()),
                WMP_errSuccess
            );
            assert_eq!(output, input);
            assert_eq!(
                read_ws_file(stream, output.as_mut_ptr().cast(), output.len()),
                WMP_errFileIO
            );
            assert_ne!(eos_ws_file(stream), FALSE);
            assert_eq!(close_ws_file(&mut stream), WMP_errSuccess);
            assert!(stream.is_null());
        }

        let _ = std::fs::remove_file(path);
    }
}
