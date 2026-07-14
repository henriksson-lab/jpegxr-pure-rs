// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::common::{CCBPModel, AVG_NDIFF};
use crate::image::sys::str_pred_quant::{get_ac_pred_mode, get_dcac_pred_mode};
use crate::image::sys::strcodec::{blk_offset_uv_422, dct_index, CCodingContext, CWMImageStrCodec};
use crate::image::sys::windowsmediaphoto::SB_DC_ONLY;
use crate::jxrgluelib::jxrglue::{YUV_420, YUV_422};
use crate::{CccOpaque, CccTodo, Int, PixelI, I32, ICERR_OK};

/// Original function: `dequantizeBlock4x4` at `original/jxrlib/image/decode/strPredQuantDec.c:33`.
pub unsafe fn dequantize_block4x4(
    pRec: *mut PixelI,
    pOrg: *mut Int,
    pIndex: *const Int,
    iQPLP: Int,
) {
    let mut i: Int = 1;
    while i < 16 {
        *pRec.add(*pIndex.add(i as usize) as usize) = (*pOrg.add(i as usize)).wrapping_mul(iQPLP);
        i += 1;
    }
}

/// Original function: `dequantizeBlock2x2` at `original/jxrlib/image/decode/strPredQuantDec.c:41`.
pub unsafe fn dequantize_block2x2(pRec: *mut PixelI, pOrg: *mut Int, iQPLP: Int) {
    *pRec.add(32) = (*pOrg.add(1)).wrapping_mul(iQPLP);
    *pRec.add(16) = (*pOrg.add(2)).wrapping_mul(iQPLP);
    *pRec.add(48) = (*pOrg.add(3)).wrapping_mul(iQPLP);
}

/// Original function: `dequantizeBlock4x2` at `original/jxrlib/image/decode/strPredQuantDec.c:48`.
pub unsafe fn dequantize_block4x2(pRec: *mut PixelI, pOrg: *mut Int, iQPLP: Int) {
    *pRec.add(64) = (*pOrg.add(1)).wrapping_mul(iQPLP);
    *pRec.add(16) = (*pOrg.add(2)).wrapping_mul(iQPLP);
    *pRec.add(80) = (*pOrg.add(3)).wrapping_mul(iQPLP);
    *pRec.add(32) = (*pOrg.add(4)).wrapping_mul(iQPLP);
    *pRec.add(96) = (*pOrg.add(5)).wrapping_mul(iQPLP);
    *pRec.add(48) = (*pOrg.add(6)).wrapping_mul(iQPLP);
    *pRec.add(112) = (*pOrg.add(7)).wrapping_mul(iQPLP);
}

/// Original function: `dequantizeMacroblock` at `original/jxrlib/image/decode/strPredQuantDec.c:60`.
pub unsafe fn dequantize_macroblock(p_sc: *mut CWMImageStrCodec) -> Int {
    let cf = (*p_sc).m_param.cfColorFormat;
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);
    let i_channels = (*p_sc).m_param.cNumChannels;

    let mut i = 0;
    while i < i_channels {
        *(*p_sc).p1MBbuffer[i].add(0) =
            (*p_mb_info).iBlockDC[i][0].wrapping_mul((*(*p_tile).pQuantizerDC[i]).iQP);

        if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
            if i == 0 || (cf != YUV_422 && cf != YUV_420) {
                dequantize_block4x4(
                    (*p_sc).p1MBbuffer[i],
                    (*p_mb_info).iBlockDC[i].as_mut_ptr(),
                    dct_index[2].as_ptr(),
                    (*(*p_tile).pQuantizerLP[i].add((*p_mb_info).iQIndexLP as usize)).iQP,
                );
            } else if cf == YUV_422 {
                dequantize_block4x2(
                    (*p_sc).p1MBbuffer[i],
                    (*p_mb_info).iBlockDC[i].as_mut_ptr(),
                    (*(*p_tile).pQuantizerLP[i].add((*p_mb_info).iQIndexLP as usize)).iQP,
                );
            } else {
                dequantize_block2x2(
                    (*p_sc).p1MBbuffer[i],
                    (*p_mb_info).iBlockDC[i].as_mut_ptr(),
                    (*(*p_tile).pQuantizerLP[i].add((*p_mb_info).iQIndexLP as usize)).iQP,
                );
            }
        }

        i += 1;
    }

    ICERR_OK
}

/// Original function: `predDCACDec` at `original/jxrlib/image/decode/strPredQuantDec.c:86`.
pub unsafe fn pred_dcac_dec(p_sc: *mut CWMImageStrCodec) {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        (*p_sc).m_param.cNumChannels as Int
    };
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let mb_x = (*p_sc).cColumn;
    let i_dcac_pred_mode = get_dcac_pred_mode(p_sc, mb_x);
    let i_dc_pred_mode = i_dcac_pred_mode & 0x3;
    let i_ad_pred_mode = i_dcac_pred_mode & 0xC;

    let mut ii = 0;
    while ii < i_channels {
        let p_org = (*p_mb_info).iBlockDC[ii as usize].as_mut_ptr();

        if i_dc_pred_mode == 1 {
            *p_org.add(0) += (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).iDC;
        } else if i_dc_pred_mode == 0 {
            *p_org.add(0) += (*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).iDC;
        } else if i_dc_pred_mode == 2 {
            *p_org.add(0) += ((*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).iDC
                + (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).iDC)
                >> 1;
        }

        if i_ad_pred_mode == 4 {
            let p_ref = (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).piAD;
            *p_org.add(4) += *p_ref.add(3);
            *p_org.add(8) += *p_ref.add(4);
            *p_org.add(12) += *p_ref.add(5);
        } else if i_ad_pred_mode == 0 {
            let p_ref = (*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).piAD;
            *p_org.add(1) += *p_ref.add(0);
            *p_org.add(2) += *p_ref.add(1);
            *p_org.add(3) += *p_ref.add(2);
        }

        ii += 1;
    }

    if cf == YUV_420 {
        ii = 1;
        while ii < 3 {
            let p_org = (*p_mb_info).iBlockDC[ii as usize].as_mut_ptr();

            if i_dc_pred_mode == 1 {
                *p_org.add(0) += (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).iDC;
            } else if i_dc_pred_mode == 0 {
                *p_org.add(0) += (*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).iDC;
            } else if i_dc_pred_mode == 2 {
                *p_org.add(0) += ((*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).iDC
                    + (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).iDC
                    + 1)
                    >> 1;
            }

            if i_ad_pred_mode == 4 {
                *p_org.add(2) += *(*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x))
                    .piAD
                    .add(1);
            } else if i_ad_pred_mode == 0 {
                *p_org.add(1) += *(*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).piAD.add(0);
            }

            ii += 1;
        }
    } else if cf == YUV_422 {
        ii = 1;
        while ii < 3 {
            let p_org = (*p_mb_info).iBlockDC[ii as usize].as_mut_ptr();

            if i_dc_pred_mode == 1 {
                *p_org.add(0) += (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).iDC;
            } else if i_dc_pred_mode == 0 {
                *p_org.add(0) += (*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).iDC;
            } else if i_dc_pred_mode == 2 {
                *p_org.add(0) += ((*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).iDC
                    + (*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x)).iDC
                    + 1)
                    >> 1;
            }

            if i_ad_pred_mode == 4 {
                *p_org.add(4) += *(*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x))
                    .piAD
                    .add(4);
                *p_org.add(2) += *(*(*p_sc).PredInfoPrevRow[ii as usize].add(mb_x))
                    .piAD
                    .add(3);
                *p_org.add(6) += *p_org.add(2);
            } else if i_ad_pred_mode == 0 {
                *p_org.add(4) += *(*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).piAD.add(4);
                *p_org.add(1) += *(*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).piAD.add(0);
                *p_org.add(5) += *(*(*p_sc).PredInfo[ii as usize].add(mb_x - 1)).piAD.add(2);
            } else if i_dc_pred_mode == 1 {
                *p_org.add(6) += *p_org.add(2);
            }

            ii += 1;
        }
    }

    (*p_mb_info).iOrientation = 2 - get_ac_pred_mode(p_mb_info, cf) as I32;
}

/// Original function: `predACDec` at `original/jxrlib/image/decode/strPredQuantDec.c:185`.
pub unsafe fn pred_ac_dec(p_sc: *mut CWMImageStrCodec) {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        (*p_sc).m_param.cNumChannels as Int
    };
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let i_ac_pred_mode = 2 - (*p_mb_info).iOrientation;

    let mut i = 0;
    while i < i_channels {
        let p_src = (*p_sc).p1MBbuffer[i as usize];

        match i_ac_pred_mode {
            1 => {
                static BLK_IDX: [u8; 12] = [1, 2, 3, 5, 6, 7, 9, 10, 11, 13, 14, 15];
                let mut j = 0;
                while j < BLK_IDX.len() {
                    let p_org = p_src.add(16 * BLK_IDX[j] as usize);
                    let p_ref = p_org.offset(-16);

                    *p_org.add(2) += *p_ref.add(2);
                    *p_org.add(10) += *p_ref.add(10);
                    *p_org.add(9) += *p_ref.add(9);

                    j += 1;
                }
            }
            0 => {
                let mut j = 64;
                while j < 256 {
                    let p_org = p_src.add(j);
                    let p_ref = p_org.offset(-64);

                    *p_org.add(1) += *p_ref.add(1);
                    *p_org.add(5) += *p_ref.add(5);
                    *p_org.add(6) += *p_ref.add(6);

                    j += 16;
                }
            }
            _ => {}
        }

        i += 1;
    }

    if cf == YUV_420 {
        i = 16;
        while i <= 20 {
            let p_src = (*p_sc).p1MBbuffer[((i >> 2) - 3) as usize];

            match i_ac_pred_mode {
                1 => {
                    let mut j = 1;
                    while j <= 3 {
                        let p_org = p_src.add(16 * j as usize);
                        let p_ref = p_org.offset(-16);

                        *p_org.add(2) += *p_ref.add(2);
                        *p_org.add(10) += *p_ref.add(10);
                        *p_org.add(9) += *p_ref.add(9);

                        j += 2;
                    }
                }
                0 => {
                    let mut j = 2;
                    while j <= 3 {
                        let p_org = p_src.add(16 * j as usize);
                        let p_ref = p_org.offset(-32);

                        *p_org.add(1) += *p_ref.add(1);
                        *p_org.add(5) += *p_ref.add(5);
                        *p_org.add(6) += *p_ref.add(6);

                        j += 1;
                    }
                }
                _ => {}
            }

            i += 4;
        }
    } else if cf == YUV_422 {
        i = 16;
        while i < 32 {
            let p_src = (*p_sc).p1MBbuffer[((i >> 3) - 1) as usize];

            match i_ac_pred_mode {
                1 => {
                    let mut j = 2;
                    while j < 8 {
                        let p_org = p_src.add(blk_offset_uv_422[j as usize] as usize);
                        let p_ref = p_org.offset(-16);

                        *p_org.add(10) += *p_ref.add(10);
                        *p_org.add(2) += *p_ref.add(2);
                        *p_org.add(9) += *p_ref.add(9);

                        j += 1;
                    }
                }
                0 => {
                    let mut j = 1;
                    while j < 8 {
                        let p_org = p_src.add(blk_offset_uv_422[j as usize] as usize);
                        let p_ref = p_org.offset(-64);

                        *p_org.add(1) += *p_ref.add(1);
                        *p_org.add(5) += *p_ref.add(5);
                        *p_org.add(6) += *p_ref.add(6);

                        j += 2;
                    }
                }
                _ => {}
            }

            i += 8;
        }
    }
}

/// Original function: `NumOnes` at `original/jxrlib/image/decode/strPredQuantDec.c:323`.
pub unsafe fn num_ones(mut i: Int) -> Int {
    let mut retval: Int = 0;
    static G_COUNT: [Int; 16] = [0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4];

    i &= 0xffff;
    while i != 0 {
        retval += G_COUNT[(i & 0xf) as usize];
        i >>= 4;
    }
    retval
}

/// Original function: `predCBPCDec` at `original/jxrlib/image/decode/strPredQuantDec.c:343`.
pub unsafe fn pred_cbpc_dec(
    p_sc: *mut CWMImageStrCodec,
    mut i_cbp: Int,
    mb_x: usize,
    _mb_y: usize,
    c: usize,
    p_model: *mut CCBPModel,
) -> Int {
    let i_n_diff = AVG_NDIFF;
    let c1 = if c != 0 { 1 } else { 0 };

    if (*p_model).m_iState[c1] == 0 {
        if (*p_sc).m_bCtxLeft != 0 {
            if (*p_sc).m_bCtxTop != 0 {
                i_cbp ^= 1;
            } else {
                let i_top_cbp = (*(*p_sc).PredInfoPrevRow[c].add(mb_x)).iCBP;
                i_cbp ^= (i_top_cbp >> 10) & 1;
            }
        } else {
            let i_left_cbp = (*(*p_sc).PredInfo[c].add(mb_x - 1)).iCBP;
            i_cbp ^= (i_left_cbp >> 5) & 1;
        }

        i_cbp ^= 0x02 & (i_cbp << 1);
        i_cbp ^= 0x10 & (i_cbp << 3);
        i_cbp ^= 0x20 & (i_cbp << 1);
        i_cbp ^= (i_cbp & 0x33) << 2;
        i_cbp ^= (i_cbp & 0xcc) << 6;
        i_cbp ^= (i_cbp & 0x3300) << 2;
    } else if (*p_model).m_iState[c1] == 2 {
        i_cbp ^= 0xffff;
    }

    let i_n_orig = num_ones(i_cbp);
    (*p_model).m_iCount0[c1] += i_n_orig - i_n_diff;
    if ((*p_model).m_iCount0[c1] + 16) as u32 >= 32 {
        if (*p_model).m_iCount0[c1] < 0 {
            (*p_model).m_iCount0[c1] = -16;
        } else {
            (*p_model).m_iCount0[c1] = 15;
        }
    }

    (*p_model).m_iCount1[c1] += 16 - i_n_orig - i_n_diff;
    if ((*p_model).m_iCount1[c1] + 16) as u32 >= 32 {
        if (*p_model).m_iCount1[c1] < 0 {
            (*p_model).m_iCount1[c1] = -16;
        } else {
            (*p_model).m_iCount1[c1] = 15;
        }
    }

    if (*p_model).m_iCount0[c1] < 0 {
        if (*p_model).m_iCount0[c1] < (*p_model).m_iCount1[c1] {
            (*p_model).m_iState[c1] = 1;
        } else {
            (*p_model).m_iState[c1] = 2;
        }
    } else if (*p_model).m_iCount1[c1] < 0 {
        (*p_model).m_iState[c1] = 2;
    } else {
        (*p_model).m_iState[c1] = 0;
    }

    i_cbp
}

/// Original function: `predCBPC420Dec` at `original/jxrlib/image/decode/strPredQuantDec.c:404`.
pub unsafe fn pred_cbpc420_dec(
    p_sc: *mut CWMImageStrCodec,
    mut i_cbp: Int,
    mb_x: usize,
    _mb_y: usize,
    c: usize,
    p_model: *mut CCBPModel,
) -> Int {
    let i_n_diff = AVG_NDIFF;

    if (*p_model).m_iState[1] == 0 {
        if (*p_sc).m_bCtxLeft != 0 {
            if (*p_sc).m_bCtxTop != 0 {
                i_cbp ^= 1;
            } else {
                let i_top_cbp = (*(*p_sc).PredInfoPrevRow[c].add(mb_x)).iCBP;
                i_cbp ^= (i_top_cbp >> 2) & 1;
            }
        } else {
            let i_left_cbp = (*(*p_sc).PredInfo[c].add(mb_x - 1)).iCBP;
            i_cbp ^= (i_left_cbp >> 1) & 1;
        }

        i_cbp ^= 0x02 & (i_cbp << 1);
        i_cbp ^= (i_cbp & 0x3) << 2;
    } else if (*p_model).m_iState[1] == 2 {
        i_cbp ^= 0xf;
    }

    let i_n_orig = num_ones(i_cbp) * 4;
    (*p_model).m_iCount0[1] += i_n_orig - i_n_diff;
    if ((*p_model).m_iCount0[1] + 16) as u32 >= 32 {
        if (*p_model).m_iCount0[1] < 0 {
            (*p_model).m_iCount0[1] = -16;
        } else {
            (*p_model).m_iCount0[1] = 15;
        }
    }

    (*p_model).m_iCount1[1] += 16 - i_n_orig - i_n_diff;
    if ((*p_model).m_iCount1[1] + 16) as u32 >= 32 {
        if (*p_model).m_iCount1[1] < 0 {
            (*p_model).m_iCount1[1] = -16;
        } else {
            (*p_model).m_iCount1[1] = 15;
        }
    }

    if (*p_model).m_iCount0[1] < 0 {
        if (*p_model).m_iCount0[1] < (*p_model).m_iCount1[1] {
            (*p_model).m_iState[1] = 1;
        } else {
            (*p_model).m_iState[1] = 2;
        }
    } else if (*p_model).m_iCount1[1] < 0 {
        (*p_model).m_iState[1] = 2;
    } else {
        (*p_model).m_iState[1] = 0;
    }

    i_cbp
}

/// Original function: `predCBPC422Dec` at `original/jxrlib/image/decode/strPredQuantDec.c:459`.
pub unsafe fn pred_cbpc422_dec(
    p_sc: *mut CWMImageStrCodec,
    mut i_cbp: Int,
    mb_x: usize,
    _mb_y: usize,
    c: usize,
    p_model: *mut CCBPModel,
) -> Int {
    let i_n_diff = AVG_NDIFF;

    if (*p_model).m_iState[1] == 0 {
        if (*p_sc).m_bCtxLeft != 0 {
            if (*p_sc).m_bCtxTop != 0 {
                i_cbp ^= 1;
            } else {
                let i_top_cbp = (*(*p_sc).PredInfoPrevRow[c].add(mb_x)).iCBP;
                i_cbp ^= (i_top_cbp >> 6) & 1;
            }
        } else {
            let i_left_cbp = (*(*p_sc).PredInfo[c].add(mb_x - 1)).iCBP;
            i_cbp ^= (i_left_cbp >> 1) & 1;
        }

        i_cbp ^= (i_cbp & 0x1) << 1;
        i_cbp ^= (i_cbp & 0x3) << 2;
        i_cbp ^= (i_cbp & 0xc) << 2;
        i_cbp ^= (i_cbp & 0x30) << 2;
    } else if (*p_model).m_iState[1] == 2 {
        i_cbp ^= 0xff;
    }

    let i_n_orig = num_ones(i_cbp) * 2;
    (*p_model).m_iCount0[1] += i_n_orig - i_n_diff;
    if ((*p_model).m_iCount0[1] + 16) as u32 >= 32 {
        if (*p_model).m_iCount0[1] < 0 {
            (*p_model).m_iCount0[1] = -16;
        } else {
            (*p_model).m_iCount0[1] = 15;
        }
    }

    (*p_model).m_iCount1[1] += 16 - i_n_orig - i_n_diff;
    if ((*p_model).m_iCount1[1] + 16) as u32 >= 32 {
        if (*p_model).m_iCount1[1] < 0 {
            (*p_model).m_iCount1[1] = -16;
        } else {
            (*p_model).m_iCount1[1] = 15;
        }
    }

    if (*p_model).m_iCount0[1] < 0 {
        if (*p_model).m_iCount0[1] < (*p_model).m_iCount1[1] {
            (*p_model).m_iState[1] = 1;
        } else {
            (*p_model).m_iState[1] = 2;
        }
    } else if (*p_model).m_iCount1[1] < 0 {
        (*p_model).m_iState[1] = 2;
    } else {
        (*p_model).m_iState[1] = 0;
    }

    i_cbp
}

/// Original function: `predCBPDec` at `original/jxrlib/image/decode/strPredQuantDec.c:518`.
pub unsafe fn pred_cbp_dec(p_sc: *mut CWMImageStrCodec, p_context: *mut CCodingContext) {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        (*p_sc).m_param.cNumChannels
    };
    let mb_x = (*p_sc).cColumn;
    let mb_y = (*p_sc).cRow;
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);

    let mut i = 0;
    while i < i_channels {
        (*p_mb_info).iCBP[i] = pred_cbpc_dec(
            p_sc,
            (*p_mb_info).iDiffCBP[i],
            mb_x,
            mb_y,
            i,
            std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
        );
        (*(*p_sc).PredInfo[i].add(mb_x)).iCBP = (*p_mb_info).iCBP[i];
        i += 1;
    }

    if cf == YUV_422 {
        (*p_mb_info).iCBP[1] = pred_cbpc422_dec(
            p_sc,
            (*p_mb_info).iDiffCBP[1],
            mb_x,
            mb_y,
            1,
            std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
        );
        (*(*p_sc).PredInfo[1].add(mb_x)).iCBP = (*p_mb_info).iCBP[1];
        (*p_mb_info).iCBP[2] = pred_cbpc422_dec(
            p_sc,
            (*p_mb_info).iDiffCBP[2],
            mb_x,
            mb_y,
            2,
            std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
        );
        (*(*p_sc).PredInfo[2].add(mb_x)).iCBP = (*p_mb_info).iCBP[2];
    } else if cf == YUV_420 {
        (*p_mb_info).iCBP[1] = pred_cbpc420_dec(
            p_sc,
            (*p_mb_info).iDiffCBP[1],
            mb_x,
            mb_y,
            1,
            std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
        );
        (*(*p_sc).PredInfo[1].add(mb_x)).iCBP = (*p_mb_info).iCBP[1];
        (*p_mb_info).iCBP[2] = pred_cbpc420_dec(
            p_sc,
            (*p_mb_info).iDiffCBP[2],
            mb_x,
            mb_y,
            2,
            std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
        );
        (*(*p_sc).PredInfo[2].add(mb_x)).iCBP = (*p_mb_info).iCBP[2];
    }
}
