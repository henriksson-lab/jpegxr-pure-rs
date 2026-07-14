// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::common::{CAdaptiveModel, BAND_AC, BAND_DC, BAND_LP};
use crate::image::sys::strcodec::{dct_index, CCodingContext, MAX_CHANNELS};
use crate::jxrgluelib::jxrglue::{COLORFORMAT, YUV_420, YUV_422, Y_ONLY};
use crate::Int;

pub const grgi_zigzag_inv4x4_lowpass: [Int; 16] =
    [0, 1, 4, 5, 2, 8, 6, 9, 3, 12, 10, 7, 13, 11, 14, 15];
pub const grgi_zigzag_inv4x4_h: [Int; 16] = [0, 1, 4, 5, 2, 8, 6, 9, 3, 12, 10, 7, 13, 11, 14, 15];
pub const grgi_zigzag_inv4x4_v: [Int; 16] = [0, 4, 8, 5, 1, 12, 9, 6, 2, 13, 3, 15, 7, 10, 14, 11];

pub const gSignificantRunBin: [Int; 15] = [-1, -1, -1, -1, 2, 2, 2, 1, 1, 1, 1, 0, 0, 0, 0];

pub const gSignificantRunFixedLength: [Int; 15] = [0, 0, 1, 1, 3, 0, 0, 1, 1, 2, 0, 0, 0, 0, 1];

/// Original function: `UpdateModelMB` at `original/jxrlib/image/sys/image.c:82`.
pub unsafe fn update_model_mb(
    cf: COLORFORMAT,
    i_channels: Int,
    i_laplacian_mean: *mut Int,
    p_model: *mut CAdaptiveModel,
) {
    const MODELWEIGHT: Int = 70;
    const A_WEIGHT0: [Int; 3] = [240, 12, 1];
    const A_WEIGHT1: [[Int; MAX_CHANNELS]; 3] = [
        [
            0, 240, 120, 80, 60, 48, 40, 34, 30, 27, 24, 22, 20, 18, 17, 16,
        ],
        [0, 12, 6, 4, 3, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1],
        [0, 16, 8, 5, 4, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 1],
    ];
    const A_WEIGHT2: [Int; 6] = [120, 37, 2, 120, 18, 1];

    *i_laplacian_mean.add(0) *= A_WEIGHT0[((*p_model).m_band - BAND_DC) as usize];
    if cf == YUV_420 {
        *i_laplacian_mean.add(1) *= A_WEIGHT2[((*p_model).m_band - BAND_DC) as usize];
    } else if cf == YUV_422 {
        *i_laplacian_mean.add(1) *= A_WEIGHT2[(3 + (*p_model).m_band - BAND_DC) as usize];
    } else {
        *i_laplacian_mean.add(1) *=
            A_WEIGHT1[((*p_model).m_band - BAND_DC) as usize][(i_channels - 1) as usize];
        if (*p_model).m_band == BAND_AC {
            *i_laplacian_mean.add(1) >>= 4;
        }
    }

    let mut j = 0;
    while j < 2 {
        let i_lm = *i_laplacian_mean.add(j);
        let mut i_ms = (*p_model).m_iFlcState[j];
        let mut i_delta = (i_lm - MODELWEIGHT) >> 2;

        if i_delta <= -8 {
            i_delta += 4;
            if i_delta < -16 {
                i_delta = -16;
            }
            i_ms += i_delta;
            if i_ms < -8 {
                if (*p_model).m_iFlcBits[j] == 0 {
                    i_ms = -8;
                } else {
                    i_ms = 0;
                    (*p_model).m_iFlcBits[j] -= 1;
                }
            }
        } else if i_delta >= 8 {
            i_delta -= 4;
            if i_delta > 15 {
                i_delta = 15;
            }
            i_ms += i_delta;
            if i_ms > 8 {
                if (*p_model).m_iFlcBits[j] >= 15 {
                    (*p_model).m_iFlcBits[j] = 15;
                    i_ms = 8;
                } else {
                    i_ms = 0;
                    (*p_model).m_iFlcBits[j] += 1;
                }
            }
        }
        (*p_model).m_iFlcState[j] = i_ms;
        if cf == Y_ONLY {
            break;
        }
        j += 1;
    }
}

/// Original function: `ResetCodingContext` at `original/jxrlib/image/sys/image.c:148`.
pub unsafe fn reset_coding_context(p_context: *mut CCodingContext) {
    std::ptr::write_bytes(std::ptr::addr_of_mut!((*p_context).m_aModelAC), 0, 1);
    (*p_context).m_aModelAC.m_band = BAND_AC;

    std::ptr::write_bytes(std::ptr::addr_of_mut!((*p_context).m_aModelLP), 0, 1);
    (*p_context).m_aModelLP.m_band = BAND_LP;
    (*p_context).m_aModelLP.m_iFlcBits[0] = 4;
    (*p_context).m_aModelLP.m_iFlcBits[1] = 4;

    std::ptr::write_bytes(std::ptr::addr_of_mut!((*p_context).m_aModelDC), 0, 1);
    (*p_context).m_aModelDC.m_band = BAND_DC;
    (*p_context).m_aModelDC.m_iFlcBits[0] = 8;
    (*p_context).m_aModelDC.m_iFlcBits[1] = 8;

    (*p_context).m_iCBPCountZero = 1;
    (*p_context).m_iCBPCountMax = 1;

    (*p_context).m_aCBPModel.m_iCount0[0] = -4;
    (*p_context).m_aCBPModel.m_iCount0[1] = -4;
    (*p_context).m_aCBPModel.m_iCount1[0] = 4;
    (*p_context).m_aCBPModel.m_iCount1[1] = 4;
    (*p_context).m_aCBPModel.m_iState[0] = 0;
    (*p_context).m_aCBPModel.m_iState[1] = 0;
}

/// Original function: `InitZigzagScan` at `original/jxrlib/image/sys/image.c:173`.
pub unsafe fn init_zigzag_scan(p_context: *mut CCodingContext) {
    if !p_context.is_null() {
        let mut i = 0;
        while i < 16 {
            (*p_context).m_aScanLowpass[i].uScan = grgi_zigzag_inv4x4_lowpass[i] as u32;
            (*p_context).m_aScanHoriz[i].uScan =
                dct_index[0][grgi_zigzag_inv4x4_h[i] as usize] as u32;
            (*p_context).m_aScanVert[i].uScan =
                dct_index[0][grgi_zigzag_inv4x4_v[i] as usize] as u32;
            i += 1;
        }
    }
}
