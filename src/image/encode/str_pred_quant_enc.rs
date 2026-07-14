// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::common::{CCBPModel, AVG_NDIFF};
use crate::image::sys::str_pred_quant::{get_ac_pred_mode, get_dcac_pred_mode, update_pred_info};
use crate::image::sys::strcodec::{
    blk_offset, blk_offset_uv, blk_offset_uv_422, dct_index, CCodingContext, CWMImageStrCodec,
};
use crate::image::sys::windowsmediaphoto::{SB_DC_ONLY, SB_NO_HIGHPASS};
use crate::jxrgluelib::jxrglue::{YUV_420, YUV_422, YUV_444};
use crate::{Int, PixelI, ULong, FALSE, I32, ICERR_OK, U32};

/// Original function: `QUANT_Mulless` at `original/jxrlib/image/encode/strPredQuantEnc.c:32`.
pub unsafe fn quant_mulless(v: PixelI, o: PixelI, r: I32) -> I32 {
    let m = v >> 31;
    ((((v ^ m).wrapping_sub(m).wrapping_add(o)) >> r) ^ m).wrapping_sub(m)
}

/// Original function: `MUL32HR` at `original/jxrlib/image/encode/strPredQuantEnc.c:40`.
pub unsafe fn mul32hr(a: U32, b: U32, r: U32) -> I32 {
    (((a as ULong).wrapping_mul(b as ULong) >> 32) as U32 >> r) as I32
}

/// Original function: `QUANT` at `original/jxrlib/image/encode/strPredQuantEnc.c:45`.
pub unsafe fn quant(v: PixelI, o: PixelI, man: I32, exp: I32) -> I32 {
    let m = v >> 31;
    (mul32hr(
        (v ^ m).wrapping_sub(m).wrapping_add(o) as U32,
        man as U32,
        exp as U32,
    ) ^ m)
        .wrapping_sub(m)
}

/// Original function: `quantizeMacroblock` at `original/jxrlib/image/encode/strPredQuantEnc.c:53`.
pub unsafe fn quantize_macroblock(p_sc: *mut CWMImageStrCodec) -> Int {
    let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let cf = (*p_sc).m_param.cfColorFormat;

    if (*p_sc).m_param.bTranscode == FALSE {
        let mut i_channel = 0;
        while i_channel < (*p_sc).m_param.cNumChannels {
            let b_uv = i_channel > 0 && (cf == YUV_444 || cf == YUV_422 || cf == YUV_420);
            let i_num_block = if b_uv {
                if cf == YUV_422 {
                    8
                } else if cf == YUV_420 {
                    4
                } else {
                    16
                }
            } else {
                16
            };
            let p_offset = if i_num_block == 4 {
                blk_offset_uv.as_ptr()
            } else if i_num_block == 8 {
                blk_offset_uv_422.as_ptr()
            } else {
                blk_offset.as_ptr()
            };
            let p_qpdc = (*p_tile).pQuantizerDC[i_channel];
            let p_qplp = (*p_tile).pQuantizerLP[i_channel].add((*p_mb_info).iQIndexLP as usize);
            let p_qphp = (*p_tile).pQuantizerHP[i_channel].add((*p_mb_info).iQIndexHP as usize);

            let mut j = 0;
            while j < i_num_block {
                let p_data = (*p_sc).pPlane[i_channel].add(*p_offset.add(j) as usize);

                if j == 0 {
                    *p_data.add(0) = if (*p_qpdc).iMan == 0 {
                        quant_mulless(*p_data.add(0), (*p_qpdc).iOffset, (*p_qpdc).iExp)
                    } else {
                        quant(
                            *p_data.add(0),
                            (*p_qpdc).iOffset,
                            (*p_qpdc).iMan,
                            (*p_qpdc).iExp,
                        )
                    };
                } else if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
                    *p_data.add(0) = if (*p_qplp).iMan == 0 {
                        quant_mulless(*p_data.add(0), (*p_qplp).iOffset, (*p_qplp).iExp)
                    } else {
                        quant(
                            *p_data.add(0),
                            (*p_qplp).iOffset,
                            (*p_qplp).iMan,
                            (*p_qplp).iExp,
                        )
                    };
                }

                if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY
                    && (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS
                {
                    let mut i = 1;
                    while i < 16 {
                        *p_data.add(i) = if (*p_qphp).iMan == 0 {
                            quant_mulless(*p_data.add(i), (*p_qphp).iOffset, (*p_qphp).iExp)
                        } else {
                            quant(
                                *p_data.add(i),
                                (*p_qphp).iOffset,
                                (*p_qphp).iMan,
                                (*p_qphp).iExp,
                            )
                        };
                        i += 1;
                    }
                }

                j += 1;
            }

            i_channel += 1;
        }
    }

    let mut i_channel = 0;
    while i_channel < (*p_sc).m_param.cNumChannels {
        let p_dc = (*p_sc).MBInfo.iBlockDC[i_channel].as_mut_ptr();
        let p_data = (*p_sc).pPlane[i_channel];

        if i_channel > 0 && cf == YUV_422 {
            let mut i = 0;
            while i < 8 {
                *p_dc.add(i) = *p_data.add(blk_offset_uv_422[i] as usize);
                i += 1;
            }
        } else if i_channel > 0 && cf == YUV_420 {
            let mut i = 0;
            while i < 4 {
                *p_dc.add(i) = *p_data.add(blk_offset_uv[i] as usize);
                i += 1;
            }
        } else {
            let mut i = 0;
            while i < 16 {
                *p_dc.add(i) = *p_data.add(dct_index[2][i] as usize);
                i += 1;
            }
        }

        i_channel += 1;
    }

    ICERR_OK
}

/// Original function: `predMacroblockEnc` at `original/jxrlib/image/encode/strPredQuantEnc.c:109`.
pub unsafe fn pred_macroblock_enc(p_sc: *mut CWMImageStrCodec) {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        (*p_sc).m_param.cNumChannels as Int
    };
    let mb_x = (*p_sc).cColumn - 1;
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let i_dcac_pred_mode = get_dcac_pred_mode(p_sc, mb_x);
    let i_dc_pred_mode = i_dcac_pred_mode & 0x3;
    let i_ad_pred_mode = i_dcac_pred_mode & 0xC;
    let i_ac_pred_mode = get_ac_pred_mode(p_mb_info, cf);

    (*p_mb_info).iOrientation = 2 - i_ac_pred_mode;
    update_pred_info(p_sc, p_mb_info, mb_x, cf);

    let mut i = 0;
    while i < i_channels {
        let p_org = (*p_mb_info).iBlockDC[i as usize].as_mut_ptr();

        if i_dc_pred_mode == 1 {
            *p_org.add(0) -= (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).iDC;
        } else if i_dc_pred_mode == 0 {
            *p_org.add(0) -= (*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).iDC;
        } else if i_dc_pred_mode == 2 {
            *p_org.add(0) -= ((*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).iDC
                + (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).iDC)
                >> 1;
        }

        if i_ad_pred_mode == 4 {
            let p_ref = (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).piAD;
            *p_org.add(4) -= *p_ref.add(3);
            *p_org.add(8) -= *p_ref.add(4);
            *p_org.add(12) -= *p_ref.add(5);
        } else if i_ad_pred_mode == 0 {
            let p_ref = (*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).piAD;
            *p_org.add(1) -= *p_ref.add(0);
            *p_org.add(2) -= *p_ref.add(1);
            *p_org.add(3) -= *p_ref.add(2);
        }

        let p_org = (*p_sc).pPlane[i as usize];
        if i_ac_pred_mode == 1 {
            let mut k = 0;
            while k <= 192 {
                let mut j = 48;
                while j > 0 {
                    *p_org.add(k + j + 10) -= *p_org.add(k + j + 10 - 16);
                    *p_org.add(k + j + 2) -= *p_org.add(k + j + 2 - 16);
                    *p_org.add(k + j + 9) -= *p_org.add(k + j + 9 - 16);
                    j -= 16;
                }
                k += 64;
            }
        } else if i_ac_pred_mode == 0 {
            let mut k = 0;
            while k < 64 {
                let mut j = 192;
                while j > 0 {
                    *p_org.add(k + j + 5) -= *p_org.add(k + j + 5 - 64);
                    *p_org.add(k + j + 1) -= *p_org.add(k + j + 1 - 64);
                    *p_org.add(k + j + 6) -= *p_org.add(k + j + 6 - 64);
                    j -= 64;
                }
                k += 16;
            }
        }

        i += 1;
    }

    if cf == YUV_420 {
        i = 1;
        while i < 3 {
            let p_org = (*p_mb_info).iBlockDC[i as usize].as_mut_ptr();

            if i_dc_pred_mode == 1 {
                *p_org.add(0) -= (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).iDC;
            } else if i_dc_pred_mode == 0 {
                *p_org.add(0) -= (*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).iDC;
            } else if i_dc_pred_mode == 2 {
                *p_org.add(0) -= ((*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).iDC
                    + (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).iDC
                    + 1)
                    >> 1;
            }

            if i_ad_pred_mode == 4 {
                *p_org.add(2) -= *(*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).piAD.add(1);
            } else if i_ad_pred_mode == 0 {
                *p_org.add(1) -= *(*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).piAD.add(0);
            }

            let p_org = (*p_sc).pPlane[i as usize];
            if i_ac_pred_mode == 1 {
                let mut j = 16;
                while j <= 48 {
                    *p_org.add(j + 10) -= *p_org.add(j + 10 - 16);
                    *p_org.add(j + 2) -= *p_org.add(j + 2 - 16);
                    *p_org.add(j + 9) -= *p_org.add(j + 9 - 16);
                    j += 32;
                }
            } else if i_ac_pred_mode == 0 {
                let mut j = 32;
                while j <= 48 {
                    *p_org.add(j + 5) -= *p_org.add(j + 5 - 32);
                    *p_org.add(j + 1) -= *p_org.add(j + 1 - 32);
                    *p_org.add(j + 6) -= *p_org.add(j + 6 - 32);
                    j += 16;
                }
            }

            i += 1;
        }
    } else if cf == YUV_422 {
        i = 1;
        while i < 3 {
            let p_org = (*p_mb_info).iBlockDC[i as usize].as_mut_ptr();

            if i_dc_pred_mode == 1 {
                *p_org.add(0) -= (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).iDC;
            } else if i_dc_pred_mode == 0 {
                *p_org.add(0) -= (*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).iDC;
            } else if i_dc_pred_mode == 2 {
                *p_org.add(0) -= ((*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).iDC
                    + (*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).iDC
                    + 1)
                    >> 1;
            }

            if i_ad_pred_mode == 4 {
                *p_org.add(4) -= *(*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).piAD.add(4);
                *p_org.add(6) -= *p_org.add(2);
                *p_org.add(2) -= *(*(*p_sc).PredInfoPrevRow[i as usize].add(mb_x)).piAD.add(3);
            } else if i_ad_pred_mode == 0 {
                *p_org.add(4) -= *(*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).piAD.add(4);
                *p_org.add(1) -= *(*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).piAD.add(0);
                *p_org.add(5) -= *(*(*p_sc).PredInfo[i as usize].add(mb_x - 1)).piAD.add(2);
            } else if i_dc_pred_mode == 1 {
                *p_org.add(6) -= *p_org.add(2);
            }

            let p_org = (*p_sc).pPlane[i as usize];
            if i_ac_pred_mode == 1 {
                let mut j = 48;
                while j > 0 {
                    let mut k = 0;
                    while k <= 64 {
                        *p_org.add(j + k + 10) -= *p_org.add(j + k + 10 - 16);
                        *p_org.add(j + k + 2) -= *p_org.add(j + k + 2 - 16);
                        *p_org.add(j + k + 9) -= *p_org.add(j + k + 9 - 16);
                        k += 64;
                    }
                    j -= 16;
                }
            } else if i_ac_pred_mode == 0 {
                let mut j = 64;
                while j <= 112 {
                    *p_org.add(j + 5) -= *p_org.add(j + 5 - 64);
                    *p_org.add(j + 1) -= *p_org.add(j + 1 - 64);
                    *p_org.add(j + 6) -= *p_org.add(j + 6 - 64);
                    j += 16;
                }
            }

            i += 1;
        }
    }
}

/// Original function: `NumOnes` at `original/jxrlib/image/encode/strPredQuantEnc.c:280`.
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

/// Original function: `predCBPCEnc` at `original/jxrlib/image/encode/strPredQuantEnc.c:294`.
pub unsafe fn pred_cbpc_enc(
    p_sc: *mut CWMImageStrCodec,
    i_cbp: Int,
    mb_x: usize,
    _mb_y: usize,
    mut c: usize,
    p_model: *mut CCBPModel,
) -> Int {
    let mut i_pred_cbp: Int;
    let i_n_orig = num_ones(i_cbp);
    let i_n_diff = AVG_NDIFF;

    if (*p_sc).m_bCtxLeft != 0 {
        if (*p_sc).m_bCtxTop != 0 {
            i_pred_cbp = 1;
        } else {
            let i_top_cbp = (*(*p_sc).PredInfoPrevRow[c].add(mb_x)).iCBP;
            i_pred_cbp = (i_top_cbp >> 10) & 1;
        }
    } else {
        let i_left_cbp = (*(*p_sc).PredInfo[c].add(mb_x - 1)).iCBP;
        i_pred_cbp = (i_left_cbp >> 5) & 1;
    }

    i_pred_cbp |= (i_cbp & 0x3300) << 2;
    i_pred_cbp |= (i_cbp & 0xcc) << 6;
    i_pred_cbp |= (i_cbp & 0x33) << 2;
    i_pred_cbp |= (i_cbp & 0x11) << 1;
    i_pred_cbp |= (i_cbp & 0x2) << 3;

    if c != 0 {
        c = 1;
    }
    let i_retval = if (*p_model).m_iState[c] == 0 {
        i_pred_cbp ^ i_cbp
    } else if (*p_model).m_iState[c] == 1 {
        i_cbp
    } else {
        i_cbp ^ 0xffff
    };

    (*p_model).m_iCount0[c] += i_n_orig - i_n_diff;
    if ((*p_model).m_iCount0[c] + 16) as u32 >= 32 {
        if (*p_model).m_iCount0[c] < 0 {
            (*p_model).m_iCount0[c] = -16;
        } else {
            (*p_model).m_iCount0[c] = 15;
        }
    }

    (*p_model).m_iCount1[c] += 16 - i_n_orig - i_n_diff;
    if ((*p_model).m_iCount1[c] + 16) as u32 >= 32 {
        if (*p_model).m_iCount1[c] < 0 {
            (*p_model).m_iCount1[c] = -16;
        } else {
            (*p_model).m_iCount1[c] = 15;
        }
    }

    if (*p_model).m_iCount0[c] < 0 {
        if (*p_model).m_iCount0[c] < (*p_model).m_iCount1[c] {
            (*p_model).m_iState[c] = 1;
        } else {
            (*p_model).m_iState[c] = 2;
        }
    } else if (*p_model).m_iCount1[c] < 0 {
        (*p_model).m_iState[c] = 2;
    } else {
        (*p_model).m_iState[c] = 0;
    }

    i_retval
}

/// Original function: `predCBPC420Enc` at `original/jxrlib/image/encode/strPredQuantEnc.c:356`.
pub unsafe fn pred_cbpc420_enc(
    p_sc: *mut CWMImageStrCodec,
    i_cbp: Int,
    mb_x: usize,
    _mb_y: usize,
    c: usize,
    p_model: *mut CCBPModel,
) -> Int {
    let mut i_pred_cbp: Int;
    let i_n_orig = num_ones(i_cbp) * 4;
    let i_n_diff = AVG_NDIFF;

    if (*p_sc).m_bCtxLeft != 0 {
        if (*p_sc).m_bCtxTop != 0 {
            i_pred_cbp = 1;
        } else {
            let i_top_cbp = (*(*p_sc).PredInfoPrevRow[c].add(mb_x)).iCBP;
            i_pred_cbp = (i_top_cbp >> 2) & 1;
        }
    } else {
        let i_left_cbp = (*(*p_sc).PredInfo[c].add(mb_x - 1)).iCBP;
        i_pred_cbp = (i_left_cbp >> 1) & 1;
    }

    i_pred_cbp |= (i_cbp & 0x1) << 1;
    i_pred_cbp |= (i_cbp & 0x3) << 2;

    let i_retval = if (*p_model).m_iState[1] == 0 {
        i_pred_cbp ^ i_cbp
    } else if (*p_model).m_iState[1] == 1 {
        i_cbp
    } else {
        i_cbp ^ 0xf
    };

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

    i_retval
}

/// Original function: `predCBPC422Enc` at `original/jxrlib/image/encode/strPredQuantEnc.c:414`.
pub unsafe fn pred_cbpc422_enc(
    p_sc: *mut CWMImageStrCodec,
    i_cbp: Int,
    mb_x: usize,
    _mb_y: usize,
    c: usize,
    p_model: *mut CCBPModel,
) -> Int {
    let mut i_pred_cbp: Int;
    let i_n_orig = num_ones(i_cbp) * 2;
    let i_n_diff = AVG_NDIFF;

    if (*p_sc).m_bCtxLeft != 0 {
        if (*p_sc).m_bCtxTop != 0 {
            i_pred_cbp = 1;
        } else {
            let i_top_cbp = (*(*p_sc).PredInfoPrevRow[c].add(mb_x)).iCBP;
            i_pred_cbp = (i_top_cbp >> 6) & 1;
        }
    } else {
        let i_left_cbp = (*(*p_sc).PredInfo[c].add(mb_x - 1)).iCBP;
        i_pred_cbp = (i_left_cbp >> 1) & 1;
    }

    i_pred_cbp |= (i_cbp & 0x1) << 1;
    i_pred_cbp |= (i_cbp & 0x3) << 2;
    i_pred_cbp |= (i_cbp & 0xc) << 2;
    i_pred_cbp |= (i_cbp & 0x30) << 2;

    let i_retval = if (*p_model).m_iState[1] == 0 {
        i_pred_cbp ^ i_cbp
    } else if (*p_model).m_iState[1] == 1 {
        i_cbp
    } else {
        i_cbp ^ 0xff
    };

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

    i_retval
}

/// Original function: `predCBPEnc` at `original/jxrlib/image/encode/strPredQuantEnc.c:474`.
pub unsafe fn pred_cbp_enc(p_sc: *mut CWMImageStrCodec, p_context: *mut CCodingContext) {
    let mb_x = (*p_sc).cColumn - 1;
    let mb_y = (*p_sc).cRow - 1;
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);

    let mut i_channel = 0;
    while i_channel < (*p_sc).m_param.cNumChannels {
        let cf = (*p_sc).m_param.cfColorFormat;
        let b_uv = i_channel > 0;
        let i_num_block = if b_uv {
            if cf == YUV_422 {
                8
            } else if cf == YUV_420 {
                4
            } else {
                16
            }
        } else {
            16
        };
        let p_offset = if i_num_block == 4 {
            blk_offset_uv.as_ptr()
        } else if i_num_block == 8 {
            blk_offset_uv_422.as_ptr()
        } else {
            blk_offset.as_ptr()
        };
        let model_index = if b_uv { 1 } else { 0 };
        let threshold = (1 << (*p_context).m_aModelAC.m_iFlcBits[model_index]) - 1;
        let threshold2 = threshold * 2 + 1;
        let mut i_cbp = 0;

        let mut j = 0;
        while j < i_num_block {
            let p_data = (*p_sc).pPlane[i_channel].add(*p_offset.add(j) as usize);
            let mut i = 1;
            while i < 16 {
                if (*p_data.add(i) + threshold) as u32 >= threshold2 as u32 {
                    i_cbp |= 1 << j;
                    break;
                }
                i += 1;
            }
            j += 1;
        }

        (*p_mb_info).iCBP[i_channel] = i_cbp;
        (*(*p_sc).PredInfo[i_channel].add(mb_x)).iCBP = i_cbp;

        if i_num_block == 16 {
            (*p_mb_info).iDiffCBP[i_channel] = pred_cbpc_enc(
                p_sc,
                (*p_mb_info).iCBP[i_channel],
                mb_x,
                mb_y,
                i_channel,
                std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
            );
        } else if i_num_block == 8 {
            (*p_mb_info).iDiffCBP[i_channel] = pred_cbpc422_enc(
                p_sc,
                (*p_mb_info).iCBP[i_channel],
                mb_x,
                mb_y,
                i_channel,
                std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
            );
        } else {
            (*p_mb_info).iDiffCBP[i_channel] = pred_cbpc420_enc(
                p_sc,
                (*p_mb_info).iCBP[i_channel],
                mb_x,
                mb_y,
                i_channel,
                std::ptr::addr_of_mut!((*p_context).m_aCBPModel),
            );
        }

        i_channel += 1;
    }
}
