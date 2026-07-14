// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::{Bool, CccOpaque, CccTodo, Int, I16, U32};

pub type BAND = libc::c_int;
pub const BAND_HEADER: BAND = 0;
pub const BAND_DC: BAND = 1;
pub const BAND_LP: BAND = 2;
pub const BAND_AC: BAND = 3;
pub const BAND_FL: BAND = 4;

pub const CONTEXTX: Int = 8;
pub const CTDC: Int = 5;
pub const NUMVLCTABLES: Int = 21;
pub const CBLK_CHROMAS: [Int; 9] = [0, 4, 8, 16, 16, 16, 16, 0, 0];
pub const AVG_NDIFF: Int = 3;
pub const MAXTOTAL: U32 = 32767;

/// Original struct: `CAdaptiveHuffman` at `original/jxrlib/image/sys/common.h:67`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CAdaptiveHuffman {
    pub m_iNSymbols: Int,
    pub m_pTable: *const Int,
    pub m_pDelta: *const Int,
    pub m_pDelta1: *const Int,
    pub m_iTableIndex: Int,
    pub m_hufDecTable: *const I16,
    pub m_bInitialize: Bool,
    pub m_iDiscriminant: Int,
    pub m_iDiscriminant1: Int,
    pub m_iUpperBound: Int,
    pub m_iLowerBound: Int,
}

/// Original struct: `CAdaptiveModel` at `original/jxrlib/image/sys/common.h:86`.
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct CAdaptiveModel {
    pub m_iFlcState: [Int; 2],
    pub m_iFlcBits: [Int; 2],
    pub m_band: BAND,
}

/// Original struct: `CCBPModel` at `original/jxrlib/image/sys/common.h:92`.
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct CCBPModel {
    pub m_iCount0: [Int; 2],
    pub m_iCount1: [Int; 2],
    pub m_iState: [Int; 2],
}
