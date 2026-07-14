// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use super::decode::{
    allocate_coding_context_dec, free_coding_context_dec, reset_coding_context_dec,
    CWMDecoderParameters,
};
use super::postprocess::{init_post_proc, term_post_proc};
use super::segdec::{decode_macroblock_dc, decode_macroblock_highpass, decode_macroblock_lowpass};
use super::str_inv_transform::{
    inv_transform_macroblock, inv_transform_macroblock_altered_operators_hard,
};
use super::str_pred_quant_dec::{dequantize_macroblock, pred_ac_dec, pred_dcac_dec};
use crate::image::sys::perf_timer_ansi::{
    perf_timer_copy_start_time, perf_timer_delete, perf_timer_new, perf_timer_start,
    perf_timer_stop,
};
use crate::image::sys::str_pred_quant::{
    allocate_pred_info, free_pred_info, update_pred_info, QPFRACBITS, SHIFTZERO,
};
use crate::image::sys::strcodec::{
    advance_mr_ptr, advance_one_mb_row, allocate_bit_io_info, allocate_quantizer,
    allocate_tile_info, attach_is_read, attach_sb, check_image_buffer, detach_is_read, detach_sb,
    dquant_bits, flush_to_byte, flush_to_byte_sb, format_quantizer, free_quantizer, free_tile_info,
    get_bit16, get_bit32, get_bit32_sb, get_byte_read_sb, get_pos_read, get_tile_pos, idx_cc,
    idx_cc_420, init_mr_ptr, output_perf_timer_report, read_is, set_bit_io_pointers,
    set_uniform_quantizer, swap_mr_ptr, tagBitIOInfo, tagCWMIQuantizer, tagSimpleBitIO,
    use_dc_quantizer, use_lp_quantizer, CWMImageStrCodec, CWMImageStrCodecParameters,
    ImageDataProc, MAX_CHANNELS, PACKETLENGTH,
};
use crate::image::sys::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMImageBufferInfo, tagCWMImageInfo, BD_LONG, BD_MAX, FREQUENCY,
    LOG_MAX_TILES, OL_NONE, OL_ONE, O_FLIPH, O_FLIPV, O_FLIPVH, O_RCW, O_RCW_FLIPV, O_RCW_FLIPVH,
    SB_ALL, SB_DC_ONLY, SB_ISOLATED, SB_NO_FLEXBITS, SB_NO_HIGHPASS, SPATIAL,
};
use crate::jxrgluelib::jxrglue::{
    BD_1alt, BD_1, BD_10, BD_16, BD_16F, BD_16S, BD_32, BD_32F, BD_32S, BD_5, BD_565, BD_8, CF_RGB,
    CF_RGBE, CMYK, NCOMPONENT, YUV_420, YUV_422, YUV_444, Y_ONLY,
};
use crate::{
    Bool, CccOpaque, CccTodo, Int, PixelI, WMP_errSuccess, FALSE, I16, I32, ICERR_ERROR, ICERR_OK,
    TRUE, U16, U32, U8,
};

pub const CODEC_VERSION: U32 = 1;
pub const CODEC_SUBVERSION: usize = 0;
pub const CODEC_SUBVERSION_NEWSCALING_SOFT_TILES: U32 = 1;
pub const CODEC_SUBVERSION_NEWSCALING_HARD_TILES: U32 = 9;
pub const CBLK_CHROMAS: [Int; 9] = [0, 4, 8, 16, 16, 16, 16, 0, 0];

/// Original union: `uif` at `original/jxrlib/image/decode/strdec.c:466`.
#[derive(Debug, Clone, Default)]
pub struct uif {
    pub i: CccOpaque,
    pub f: CccOpaque,
}

/// Original function: `readQuantizerSB` at `original/jxrlib/image/decode/strdec.c:53`.
pub unsafe fn read_quantizer_sb(
    p_qp_index: *mut U8,
    p_io: *mut tagSimpleBitIO,
    c_channel: usize,
) -> U8 {
    let mut c_ch_mode = 0;

    if c_channel >= MAX_CHANNELS {
        return 0;
    }

    if c_channel > 1 {
        c_ch_mode = get_bit32_sb(p_io, 2) as U8;
    }

    *p_qp_index.add(0) = get_bit32_sb(p_io, 8) as U8;

    if c_ch_mode == 1 {
        *p_qp_index.add(1) = get_bit32_sb(p_io, 8) as U8;
    } else if c_ch_mode > 0 {
        let mut i = 1;
        while i < c_channel {
            *p_qp_index.add(i) = get_bit32_sb(p_io, 8) as U8;
            i += 1;
        }
    }

    c_ch_mode
}

/// Original function: `readQuantizer` at `original/jxrlib/image/decode/strdec.c:78`.
pub unsafe fn read_quantizer(
    p_quantizer: *mut *mut tagCWMIQuantizer,
    p_io: *mut tagBitIOInfo,
    c_channel: usize,
    i_pos: usize,
) -> U8 {
    let mut c_ch_mode = 0;

    if c_channel > 1 {
        c_ch_mode = get_bit16(p_io, 2) as U8;
    }

    (*(*p_quantizer.add(0)).add(i_pos)).iIndex = get_bit16(p_io, 8) as U8;

    if c_ch_mode == 1 {
        (*(*p_quantizer.add(1)).add(i_pos)).iIndex = get_bit16(p_io, 8) as U8;
    } else if c_ch_mode > 0 {
        let mut i = 1;
        while i < c_channel {
            (*(*p_quantizer.add(i)).add(i_pos)).iIndex = get_bit16(p_io, 8) as U8;
            i += 1;
        }
    }

    c_ch_mode
}

/// Original function: `readPacketHeader` at `original/jxrlib/image/decode/strdec.c:102`.
pub unsafe fn read_packet_header(p_io: *mut tagBitIOInfo, _pt_packet_type: U8, _p_id: U8) -> Int {
    if get_bit16(p_io, 8) != 0 || get_bit16(p_io, 8) != 0 || get_bit16(p_io, 8) != 1 {
        return ICERR_ERROR;
    }
    get_bit16(p_io, 8);
    ICERR_OK
}

/// Original function: `readTileHeaderDC` at `original/jxrlib/image/decode/strdec.c:112`.
pub unsafe fn read_tile_header_dc(p_sc: *mut CWMImageStrCodec, p_io: *mut tagBitIOInfo) -> Int {
    if ((*p_sc).m_param.uQPMode & 1) != 0 {
        let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);

        if (*p_sc).cTileRow + (*p_sc).cTileColumn == 0 {
            let mut i_tile = 0;
            while i_tile <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
                if allocate_quantizer(
                    (*(*p_sc).pTile.add(i_tile as usize))
                        .pQuantizerDC
                        .as_mut_ptr(),
                    (*p_sc).m_param.cNumChannels,
                    1,
                ) != ICERR_OK
                {
                    return ICERR_ERROR;
                }
                i_tile += 1;
            }
        }

        (*p_tile).cChModeDC = read_quantizer(
            (*p_tile).pQuantizerDC.as_mut_ptr(),
            p_io,
            (*p_sc).m_param.cNumChannels,
            0,
        );
        format_quantizer(
            (*p_tile).pQuantizerDC.as_mut_ptr(),
            (*p_tile).cChModeDC,
            (*p_sc).m_param.cNumChannels,
            0,
            TRUE,
            (*p_sc).m_param.bScaledArith,
        );
    }

    ICERR_OK
}

/// Original function: `readTileHeaderLP` at `original/jxrlib/image/decode/strdec.c:130`.
pub unsafe fn read_tile_header_lp(p_sc: *mut CWMImageStrCodec, p_io: *mut tagBitIOInfo) -> Int {
    if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY && ((*p_sc).m_param.uQPMode & 2) != 0 {
        let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);

        (*p_tile).bUseDC = if get_bit16(p_io, 1) == 1 { TRUE } else { FALSE };
        (*p_tile).cBitsLP = 0;
        (*p_tile).cNumQPLP = 1;

        if (*p_sc).cTileRow > 0 {
            free_quantizer((*p_tile).pQuantizerLP.as_mut_ptr());
        }

        if (*p_tile).bUseDC == TRUE {
            if allocate_quantizer(
                (*p_tile).pQuantizerLP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                (*p_tile).cNumQPLP as usize,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }
            use_dc_quantizer(p_sc, (*p_sc).cTileColumn);
        } else {
            (*p_tile).cNumQPLP = get_bit16(p_io, 4) as U8 + 1;
            (*p_tile).cBitsLP = dquant_bits((*p_tile).cNumQPLP);

            if allocate_quantizer(
                (*p_tile).pQuantizerLP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                (*p_tile).cNumQPLP as usize,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }

            let mut i = 0;
            while i < (*p_tile).cNumQPLP {
                (*p_tile).cChModeLP[i as usize] = read_quantizer(
                    (*p_tile).pQuantizerLP.as_mut_ptr(),
                    p_io,
                    (*p_sc).m_param.cNumChannels,
                    i as usize,
                );
                format_quantizer(
                    (*p_tile).pQuantizerLP.as_mut_ptr(),
                    (*p_tile).cChModeLP[i as usize],
                    (*p_sc).m_param.cNumChannels,
                    i as usize,
                    TRUE,
                    (*p_sc).m_param.bScaledArith,
                );
                i += 1;
            }
        }
    }

    ICERR_OK
}

/// Original function: `readTileHeaderHP` at `original/jxrlib/image/decode/strdec.c:165`.
pub unsafe fn read_tile_header_hp(p_sc: *mut CWMImageStrCodec, p_io: *mut tagBitIOInfo) -> Int {
    if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY
        && (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS
        && ((*p_sc).m_param.uQPMode & 4) != 0
    {
        let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);

        (*p_tile).bUseLP = if get_bit16(p_io, 1) == 1 { TRUE } else { FALSE };
        (*p_tile).cBitsHP = 0;
        (*p_tile).cNumQPHP = 1;

        if (*p_sc).cTileRow > 0 {
            free_quantizer((*p_tile).pQuantizerHP.as_mut_ptr());
        }

        if (*p_tile).bUseLP == TRUE {
            (*p_tile).cNumQPHP = (*p_tile).cNumQPLP;
            if allocate_quantizer(
                (*p_tile).pQuantizerHP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                (*p_tile).cNumQPHP as usize,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }
            use_lp_quantizer(p_sc, (*p_tile).cNumQPHP as usize, (*p_sc).cTileColumn);
        } else {
            (*p_tile).cNumQPHP = get_bit16(p_io, 4) as U8 + 1;
            (*p_tile).cBitsHP = dquant_bits((*p_tile).cNumQPHP);

            if allocate_quantizer(
                (*p_tile).pQuantizerHP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                (*p_tile).cNumQPHP as usize,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }

            let mut i = 0;
            while i < (*p_tile).cNumQPHP {
                (*p_tile).cChModeHP[i as usize] = read_quantizer(
                    (*p_tile).pQuantizerHP.as_mut_ptr(),
                    p_io,
                    (*p_sc).m_param.cNumChannels,
                    i as usize,
                );
                format_quantizer(
                    (*p_tile).pQuantizerHP.as_mut_ptr(),
                    (*p_tile).cChModeHP[i as usize],
                    (*p_sc).m_param.cNumChannels,
                    i as usize,
                    FALSE,
                    (*p_sc).m_param.bScaledArith,
                );
                i += 1;
            }
        }
    }

    ICERR_OK
}

/// Original function: `readPackets` at `original/jxrlib/image/decode/strdec.c:201`.
pub unsafe fn read_packets(p_sc: *mut CWMImageStrCodec) -> Int {
    if (*p_sc).cColumn == 0 && (*p_sc).cRow == (*p_sc).WMISCP.uiTileY[(*p_sc).cTileRow] as usize {
        if (*p_sc).m_bSecondary != 0 {
            if (*p_sc).cNumBitIO > 0 {
                let mut k = 0usize;
                while k <= (*p_sc).WMISCP.cNumOfSliceMinus1V as usize {
                    reset_coding_context_dec((*p_sc).m_pCodingContext.add(k));
                    k += 1;
                }
            } else {
                reset_coding_context_dec((*p_sc).m_pCodingContext.add(0));
            }
        } else {
            let mut k = 0usize;
            while k < (*p_sc).cNumBitIO {
                if !(*p_sc).ppWStream.is_null() {
                    let c_bands = if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
                        1usize
                    } else {
                        (*p_sc).cSB as usize
                    };
                    let pp_ws = (*p_sc).ppWStream.add(
                        ((*p_sc).WMISCP.cNumOfSliceMinus1V as usize + 1)
                            * (*p_sc).cTileRow
                            * c_bands
                            + k / c_bands * c_bands
                            + (k % c_bands),
                    );

                    if (*p_sc).cTileRow > 0 && !(*(*(*p_sc).m_ppBitIO.add(k))).pWS.is_null() {
                        detach_is_read(p_sc, *(*p_sc).m_ppBitIO.add(k));
                    }

                    if !(*pp_ws).is_null() {
                        attach_is_read(*(*p_sc).m_ppBitIO.add(k), *pp_ws, p_sc);
                    }
                } else {
                    if (*p_sc).cTileRow > 0 {
                        detach_is_read(p_sc, *(*p_sc).m_ppBitIO.add(k));
                    }
                    ((*(*p_sc).WMISCP.pWStream).SetPos.unwrap_unchecked())(
                        (*p_sc).WMISCP.pWStream,
                        *(*p_sc)
                            .pIndexTable
                            .add((*p_sc).cNumBitIO * (*p_sc).cTileRow + k)
                            + (*p_sc).cHeaderSize,
                    );
                    attach_is_read(*(*p_sc).m_ppBitIO.add(k), (*p_sc).WMISCP.pWStream, p_sc);
                }
                k += 1;
            }

            if (*p_sc).cNumBitIO == 0 {
                detach_is_read(p_sc, (*p_sc).pIOHeader);
                if !(*p_sc).ppWStream.is_null() {
                    attach_is_read((*p_sc).pIOHeader, *(*p_sc).ppWStream.add(0), p_sc);
                } else {
                    ((*(*p_sc).WMISCP.pWStream).SetPos.unwrap_unchecked())(
                        (*p_sc).WMISCP.pWStream,
                        (*p_sc).cHeaderSize,
                    );
                    attach_is_read((*p_sc).pIOHeader, (*p_sc).WMISCP.pWStream, p_sc);
                }
            }

            k = 0;
            while k <= (*p_sc).WMISCP.cNumOfSliceMinus1V as usize {
                let p_id = (((*p_sc).cTileRow * ((*p_sc).WMISCP.cNumOfSliceMinus1V as usize + 1)
                    + k)
                    & 0x1f) as U8;

                if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
                    let p_io = if (*p_sc).cNumBitIO == 0 {
                        (*p_sc).pIOHeader
                    } else {
                        *(*p_sc).m_ppBitIO.add(k)
                    };

                    if p_io.is_null() || read_packet_header(p_io, 0, p_id) != ICERR_OK {
                        return ICERR_ERROR;
                    }
                    (*(*p_sc).m_pCodingContext.add(k)).m_iTrimFlexBits =
                        if (*p_sc).m_param.bTrimFlexbitsFlag != 0 {
                            get_bit16(p_io, 4) as Int
                        } else {
                            0
                        };
                } else {
                    let p_io_dc = *(*p_sc).m_ppBitIO.add(k * (*p_sc).cSB as usize);
                    if p_io_dc.is_null() || read_packet_header(p_io_dc, 1, p_id) != ICERR_OK {
                        return ICERR_ERROR;
                    }
                    if (*p_sc).cSB > 1 {
                        let p_io_lp = *(*p_sc).m_ppBitIO.add(k * (*p_sc).cSB as usize + 1);
                        if p_io_lp.is_null() || read_packet_header(p_io_lp, 2, p_id) != ICERR_OK {
                            return ICERR_ERROR;
                        }
                    }
                    if (*p_sc).cSB > 2 {
                        let p_io_ac = *(*p_sc).m_ppBitIO.add(k * (*p_sc).cSB as usize + 2);
                        if p_io_ac.is_null() || read_packet_header(p_io_ac, 3, p_id) != ICERR_OK {
                            return ICERR_ERROR;
                        }
                    }
                    if (*p_sc).cSB > 3 {
                        let p_io_fl = *(*p_sc).m_ppBitIO.add(k * (*p_sc).cSB as usize + 3);
                        if p_io_fl.is_null() {
                            return ICERR_ERROR;
                        }
                        read_packet_header(p_io_fl, 4, p_id);
                        (*(*p_sc).m_pCodingContext.add(k)).m_iTrimFlexBits =
                            if (*p_sc).m_param.bTrimFlexbitsFlag != 0 {
                                get_bit16(p_io_fl, 4) as Int
                            } else {
                                0
                            };
                    }
                }

                reset_coding_context_dec((*p_sc).m_pCodingContext.add(k));
                k += 1;
            }
        }
    }

    if (*p_sc).m_bCtxLeft != 0 && (*p_sc).m_bCtxTop != 0 && (*p_sc).m_bSecondary == FALSE {
        let p_context = (*p_sc).m_pCodingContext.add((*p_sc).cTileColumn);

        read_tile_header_dc(p_sc, (*p_context).m_pIODC);
        if !(*p_sc).m_pNextSC.is_null() {
            read_tile_header_dc((*p_sc).m_pNextSC, (*p_context).m_pIODC);
        }
        if (*p_sc).cSB > 1 {
            read_tile_header_lp(p_sc, (*p_context).m_pIOLP);
            if !(*p_sc).m_pNextSC.is_null() {
                read_tile_header_lp((*p_sc).m_pNextSC, (*p_context).m_pIOLP);
            }
        }
        if (*p_sc).cSB > 2 {
            read_tile_header_hp(p_sc, (*p_context).m_pIOAC);
            if !(*p_sc).m_pNextSC.is_null() {
                read_tile_header_hp((*p_sc).m_pNextSC, (*p_context).m_pIOAC);
            }
        }
    }

    ICERR_OK
}

/// Original function: `processMacroblockDec` at `original/jxrlib/image/decode/strdec.c:309`.
pub unsafe fn process_macroblock_dec(mut pSC: *mut CWMImageStrCodec) -> Int {
    let ol_overlap = (*pSC).WMISCP.olOverlap;
    let bottom = (*pSC).cRow == (*pSC).cmbHeight;
    let bottom_or_right = bottom || (*pSC).cColumn == (*pSC).cmbWidth;
    let mut result = ICERR_OK;
    let jend = (!(*pSC).m_pNextSC.is_null()) as usize;
    let mut j = 0;

    while j <= jend {
        if !bottom_or_right {
            get_tile_pos(pSC, (*pSC).cColumn, (*pSC).cRow);

            if jend != 0 {
                (*(*pSC).m_pNextSC).cTileColumn = (*pSC).cTileColumn;
                (*(*pSC).m_pNextSC).cTileRow = (*pSC).cTileRow;
            }

            let p_context = (*pSC).m_pCodingContext.add((*pSC).cTileColumn);

            if read_packets(pSC) != ICERR_OK {
                return ICERR_ERROR;
            }

            if (*(*pSC).m_Dparam).bDecodeFullFrame == 0
                && (*pSC).cColumn == (*pSC).WMISCP.uiTileX[(*pSC).cTileColumn] as usize
            {
                let r_left = (*(*pSC).m_Dparam).cROILeftX;
                let r_right = (*(*pSC).m_Dparam).cROIRightX;
                let r_top = (*(*pSC).m_Dparam).cROITopY;
                let r_bottom = (*(*pSC).m_Dparam).cROIBottomY;
                let r_ext = if ol_overlap == OL_NONE {
                    0
                } else if ol_overlap == OL_ONE {
                    2
                } else {
                    10
                };
                let t_left = (*pSC).cColumn * 16;
                let t_top = (*pSC).WMISCP.uiTileY[(*pSC).cTileRow] as usize * 16;
                let t_right = if (*pSC).cTileColumn != (*pSC).WMISCP.cNumOfSliceMinus1V as usize {
                    (*pSC).WMISCP.uiTileX[(*pSC).cTileColumn + 1] as usize
                } else {
                    (*pSC).cmbWidth
                } * 16;
                let t_bottom = if (*pSC).cTileRow != (*pSC).WMISCP.cNumOfSliceMinus1H as usize {
                    (*pSC).WMISCP.uiTileY[(*pSC).cTileRow + 1] as usize
                } else {
                    (*pSC).cmbHeight
                } * 16;

                (*p_context).m_bInROI = if r_left >= t_right + r_ext
                    || r_top >= t_bottom + r_ext
                    || t_left > r_right + r_ext
                    || t_top > r_bottom + r_ext
                    || (*pSC).cRow * 16 > r_bottom + r_ext
                {
                    FALSE
                } else {
                    TRUE
                };
            }

            if (*(*pSC).m_Dparam).bDecodeFullFrame != 0 || (*p_context).m_bInROI != 0 {
                result =
                    decode_macroblock_dc(pSC, p_context, (*pSC).cColumn as Int, (*pSC).cRow as Int);
                if result != ICERR_OK {
                    return result;
                }

                if (*(*pSC).m_Dparam).bDecodeLP != 0 {
                    result = decode_macroblock_lowpass(
                        pSC,
                        p_context,
                        (*pSC).cColumn as Int,
                        (*pSC).cRow as Int,
                    );
                    if result != ICERR_OK {
                        return result;
                    }
                }

                pred_dcac_dec(pSC);

                dequantize_macroblock(pSC);

                if (*(*pSC).m_Dparam).bDecodeHP != 0 {
                    result = decode_macroblock_highpass(
                        pSC,
                        p_context,
                        (*pSC).cColumn as Int,
                        (*pSC).cRow as Int,
                    );
                    if result != ICERR_OK {
                        return result;
                    }
                    pred_ac_dec(pSC);
                }

                update_pred_info(
                    pSC,
                    std::ptr::addr_of_mut!((*pSC).MBInfo),
                    (*pSC).cColumn,
                    (*pSC).m_param.cfColorFormat,
                );
            }
        }

        if (*(*pSC).m_Dparam).bDecodeFullFrame == 0
            && ((*pSC).cColumn * 16 > (*(*pSC).m_Dparam).cROIRightX + 25
                || (*pSC).cColumn * 16 + 25 < (*(*pSC).m_Dparam).cROILeftX
                || (*pSC).cRow * 16 > (*(*pSC).m_Dparam).cROIBottomY + 25
                || (*pSC).cRow * 16 + 25 < (*(*pSC).m_Dparam).cROITopY)
        {
        } else {
            ((*pSC).Transform.expect("CWMImageStrCodec.Transform"))(pSC);
        }

        if jend != 0 {
            (*(*pSC).m_pNextSC).cRow = (*pSC).cRow;
            (*(*pSC).m_pNextSC).cColumn = (*pSC).cColumn;
            pSC = (*pSC).m_pNextSC;
        }

        j += 1;
    }

    result
}

/// Original function: `inverseConvert` at `original/jxrlib/image/decode/strdec.c:415`.
pub unsafe fn inverse_convert(i_f: PixelI, p_rgb: *mut U8, p_e: *mut U8) {
    if i_f <= 0 {
        *p_rgb = 0;
        *p_e = 0;
    } else if (i_f >> 7) > 1 {
        *p_e = (i_f >> 7) as U8;
        *p_rgb = ((i_f & 0x7f) | 0x80) as U8;
    } else {
        *p_e = 1;
        *p_rgb = i_f as U8;
    }
}

/// Original function: `inverseConvertRGBE` at `original/jxrlib/image/decode/strdec.c:436`.
pub unsafe fn inverse_convert_rgbe(
    i_fr: PixelI,
    i_fg: PixelI,
    i_fb: PixelI,
    p_r: *mut U8,
    p_g: *mut U8,
    p_b: *mut U8,
    p_e: *mut U8,
) {
    let mut p_r_e = 0;
    let mut p_g_e = 0;
    let mut p_b_e = 0;

    inverse_convert(i_fr, p_r, &mut p_r_e);
    inverse_convert(i_fg, p_g, &mut p_g_e);
    inverse_convert(i_fb, p_b, &mut p_b_e);

    *p_e = std::cmp::max(std::cmp::max(p_r_e, p_g_e), p_b_e);

    if *p_e > p_r_e {
        let i_shift = *p_e - p_r_e;
        *p_r = (((*p_r as libc::c_int) * 2 + 1) >> (i_shift + 1)) as U8;
    }
    if *p_e > p_g_e {
        let i_shift = *p_e - p_g_e;
        *p_g = (((*p_g as libc::c_int) * 2 + 1) >> (i_shift + 1)) as U8;
    }
    if *p_e > p_b_e {
        let i_shift = *p_e - p_b_e;
        *p_b = (((*p_b as libc::c_int) * 2 + 1) >> (i_shift + 1)) as U8;
    }
}

/// Original function: `pixel2float` at `original/jxrlib/image/decode/strdec.c:464`.
pub unsafe fn pixel2float(h: PixelI, c: libc::c_char, lm: libc::c_uchar) -> libc::c_float {
    let lmshift: I32 = 1 << lm;

    let mut i_temp_h = h as I32;
    let s = i_temp_h >> 31;
    i_temp_h = (i_temp_h ^ s).wrapping_sub(s);

    let mut e = ((i_temp_h as u32) >> lm) as I32;
    let mut m = (i_temp_h & (lmshift - 1)) | lmshift;
    if e == 0 {
        m ^= lmshift;
        e = 1;
    }

    e += 127 - c as I32;
    while m < lmshift && e > 1 && m > 0 {
        e -= 1;
        m <<= 1;
    }
    if m < lmshift {
        e = 0;
    } else {
        m ^= lmshift;
    }
    m <<= 23 - lm;

    libc::c_float::from_bits(((s & 0x80000000_u32 as I32) | (e << 23) | m) as u32)
}

/// Original function: `backwardHalf` at `original/jxrlib/image/decode/strdec.c:504`.
pub unsafe fn backward_half(mut h_half: PixelI) -> U16 {
    let s = h_half >> 31;
    h_half = ((h_half & 0x7fff) ^ s).wrapping_sub(s);
    h_half as U16
}

/// Original function: `interpolateUV` at `original/jxrlib/image/decode/strdec.c:513`.
pub unsafe fn interpolate_uv(pSC: *mut CWMImageStrCodec) {
    let cf_ext = (*pSC).WMII.cfColorFormat;
    let c_width = (*pSC).cmbWidth * 16;
    let p_src_u = (*pSC).a0MBbuffer[1];
    let p_src_v = (*pSC).a0MBbuffer[2];
    let p_dst_u = (*pSC).pResU;
    let p_dst_v = (*pSC).pResV;
    let mut i_idx_s: usize = 0;
    let mut i_idx_d: usize = 0;

    if (*pSC).m_param.cfColorFormat == YUV_422 {
        let mut i_row = 0;
        while i_row < 16 {
            let mut i_column = 0;
            while i_column < c_width {
                i_idx_s = ((i_column >> 4) << 7) + idx_cc[i_row][(i_column >> 1) & 7] as usize;
                i_idx_d = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;

                *p_dst_u.add(i_idx_d) = *p_src_u.add(i_idx_s);
                *p_dst_v.add(i_idx_d) = *p_src_v.add(i_idx_s);

                if i_column > 0 {
                    let i_l = i_column - 2;
                    let i_idx_l = ((i_l >> 4) << 8) + idx_cc[i_row][i_l & 15] as usize;
                    let i_c = i_column - 1;
                    let i_idx_c = ((i_c >> 4) << 8) + idx_cc[i_row][i_c & 15] as usize;

                    *p_dst_u.add(i_idx_c) =
                        (*p_dst_u.add(i_idx_l) + *p_dst_u.add(i_idx_d) + 1) >> 1;
                    *p_dst_v.add(i_idx_c) =
                        (*p_dst_v.add(i_idx_l) + *p_dst_v.add(i_idx_d) + 1) >> 1;
                }

                i_column += 2;
            }

            i_idx_s = (((i_column - 1) >> 4) << 8) + idx_cc[i_row][(i_column - 1) & 15] as usize;
            *p_dst_u.add(i_idx_s) = *p_dst_u.add(i_idx_d);
            *p_dst_v.add(i_idx_s) = *p_dst_v.add(i_idx_d);

            i_row += 1;
        }
    } else {
        let c_shift = if cf_ext == YUV_422 { 3 } else { 4 };
        let mut i_column = 0;
        while i_column < c_width {
            let c_mb = (i_column >> 4) << (4 + c_shift);
            let c_pix = (i_column >> (4 - c_shift)) & ((1 << c_shift) - 1);

            let mut i_row = 0;
            while i_row < 16 {
                i_idx_s =
                    ((i_column >> 4) << 6) + idx_cc_420[i_row >> 1][(i_column >> 1) & 7] as usize;
                i_idx_d = c_mb + idx_cc[i_row][c_pix] as usize;

                *p_dst_u.add(i_idx_d) = *p_src_u.add(i_idx_s);
                *p_dst_v.add(i_idx_d) = *p_src_v.add(i_idx_s);

                if i_row > 0 {
                    let i_idx_t = c_mb + idx_cc[i_row - 2][c_pix] as usize;
                    let i_idx_c = c_mb + idx_cc[i_row - 1][c_pix] as usize;

                    *p_dst_u.add(i_idx_c) =
                        (*p_dst_u.add(i_idx_t) + *p_dst_u.add(i_idx_d) + 1) >> 1;
                    *p_dst_v.add(i_idx_c) =
                        (*p_dst_v.add(i_idx_t) + *p_dst_v.add(i_idx_d) + 1) >> 1;
                }

                i_row += 2;
            }

            i_idx_s = c_mb + idx_cc[15][c_pix] as usize;
            if (*pSC).cRow == (*pSC).cmbHeight {
                *p_dst_u.add(i_idx_s) = *p_dst_u.add(i_idx_d);
                *p_dst_v.add(i_idx_s) = *p_dst_v.add(i_idx_d);
            } else {
                let i_idx_b = ((i_column >> 4) << 6) + idx_cc_420[0][(i_column >> 1) & 7] as usize;

                *p_dst_u.add(i_idx_s) =
                    (*(*pSC).a1MBbuffer[1].add(i_idx_b) + *p_dst_u.add(i_idx_d) + 1) >> 1;
                *p_dst_v.add(i_idx_s) =
                    (*(*pSC).a1MBbuffer[2].add(i_idx_b) + *p_dst_v.add(i_idx_d) + 1) >> 1;
            }

            i_column += 2;
        }

        if cf_ext != YUV_422 {
            let mut i_row = 0;
            while i_row < 16 {
                let mut i_column = 1;
                while i_column < c_width - 2 {
                    let i_idx_l =
                        (((i_column - 1) >> 4) << 8) + idx_cc[i_row][(i_column - 1) & 15] as usize;

                    i_idx_d = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                    i_idx_s =
                        (((i_column + 1) >> 4) << 8) + idx_cc[i_row][(i_column + 1) & 15] as usize;

                    *p_dst_u.add(i_idx_d) =
                        (*p_dst_u.add(i_idx_s) + *p_dst_u.add(i_idx_l) + 1) >> 1;
                    *p_dst_v.add(i_idx_d) =
                        (*p_dst_v.add(i_idx_s) + *p_dst_v.add(i_idx_l) + 1) >> 1;

                    i_column += 2;
                }

                i_idx_d = (((c_width - 1) >> 4) << 8) + idx_cc[i_row][(c_width - 1) & 15] as usize;
                *p_dst_u.add(i_idx_d) = *p_dst_u.add(i_idx_s);
                *p_dst_v.add(i_idx_d) = *p_dst_v.add(i_idx_s);

                i_row += 1;
            }
        }
    }
}

/// Original function: `outputNChannel` at `original/jxrlib/image/decode/strdec.c:608`.
pub unsafe fn output_n_channel(
    pSC: *mut CWMImageStrCodec,
    i_first_row: usize,
    i_first_column: usize,
    c_width: usize,
    c_height: usize,
    i_shift: usize,
    i_bias: PixelI,
) {
    let p_ii = std::ptr::addr_of!((*pSC).WMII);
    let c_channel = if (*p_ii).cfColorFormat == Y_ONLY {
        1
    } else {
        (*pSC).WMISCP.cChannel
    };
    let n_len = (*pSC).WMISCP.nLenMantissaOrShift;
    let n_exp_bias = (*pSC).WMISCP.nExpBias;

    let mut p_channel = [std::ptr::null_mut::<PixelI>(); 16];
    let p_offset_x = (*(*pSC).m_Dparam).pOffsetX;
    let p_offset_y = (*(*pSC).m_Dparam).pOffsetY.add(((*pSC).cRow - 1) * 16);

    debug_assert!(c_channel <= 16);

    let mut i_channel = 0;
    while i_channel < c_channel {
        p_channel[i_channel & 15] = (*pSC).a0MBbuffer[i_channel];
        i_channel += 1;
    }

    if (*pSC).m_bUVResolutionChange != 0 {
        p_channel[1] = (*pSC).pResU;
        p_channel[2] = (*pSC).pResV;
    }

    match (*pSC).WMII.bdBitDepth {
        BD_8 => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        *p_dst.add(i_channel) = if p < 0 {
                            0
                        } else if p > 255 {
                            255
                        } else {
                            p as U8
                        };
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        BD_16 => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let mut p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        p <<= n_len;
                        *p_dst.add(i_channel) = if p < 0 {
                            0
                        } else if p > 65535 {
                            65535
                        } else {
                            p as U16
                        };
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        BD_16S => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I16>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let mut p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        p <<= n_len;
                        *p_dst.add(i_channel) = if p < -32768 {
                            -32768
                        } else if p > 32767 {
                            32767
                        } else {
                            p as I16
                        };
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        BD_16F => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        *p_dst.add(i_channel) = backward_half(p);
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        BD_32 => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U32>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let mut p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        p <<= n_len;
                        *p_dst.add(i_channel) = p as U32;
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        BD_32S => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I32>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let mut p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        p <<= n_len;
                        *p_dst.add(i_channel) = p as I32;
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        BD_32F => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<libc::c_float>()
                        .add(i_y + *p_offset_x.add(i_column));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                            + i_bias)
                            >> i_shift) as PixelI;
                        *p_dst.add(i_channel) = pixel2float(p, n_exp_bias, n_len);
                        i_channel += 1;
                    }
                    i_column += 1;
                }
                i_row += 1;
            }
        }
        _ => {
            debug_assert!(false);
        }
    }
}

/// Original function: `fixup_Y_ONLY_to_Others` at `original/jxrlib/image/decode/strdec.c:737`.
pub unsafe fn fixup_y_only_to_others(
    pSC: *const CWMImageStrCodec,
    pBI: *const tagCWMImageBufferInfo,
) {
    let p_ii = std::ptr::addr_of!((*pSC).WMII);
    let p_scp = std::ptr::addr_of!((*pSC).WMISCP);
    let c_width: usize;
    let c_height: usize;

    if CF_RGB != (*p_ii).cfColorFormat || Y_ONLY != (*p_scp).cfColorFormat {
        return;
    }

    c_width = if (*p_ii).cROIWidth != 0 {
        (*p_ii).cROIWidth
    } else {
        (*p_ii).cWidth
    };
    c_height = if (*p_ii).cROIHeight != 0 {
        (*p_ii).cROIHeight
    } else {
        (*p_ii).cHeight
    };

    match (*p_ii).bdBitDepth {
        BD_8 => {
            let n_ch = (*p_ii).cBitsPerUnit >> 3;
            let mut idx_y = 0;
            while idx_y < c_height {
                let mut p_t = (*pBI).pv.cast::<U8>().add((*pBI).cbStride * idx_y);
                let mut idx_x = 0;
                while idx_x < c_width {
                    *p_t.add(1) = *p_t.add(0);
                    *p_t.add(2) = *p_t.add(0);
                    p_t = p_t.add(n_ch);
                    idx_x += 1;
                }
                idx_y += 1;
            }
        }
        BD_16 | BD_16S | BD_16F => {
            let n_ch = ((*p_ii).cBitsPerUnit >> 3) / std::mem::size_of::<U16>();
            let mut idx_y = 0;
            while idx_y < c_height {
                let mut p_t = (*pBI)
                    .pv
                    .cast::<U8>()
                    .add((*pBI).cbStride * idx_y)
                    .cast::<U16>();
                let mut idx_x = 0;
                while idx_x < c_width {
                    *p_t.add(1) = *p_t.add(0);
                    *p_t.add(2) = *p_t.add(0);
                    p_t = p_t.add(n_ch);
                    idx_x += 1;
                }
                idx_y += 1;
            }
        }
        BD_32 | BD_32S | BD_32F => {
            let n_ch = ((*p_ii).cBitsPerUnit >> 3) / std::mem::size_of::<libc::c_float>();
            let mut idx_y = 0;
            while idx_y < c_height {
                let mut p_t = (*pBI)
                    .pv
                    .cast::<U8>()
                    .add((*pBI).cbStride * idx_y)
                    .cast::<U32>();
                let mut idx_x = 0;
                while idx_x < c_width {
                    *p_t.add(1) = *p_t.add(0);
                    *p_t.add(2) = *p_t.add(0);
                    p_t = p_t.add(n_ch);
                    idx_x += 1;
                }
                idx_y += 1;
            }
        }
        BD_5 | BD_10 | BD_565 => {}
        _ => {}
    }
}

/// Original function: `outputMBRowAlpha` at `original/jxrlib/image/decode/strdec.c:791`.
pub unsafe fn output_mb_row_alpha(pSC: *mut CWMImageStrCodec) -> Int {
    if (*pSC).WMII.bdBitDepth == BD_8 && (*pSC).WMISCP.cfColorFormat == CF_RGB {
        return ICERR_OK;
    }

    if (*pSC).m_bSecondary == FALSE && !(*pSC).m_pNextSC.is_null() {
        let bd = (*pSC).WMII.bdBitDepth;
        let i_shift = if (*pSC).m_param.bScaledArith != 0 {
            SHIFTZERO + QPFRACBITS
        } else {
            0
        } as usize;
        let c_height = std::cmp::min(
            ((*(*pSC).m_Dparam).cROIBottomY + 1) - ((*pSC).cRow - 1) * 16,
            16,
        );
        let c_width = (*(*pSC).m_Dparam).cROIRightX + 1;
        let i_first_row = if ((*pSC).cRow - 1) * 16 > (*(*pSC).m_Dparam).cROITopY {
            0
        } else {
            (*(*pSC).m_Dparam).cROITopY & 0xf
        };
        let i_first_column = (*(*pSC).m_Dparam).cROILeftX;
        let i_alpha_pos = (*pSC).WMII.cLeadingPadding
            + if (*pSC).WMII.cfColorFormat == CMYK {
                4
            } else {
                3
            };
        let p_a = (*(*pSC).m_pNextSC).a0MBbuffer[0];
        let n_len = (*pSC).WMISCP.nLenMantissaOrShift;
        let n_exp_bias = (*pSC).WMISCP.nExpBias;
        let p_offset_x = (*(*pSC).m_Dparam).pOffsetX;
        let p_offset_y = (*(*pSC).m_Dparam).pOffsetY.add(((*pSC).cRow - 1) * 16);

        if CF_RGB != (*pSC).WMII.cfColorFormat && CMYK != (*pSC).WMII.cfColorFormat {
            return ICERR_ERROR;
        }

        if bd == BD_8 {
            let i_bias = (1 << (i_shift + 7)) + if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = (*p_a
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                        + i_bias)
                        >> i_shift;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add(*p_offset_x.add(i_column) + i_y);
                    *p_dst.add(i_alpha_pos) = if a < 0 {
                        0
                    } else if a > 255 {
                        255
                    } else {
                        a as U8
                    };
                    i_column += 1;
                }
                i_row += 1;
            }
        } else if bd == BD_16 {
            let i_bias = (1 << (i_shift + 15)) + if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = ((*p_a
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                        + i_bias)
                        >> i_shift)
                        << n_len;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(*p_offset_x.add(i_column) + i_y);
                    *p_dst.add(i_alpha_pos) = if a < 0 {
                        0
                    } else if a > 65535 {
                        65535
                    } else {
                        a as U16
                    };
                    i_column += 1;
                }
                i_row += 1;
            }
        } else if bd == BD_16S {
            let i_bias = if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = ((*p_a
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                        + i_bias)
                        >> i_shift)
                        << n_len;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I16>()
                        .add(*p_offset_x.add(i_column) + i_y);
                    *p_dst.add(i_alpha_pos) = if a < -32768 {
                        -32768
                    } else if a > 32767 {
                        32767
                    } else {
                        a as I16
                    };
                    i_column += 1;
                }
                i_row += 1;
            }
        } else if bd == BD_16F {
            let i_bias = if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = (*p_a
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                        + i_bias)
                        >> i_shift;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(*p_offset_x.add(i_column) + i_y);
                    *p_dst.add(i_alpha_pos) = backward_half(a);
                    i_column += 1;
                }
                i_row += 1;
            }
        } else if bd == BD_32S {
            let i_bias = if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = ((*p_a
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                        + i_bias)
                        >> i_shift)
                        << n_len;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I32>()
                        .add(*p_offset_x.add(i_column) + i_y);
                    *p_dst.add(i_alpha_pos) = a;
                    i_column += 1;
                }
                i_row += 1;
            }
        } else if bd == BD_32F {
            let i_bias = if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = (*p_a
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                        + i_bias)
                        >> i_shift;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<libc::c_float>()
                        .add(*p_offset_x.add(i_column) + i_y);
                    *p_dst.add(i_alpha_pos) = pixel2float(a, n_exp_bias, n_len);
                    i_column += 1;
                }
                i_row += 1;
            }
        } else {
            return ICERR_ERROR;
        }
    }

    ICERR_OK
}

/// Original function: `outputMBRow` at `original/jxrlib/image/decode/strdec.c:873`.
pub unsafe fn output_mb_row(pSC: *mut CWMImageStrCodec) -> Int {
    let cf_ext = if (*pSC).m_param.cfColorFormat == Y_ONLY {
        Y_ONLY
    } else {
        (*pSC).WMII.cfColorFormat
    };
    let bd = (*pSC).WMII.bdBitDepth;
    let i_shift = if (*pSC).m_param.bScaledArith != 0 {
        (SHIFTZERO + QPFRACBITS) as usize
    } else {
        0
    };
    let c_height = std::cmp::min(
        ((*(*pSC).m_Dparam).cROIBottomY + 1) - ((*pSC).cRow - 1) * 16,
        16,
    );
    let c_width = (*(*pSC).m_Dparam).cROIRightX + 1;
    let i_first_row = if ((*pSC).cRow - 1) * 16 > (*(*pSC).m_Dparam).cROITopY {
        0
    } else {
        (*(*pSC).m_Dparam).cROITopY & 0xf
    };
    let i_first_column = (*(*pSC).m_Dparam).cROILeftX;
    let p_y = (*pSC).a0MBbuffer[0];
    let p_u = if (*pSC).m_bUVResolutionChange != 0 {
        (*pSC).pResU
    } else {
        (*pSC).a0MBbuffer[1]
    };
    let p_v = if (*pSC).m_bUVResolutionChange != 0 {
        (*pSC).pResV
    } else {
        (*pSC).a0MBbuffer[2]
    };
    let i_b = if (*pSC).WMII.bRGB != 0 { 2 } else { 0 };
    let i_r = 2 - i_b;
    let n_len = (*pSC).WMISCP.nLenMantissaOrShift;
    let n_exp_bias = (*pSC).WMISCP.nExpBias;
    let p_offset_x = (*(*pSC).m_Dparam).pOffsetX;
    let p_offset_y = (*(*pSC).m_Dparam)
        .pOffsetY
        .add(((*pSC).cRow - 1) * if cf_ext == YUV_420 { 8 } else { 16 });

    if !(*pSC).m_pNextSC.is_null() {
        debug_assert!((*pSC).m_param.bScaledArith == (*(*pSC).m_pNextSC).m_param.bScaledArith);
    }

    if check_image_buffer(
        pSC,
        if (*pSC).WMII.oOrientation >= O_RCW {
            (*pSC).WMII.cROIHeight
        } else {
            (*pSC).WMII.cROIWidth
        },
        c_height - i_first_row,
    ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    if (*pSC).m_bUVResolutionChange != 0 {
        interpolate_uv(pSC);
    }

    if (*pSC).WMISCP.bYUVData != 0 {
        let mut p_dst = (*pSC).WMIBI.pv.cast::<I32>().add(
            ((*pSC).cRow - 1)
                * if (*pSC).m_param.cfColorFormat == YUV_420 {
                    8
                } else {
                    16
                }
                * (*pSC).WMIBI.cbStride
                / std::mem::size_of::<I32>(),
        );

        match (*pSC).m_param.cfColorFormat {
            Y_ONLY | YUV_444 | NCOMPONENT => {
                let mut p_channel = [std::ptr::null_mut::<PixelI>(); 16];
                let c_channel = if (*pSC).WMII.cfColorFormat == Y_ONLY {
                    1
                } else {
                    (*pSC).WMISCP.cChannel
                };
                debug_assert!(c_channel <= 16);
                let mut i_channel = 0;
                while i_channel < c_channel {
                    p_channel[i_channel & 15] = (*pSC).a0MBbuffer[i_channel];
                    i_channel += 1;
                }
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let mut p_row = p_dst;
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        i_channel = 0;
                        while i_channel < c_channel {
                            let p = *p_channel[i_channel & 15].add(
                                ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize,
                            );
                            *p_row = p;
                            p_row = p_row.add(1);
                            i_channel += 1;
                        }
                        i_column += 1;
                    }
                    p_dst = p_dst.add((*pSC).WMIBI.cbStride / std::mem::size_of::<I32>());
                    i_row += 1;
                }
            }
            YUV_422 => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let mut p_row = p_dst;
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx =
                            ((i_column >> 4) << 7) + idx_cc[i_row][(i_column >> 1) & 7] as usize;
                        let u = *p_u.add(i_idx);
                        let v = *p_v.add(i_idx);
                        let y0 = *p_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize);
                        let y1 = *p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row][(i_column + 1) & 15] as usize,
                        );
                        *p_row.add(0) = u;
                        *p_row.add(1) = y0;
                        *p_row.add(2) = v;
                        *p_row.add(3) = y1;
                        p_row = p_row.add(4);
                        i_column += 2;
                    }
                    p_dst = p_dst.add((*pSC).WMIBI.cbStride / std::mem::size_of::<I32>());
                    i_row += 1;
                }
            }
            YUV_420 => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let mut p_row = p_dst;
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 6)
                            + idx_cc_420[i_row >> 1][(i_column >> 1) & 7] as usize;
                        let u = *p_u.add(i_idx);
                        let v = *p_v.add(i_idx);
                        let y0 = *p_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize);
                        let y1 = *p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row][(i_column + 1) & 15] as usize,
                        );
                        let y2 = *p_y.add(
                            ((i_column >> 4) << 8) + idx_cc[i_row + 1][i_column & 15] as usize,
                        );
                        let y3 = *p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row + 1][(i_column + 1) & 15] as usize,
                        );
                        *p_row.add(0) = y0;
                        *p_row.add(1) = y1;
                        *p_row.add(2) = y2;
                        *p_row.add(3) = y3;
                        *p_row.add(4) = u;
                        *p_row.add(5) = v;
                        p_row = p_row.add(6);
                        i_column += 2;
                    }
                    p_dst = p_dst.add((*pSC).WMIBI.cbStride / std::mem::size_of::<I32>());
                    i_row += 2;
                }
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_8 {
        let i_bias1 = 128 << i_shift;
        let i_bias2 = if (*pSC).m_param.bScaledArith != 0 {
            (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
        } else {
            0
        };
        let i_bias = i_bias1 + i_bias2;
        match cf_ext {
            CF_RGB => {
                let p_a = if !(*pSC).m_pNextSC.is_null() && (*pSC).WMISCP.uAlphaMode > 0 {
                    (*(*pSC).m_pNextSC).a0MBbuffer[0]
                } else {
                    std::ptr::null_mut()
                };
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        let mut a = if p_a.is_null() {
                            0
                        } else {
                            *p_a.add(i_idx) + i_bias
                        };
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        if (*pSC).m_param.bScaledArith != FALSE {
                            g >>= i_shift;
                            b >>= i_shift;
                            r >>= i_shift;
                            a >>= i_shift;
                        }
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(i_r) = if r < 0 {
                            0
                        } else if r > 255 {
                            255
                        } else {
                            r as U8
                        };
                        *p_dst.add(1) = if g < 0 {
                            0
                        } else if g > 255 {
                            255
                        } else {
                            g as U8
                        };
                        *p_dst.add(i_b) = if b < 0 {
                            0
                        } else if b > 255 {
                            255
                        } else {
                            b as U8
                        };
                        if !p_a.is_null() {
                            *p_dst.add(3) = if a < 0 {
                                0
                            } else if a > 255 {
                                255
                            } else {
                                a as U8
                            };
                        }
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            YUV_422 => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx =
                            ((i_column >> 4) << 7) + idx_cc[i_row][(i_column >> 1) & 7] as usize;
                        let u = (*p_u.add(i_idx) + i_bias) >> i_shift;
                        let v = (*p_v.add(i_idx) + i_bias) >> i_shift;
                        let y0 = (*p_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift;
                        let y1 = (*p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row][(i_column + 1) & 15] as usize,
                        ) + i_bias)
                            >> i_shift;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column >> 1) + i_y);
                        *p_dst.add(0) = if u < 0 {
                            0
                        } else if u > 255 {
                            255
                        } else {
                            u as U8
                        };
                        *p_dst.add(1) = if y0 < 0 {
                            0
                        } else if y0 > 255 {
                            255
                        } else {
                            y0 as U8
                        };
                        *p_dst.add(2) = if v < 0 {
                            0
                        } else if v > 255 {
                            255
                        } else {
                            v as U8
                        };
                        *p_dst.add(3) = if y1 < 0 {
                            0
                        } else if y1 > 255 {
                            255
                        } else {
                            y1 as U8
                        };
                        i_column += 2;
                    }
                    i_row += 1;
                }
            }
            YUV_420 => {
                const IS4: [[usize; 4]; 8] = [
                    [0, 1, 2, 3],
                    [2, 3, 0, 1],
                    [1, 0, 3, 2],
                    [3, 2, 1, 0],
                    [1, 3, 0, 2],
                    [3, 1, 2, 0],
                    [0, 2, 1, 3],
                    [2, 0, 3, 1],
                ];
                let o_o = (*pSC).WMII.oOrientation as usize;
                let i0 = IS4[o_o][0];
                let i1 = IS4[o_o][1];
                let i2 = IS4[o_o][2];
                let i3 = IS4[o_o][3];
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> 1);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 6)
                            + idx_cc_420[i_row >> 1][(i_column >> 1) & 7] as usize;
                        let u = (*p_u.add(i_idx) + i_bias) >> i_shift;
                        let v = (*p_v.add(i_idx) + i_bias) >> i_shift;
                        let y0 = (*p_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift;
                        let y1 = (*p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row][(i_column + 1) & 15] as usize,
                        ) + i_bias)
                            >> i_shift;
                        let y2 = (*p_y.add(
                            ((i_column >> 4) << 8) + idx_cc[i_row + 1][i_column & 15] as usize,
                        ) + i_bias)
                            >> i_shift;
                        let y3 = (*p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row + 1][(i_column + 1) & 15] as usize,
                        ) + i_bias)
                            >> i_shift;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column >> 1) + i_y);
                        *p_dst.add(i0) = if y0 < 0 {
                            0
                        } else if y0 > 255 {
                            255
                        } else {
                            y0 as U8
                        };
                        *p_dst.add(i1) = if y1 < 0 {
                            0
                        } else if y1 > 255 {
                            255
                        } else {
                            y1 as U8
                        };
                        *p_dst.add(i2) = if y2 < 0 {
                            0
                        } else if y2 > 255 {
                            255
                        } else {
                            y2 as U8
                        };
                        *p_dst.add(i3) = if y3 < 0 {
                            0
                        } else if y3 > 255 {
                            255
                        } else {
                            y3 as U8
                        };
                        *p_dst.add(4) = if u < 0 {
                            0
                        } else if u > 255 {
                            255
                        } else {
                            u as U8
                        };
                        *p_dst.add(5) = if v < 0 {
                            0
                        } else if v > 255 {
                            255
                        } else {
                            v as U8
                        };
                        i_column += 2;
                    }
                    i_row += 2;
                }
            }
            CMYK => {
                let p_k = (*pSC).a0MBbuffer[3];
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut m = -*p_y.add(i_idx) + i_bias1;
                        let mut c = *p_u.add(i_idx);
                        let mut y = -*p_v.add(i_idx);
                        let mut k = *p_k.add(i_idx) + i_bias2;
                        k -= c >> 2;
                        c += k;
                        k += m;
                        c += m;
                        m += y;
                        c >>= i_shift;
                        m >>= i_shift;
                        y >>= i_shift;
                        k >>= i_shift;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = if c < 0 {
                            0
                        } else if c > 255 {
                            255
                        } else {
                            c as U8
                        };
                        *p_dst.add(1) = if m < 0 {
                            0
                        } else if m > 255 {
                            255
                        } else {
                            m as U8
                        };
                        *p_dst.add(2) = if y < 0 {
                            0
                        } else if y > 255 {
                            255
                        } else {
                            y as U8
                        };
                        *p_dst.add(3) = if k < 0 {
                            0
                        } else if k > 255 {
                            255
                        } else {
                            k as U8
                        };
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            CF_RGBE => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias2;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        inverse_convert_rgbe(
                            r >> i_shift,
                            g >> i_shift,
                            b >> i_shift,
                            p_dst,
                            p_dst.add(1),
                            p_dst.add(2),
                            p_dst.add(3),
                        );
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_16 {
        let i_bias = ((((1_i64 << 15) >> n_len) << i_shift) as PixelI)
            + if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        if (*pSC).m_param.bScaledArith == FALSE {
                            g <<= n_len;
                            b <<= n_len;
                            r <<= n_len;
                        } else {
                            g = (g >> i_shift) << n_len;
                            b = (b >> i_shift) << n_len;
                            r = (r >> i_shift) << n_len;
                        }
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = if r < 0 {
                            0
                        } else if r > 65535 {
                            65535
                        } else {
                            r as U16
                        };
                        *p_dst.add(1) = if g < 0 {
                            0
                        } else if g > 65535 {
                            65535
                        } else {
                            g as U16
                        };
                        *p_dst.add(2) = if b < 0 {
                            0
                        } else if b > 65535 {
                            65535
                        } else {
                            b as U16
                        };
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            YUV_422 => {
                let o_o = (*pSC).WMII.oOrientation;
                let i0 = if o_o == O_FLIPH
                    || o_o == O_FLIPVH
                    || o_o == O_RCW_FLIPV
                    || o_o == O_RCW_FLIPVH
                {
                    1
                } else {
                    0
                };
                let i1 = 1 - i0;
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx =
                            ((i_column >> 4) << 7) + idx_cc[i_row][(i_column >> 1) & 7] as usize;
                        let u = ((*p_u.add(i_idx) + i_bias) >> i_shift) << n_len;
                        let v = ((*p_v.add(i_idx) + i_bias) >> i_shift) << n_len;
                        let y0 = ((*p_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift)
                            << n_len;
                        let y1 = ((*p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row][(i_column + 1) & 15] as usize,
                        ) + i_bias)
                            >> i_shift)
                            << n_len;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column >> 1) + i_y);
                        *p_dst.add(i0) = if u < 0 {
                            0
                        } else if u > 65535 {
                            65535
                        } else {
                            u as U16
                        };
                        *p_dst.add(i1) = if y0 < 0 {
                            0
                        } else if y0 > 65535 {
                            65535
                        } else {
                            y0 as U16
                        };
                        *p_dst.add(2) = if v < 0 {
                            0
                        } else if v > 65535 {
                            65535
                        } else {
                            v as U16
                        };
                        *p_dst.add(3) = if y1 < 0 {
                            0
                        } else if y1 > 65535 {
                            65535
                        } else {
                            y1 as U16
                        };
                        i_column += 2;
                    }
                    i_row += 1;
                }
            }
            YUV_420 => {
                const IS4: [[usize; 4]; 8] = [
                    [0, 1, 2, 3],
                    [2, 3, 0, 1],
                    [1, 0, 3, 2],
                    [3, 2, 1, 0],
                    [1, 3, 0, 2],
                    [3, 1, 2, 0],
                    [0, 2, 1, 3],
                    [2, 0, 3, 1],
                ];
                let o_o = (*pSC).WMII.oOrientation as usize;
                let i0 = IS4[o_o][0];
                let i1 = IS4[o_o][1];
                let i2 = IS4[o_o][2];
                let i3 = IS4[o_o][3];
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> 1);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx =
                            ((i_column >> 3) << 6) + idx_cc[i_row][(i_column >> 1) & 7] as usize;
                        let u = ((*p_u.add(i_idx) + i_bias) >> i_shift) << n_len;
                        let v = ((*p_v.add(i_idx) + i_bias) >> i_shift) << n_len;
                        let y0 = ((*p_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_bias)
                            >> i_shift)
                            << n_len;
                        let y1 = ((*p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row][(i_column + 1) & 15] as usize,
                        ) + i_bias)
                            >> i_shift)
                            << n_len;
                        let y2 = ((*p_y.add(
                            ((i_column >> 4) << 8) + idx_cc[i_row + 1][i_column & 15] as usize,
                        ) + i_bias)
                            >> i_shift)
                            << n_len;
                        let y3 = ((*p_y.add(
                            (((i_column + 1) >> 4) << 8)
                                + idx_cc[i_row + 1][(i_column + 1) & 15] as usize,
                        ) + i_bias)
                            >> i_shift)
                            << n_len;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column >> 1) + i_y);
                        *p_dst.add(i0) = if y0 < 0 {
                            0
                        } else if y0 > 65535 {
                            65535
                        } else {
                            y0 as U16
                        };
                        *p_dst.add(i1) = if y1 < 0 {
                            0
                        } else if y1 > 65535 {
                            65535
                        } else {
                            y1 as U16
                        };
                        *p_dst.add(i2) = if y2 < 0 {
                            0
                        } else if y2 > 65535 {
                            65535
                        } else {
                            y2 as U16
                        };
                        *p_dst.add(i3) = if y3 < 0 {
                            0
                        } else if y3 > 65535 {
                            65535
                        } else {
                            y3 as U16
                        };
                        *p_dst.add(4) = if u < 0 {
                            0
                        } else if u > 65535 {
                            65535
                        } else {
                            u as U16
                        };
                        *p_dst.add(5) = if v < 0 {
                            0
                        } else if v > 65535 {
                            65535
                        } else {
                            v as U16
                        };
                        i_column += 2;
                    }
                    i_row += 2;
                }
            }
            CMYK => {
                let p_k = (*pSC).a0MBbuffer[3];
                let i_bias1 = (32768 >> n_len) << i_shift;
                let i_bias2 = i_bias - i_bias1;
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut m = -*p_y.add(i_idx) + i_bias1;
                        let mut c = *p_u.add(i_idx);
                        let mut y = -*p_v.add(i_idx);
                        let mut k = *p_k.add(i_idx) + i_bias2;
                        k -= c >> 2;
                        c += k;
                        k += m;
                        c += m;
                        m += y;
                        c = (c >> i_shift) << n_len;
                        m = (m >> i_shift) << n_len;
                        y = (y >> i_shift) << n_len;
                        k = (k >> i_shift) << n_len;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = if c < 0 {
                            0
                        } else if c > 65535 {
                            65535
                        } else {
                            c as U16
                        };
                        *p_dst.add(1) = if m < 0 {
                            0
                        } else if m > 65535 {
                            65535
                        } else {
                            m as U16
                        };
                        *p_dst.add(2) = if y < 0 {
                            0
                        } else if y > 65535 {
                            65535
                        } else {
                            y as U16
                        };
                        *p_dst.add(3) = if k < 0 {
                            0
                        } else if k > 65535 {
                            65535
                        } else {
                            k as U16
                        };
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_16S {
        let i_bias = if (*pSC).m_param.bScaledArith != 0 {
            (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
        } else {
            0
        };
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        r = (r >> i_shift) << n_len;
                        g = (g >> i_shift) << n_len;
                        b = (b >> i_shift) << n_len;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<I16>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = if r < -32768 {
                            -32768
                        } else if r > 32767 {
                            32767
                        } else {
                            r as I16
                        };
                        *p_dst.add(1) = if g < -32768 {
                            -32768
                        } else if g > 32767 {
                            32767
                        } else {
                            g as I16
                        };
                        *p_dst.add(2) = if b < -32768 {
                            -32768
                        } else if b > 32767 {
                            32767
                        } else {
                            b as I16
                        };
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            CMYK => {
                let p_k = (*pSC).a0MBbuffer[3];
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut m = -*p_y.add(i_idx);
                        let mut c = *p_u.add(i_idx);
                        let mut y = -*p_v.add(i_idx);
                        let mut k = *p_k.add(i_idx) + i_bias;
                        k -= c >> 2;
                        c += k;
                        k += m;
                        c += m;
                        m += y;
                        c = (c >> i_shift) << n_len;
                        m = (m >> i_shift) << n_len;
                        y = (y >> i_shift) << n_len;
                        k = (k >> i_shift) << n_len;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<I16>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = c as I16;
                        *p_dst.add(1) = m as I16;
                        *p_dst.add(2) = y as I16;
                        *p_dst.add(3) = k as I16;
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_16F {
        let i_bias = if (*pSC).m_param.bScaledArith != 0 {
            (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
        } else {
            0
        };
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = backward_half(r >> i_shift);
                        *p_dst.add(1) = backward_half(g >> i_shift);
                        *p_dst.add(2) = backward_half(b >> i_shift);
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_32 {
        let i_bias = ((((1_i64 << 31) >> n_len) << i_shift) as PixelI)
            + if i_shift == 0 { 0 } else { 1 << (i_shift - 1) };
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U32>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = ((r >> i_shift) << n_len) as U32;
                        *p_dst.add(1) = ((g >> i_shift) << n_len) as U32;
                        *p_dst.add(2) = ((b >> i_shift) << n_len) as U32;
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_32S {
        let i_bias = if (*pSC).m_param.bScaledArith != 0 {
            (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
        } else {
            0
        };
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<I32>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = ((r >> i_shift) << n_len) as I32;
                        *p_dst.add(1) = ((g >> i_shift) << n_len) as I32;
                        *p_dst.add(2) = ((b >> i_shift) << n_len) as I32;
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_32F {
        let i_bias = if (*pSC).m_param.bScaledArith != 0 {
            (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
        } else {
            0
        };
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                        let mut g = *p_y.add(i_idx) + i_bias;
                        let mut r = -*p_u.add(i_idx);
                        let mut b = *p_v.add(i_idx);
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<libc::c_float>()
                            .add(*p_offset_x.add(i_column) + i_y);
                        *p_dst.add(0) = pixel2float(r >> i_shift, n_exp_bias, n_len);
                        *p_dst.add(1) = pixel2float(g >> i_shift, n_exp_bias, n_len);
                        *p_dst.add(2) = pixel2float(b >> i_shift, n_exp_bias, n_len);
                        i_column += 1;
                    }
                    i_row += 1;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel(
                    pSC,
                    i_first_row,
                    i_first_column,
                    c_width,
                    c_height,
                    i_shift,
                    i_bias,
                );
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_5 {
        let i_bias = (16 << i_shift)
            + if (*pSC).m_param.bScaledArith != 0 {
                (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
            } else {
                0
            };
        debug_assert!(cf_ext == CF_RGB);
        let mut i_row = i_first_row;
        while i_row < c_height {
            let i_y = *p_offset_y.add(i_row);
            let mut i_column = i_first_column;
            while i_column < c_width {
                let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                let mut g = *p_y.add(i_idx) + i_bias;
                let mut r = -*p_u.add(i_idx);
                let mut b = *p_v.add(i_idx);
                g -= r >> 1;
                r -= ((b + 1) >> 1) - g;
                b += r;
                g >>= i_shift;
                b >>= i_shift;
                r >>= i_shift;
                let p_dst = (*pSC)
                    .WMIBI
                    .pv
                    .cast::<U16>()
                    .add(*p_offset_x.add(i_column) + i_y);
                let rr = if r < 0 {
                    0
                } else if r > 31 {
                    31
                } else {
                    r as U16
                };
                let gg = if g < 0 {
                    0
                } else if g > 31 {
                    31
                } else {
                    g as U16
                };
                let bb = if b < 0 {
                    0
                } else if b > 31 {
                    31
                } else {
                    b as U16
                };
                *p_dst = if (*pSC).m_param.bRBSwapped != 0 {
                    bb + (gg << 5) + (rr << 10)
                } else {
                    rr + (gg << 5) + (bb << 10)
                };
                i_column += 1;
            }
            i_row += 1;
        }
    } else if bd == BD_565 {
        let i_bias = (32 << i_shift)
            + if (*pSC).m_param.bScaledArith != 0 {
                (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
            } else {
                0
            };
        debug_assert!(cf_ext == CF_RGB);
        let mut i_row = i_first_row;
        while i_row < c_height {
            let i_y = *p_offset_y.add(i_row);
            let mut i_column = i_first_column;
            while i_column < c_width {
                let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                let mut g = *p_y.add(i_idx) + i_bias;
                let mut r = -*p_u.add(i_idx);
                let mut b = *p_v.add(i_idx);
                g -= r >> 1;
                r -= ((b + 1) >> 1) - g;
                b += r;
                g >>= i_shift;
                b >>= i_shift + 1;
                r >>= i_shift + 1;
                let p_dst = (*pSC)
                    .WMIBI
                    .pv
                    .cast::<U16>()
                    .add(*p_offset_x.add(i_column) + i_y);
                let rr = if r < 0 {
                    0
                } else if r > 31 {
                    31
                } else {
                    r as U16
                };
                let gg = if g < 0 {
                    0
                } else if g > 63 {
                    63
                } else {
                    g as U16
                };
                let bb = if b < 0 {
                    0
                } else if b > 31 {
                    31
                } else {
                    b as U16
                };
                *p_dst = if (*pSC).m_param.bRBSwapped != 0 {
                    bb + (gg << 5) + (rr << 11)
                } else {
                    rr + (gg << 5) + (bb << 11)
                };
                i_column += 1;
            }
            i_row += 1;
        }
    } else if bd == BD_10 {
        let i_bias = (512 << i_shift)
            + if (*pSC).m_param.bScaledArith != 0 {
                (1 << (SHIFTZERO + QPFRACBITS - 1)) - 1
            } else {
                0
            };
        debug_assert!(cf_ext == CF_RGB);
        let mut i_row = i_first_row;
        while i_row < c_height {
            let i_y = *p_offset_y.add(i_row);
            let mut i_column = i_first_column;
            while i_column < c_width {
                let i_idx = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                let mut g = *p_y.add(i_idx) + i_bias;
                let mut r = -*p_u.add(i_idx);
                let mut b = *p_v.add(i_idx);
                g -= r >> 1;
                r -= ((b + 1) >> 1) - g;
                b += r;
                g >>= i_shift;
                b >>= i_shift;
                r >>= i_shift;
                let p_dst = (*pSC)
                    .WMIBI
                    .pv
                    .cast::<U32>()
                    .add(*p_offset_x.add(i_column) + i_y);
                let rr = if r < 0 {
                    0
                } else if r > 1023 {
                    1023
                } else {
                    r as U32
                };
                let gg = if g < 0 {
                    0
                } else if g > 1023 {
                    1023
                } else {
                    g as U32
                };
                let bb = if b < 0 {
                    0
                } else if b > 1023 {
                    1023
                } else {
                    b as U32
                };
                *p_dst = if (*pSC).m_param.bRBSwapped != 0 {
                    bb + (gg << 10) + (rr << 20)
                } else {
                    rr + (gg << 10) + (bb << 20)
                };
                i_column += 1;
            }
            i_row += 1;
        }
    } else if bd == BD_1 {
        let i_pos = (*pSC).WMII.cLeadingPadding;
        let i_th = if i_shift > 0 { 1 << (i_shift - 1) } else { 1 };
        debug_assert!(cf_ext == Y_ONLY && (*pSC).m_param.cfColorFormat == Y_ONLY);
        if (*pSC).WMII.oOrientation < O_RCW {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row) + i_pos;
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_byte = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add((*p_offset_x.add(i_column) >> 3) + i_y);
                    let c_byte = *p_byte;
                    let c_shift = (7 - (*p_offset_x.add(i_column) & 7)) as U8;
                    let bit = (((*pSC).WMISCP.bBlackWhite
                        + (*p_y.add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            >= i_th) as Bool) as U8
                        + (c_byte >> c_shift))
                        & 0x1;
                    *p_byte ^= bit << c_shift;
                    i_column += 1;
                }
                i_row += 1;
            }
        } else {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row) + i_pos;
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_byte = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add(*p_offset_x.add(i_column) + (i_y >> 3));
                    let c_byte = *p_byte;
                    let c_shift = (7 - (i_y & 7)) as U8;
                    let bit = (((*pSC).WMISCP.bBlackWhite
                        + (*p_y.add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            >= i_th) as Bool) as U8
                        + (c_byte >> c_shift))
                        & 0x1;
                    *p_byte ^= bit << c_shift;
                    i_column += 1;
                }
                i_row += 1;
            }
        }
    }

    if (*pSC).WMISCP.uAlphaMode > 0 && output_mb_row_alpha(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }

    ICERR_OK
}

/// Original function: `outputNChannelThumbnail` at `original/jxrlib/image/decode/strdec.c:1707`.
pub unsafe fn output_n_channel_thumbnail(
    pSC: *mut CWMImageStrCodec,
    c_mul: PixelI,
    r_shift_y: usize,
    i_first_row: usize,
    i_first_column: usize,
) {
    let t_scale = (*(*pSC).m_Dparam).cThumbnailScale;
    let c_width = (*(*pSC).m_Dparam).cROIRightX + 1;
    let c_height = std::cmp::min(
        ((*(*pSC).m_Dparam).cROIBottomY + 1) - ((*pSC).cRow - 1) * 16,
        16,
    );
    let c_channel = (*pSC).WMISCP.cChannel;
    let n_len = (*pSC).WMISCP.nLenMantissaOrShift;
    let n_exp_bias = (*pSC).WMISCP.nExpBias;
    let mut n_bits = 0_usize;
    let mut p_channel = [std::ptr::null_mut::<PixelI>(); 16];
    let p_offset_x = (*(*pSC).m_Dparam).pOffsetX;
    let p_offset_y = (*(*pSC).m_Dparam)
        .pOffsetY
        .add(((*pSC).cRow - 1) * 16 / t_scale);

    while (1_usize << n_bits) < t_scale {
        n_bits += 1;
    }

    debug_assert!(c_channel <= 16);

    let mut i_channel = 0;
    while i_channel < c_channel {
        p_channel[i_channel & 15] = (*pSC).a0MBbuffer[i_channel];
        i_channel += 1;
    }

    if (*pSC).m_bUVResolutionChange != 0 {
        p_channel[1] = (*pSC).pResU;
        p_channel[2] = (*pSC).pResV;
    }

    match (*pSC).WMII.bdBitDepth {
        BD_8 => {
            let i_offset = ((128 << r_shift_y) / c_mul) as PixelI;
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = (((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_offset)
                            * c_mul)
                            >> r_shift_y) as PixelI;
                        *p_dst.add(i_channel) = if p < 0 {
                            0
                        } else if p > 255 {
                            255
                        } else {
                            p as U8
                        };
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        BD_16 => {
            let i_offset = ((32768 << r_shift_y) / c_mul) as PixelI;
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_offset)
                            * c_mul)
                            >> r_shift_y)
                            << n_len) as PixelI;
                        *p_dst.add(i_channel) = if p < 0 {
                            0
                        } else if p > 65535 {
                            65535
                        } else {
                            p as U16
                        };
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        BD_16S => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I16>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = (((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            * c_mul)
                            >> r_shift_y)
                            << n_len) as PixelI;
                        *p_dst.add(i_channel) = if p < -32768 {
                            -32768
                        } else if p > 32767 {
                            32767
                        } else {
                            p as I16
                        };
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        BD_16F => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            * c_mul)
                            >> r_shift_y) as PixelI;
                        *p_dst.add(i_channel) = backward_half(p);
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        BD_32 => {
            let i_offset = ((((1_i64 << 31) >> n_len) << r_shift_y) / c_mul as i64) as PixelI;
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U32>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            + i_offset)
                            * c_mul)
                            >> r_shift_y)
                            << n_len) as PixelI;
                        *p_dst.add(i_channel) = p as U32;
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        BD_32S => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I32>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = (((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            * c_mul)
                            >> r_shift_y)
                            << n_len) as PixelI;
                        *p_dst.add(i_channel) = p as I32;
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        BD_32F => {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<libc::c_float>()
                        .add(i_y + *p_offset_x.add(i_column >> n_bits));
                    i_channel = 0;
                    while i_channel < c_channel {
                        let p = ((*p_channel[i_channel & 15]
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            * c_mul)
                            >> r_shift_y) as PixelI;
                        *p_dst.add(i_channel) = pixel2float(p, n_exp_bias, n_len);
                        i_channel += 1;
                    }
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
        _ => {
            debug_assert!(false);
        }
    }
}

/// Original function: `decodeThumbnailAlpha` at `original/jxrlib/image/decode/strdec.c:1835`.
pub unsafe fn decode_thumbnail_alpha(
    pSC: *mut CWMImageStrCodec,
    n_bits: usize,
    c_mul: PixelI,
    r_shift_y: usize,
) -> Int {
    if (*pSC).m_bSecondary == FALSE && !(*pSC).m_pNextSC.is_null() {
        let t_scale = 1_usize << n_bits;
        let c_height = std::cmp::min(
            ((*(*pSC).m_Dparam).cROIBottomY + 1) - ((*pSC).cRow - 1) * 16,
            16,
        );
        let c_width = (*(*pSC).m_Dparam).cROIRightX + 1;
        let i_first_row = (((if ((*pSC).cRow - 1) * 16 > (*(*pSC).m_Dparam).cROITopY {
            0
        } else {
            (*(*pSC).m_Dparam).cROITopY & 0xf
        }) + t_scale
            - 1)
            / t_scale)
            * t_scale;
        let i_first_column = ((*(*pSC).m_Dparam).cROILeftX + t_scale - 1) / t_scale * t_scale;
        let i_alpha_pos = (*pSC).WMII.cLeadingPadding
            + if (*pSC).WMII.cfColorFormat == CMYK {
                4
            } else {
                3
            };
        let bd = (*pSC).WMII.bdBitDepth;
        let p_src = (*(*pSC).m_pNextSC).a0MBbuffer[0];
        let n_len = (*(*pSC).m_pNextSC).WMISCP.nLenMantissaOrShift;
        let n_exp_bias = (*(*pSC).m_pNextSC).WMISCP.nExpBias;
        let p_offset_x = (*(*pSC).m_Dparam).pOffsetX;
        let p_offset_y = (*(*pSC).m_Dparam)
            .pOffsetY
            .add(((*pSC).cRow - 1) * 16 / t_scale);

        if CF_RGB != (*pSC).WMII.cfColorFormat && CMYK != (*pSC).WMII.cfColorFormat {
            return ICERR_ERROR;
        }

        if bd == BD_8 {
            let offset = (128 << r_shift_y) / c_mul;
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = ((*p_src
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                        + offset)
                        * c_mul)
                        >> r_shift_y;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                    *p_dst.add(i_alpha_pos) = if a < 0 {
                        0
                    } else if a > 255 {
                        255
                    } else {
                        a as U8
                    };
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else if bd == BD_16 {
            let offset = (32768 << r_shift_y) / c_mul;
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = (((*p_src
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                        + offset)
                        * c_mul)
                        >> r_shift_y)
                        << n_len;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                    *p_dst.add(i_alpha_pos) = if a < 0 {
                        0
                    } else if a > 65535 {
                        65535
                    } else {
                        a as U16
                    };
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else if bd == BD_16S {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = ((*p_src
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                        * c_mul)
                        >> r_shift_y)
                        << n_len;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I16>()
                        .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                    *p_dst.add(i_alpha_pos) = if a < -32768 {
                        -32768
                    } else if a > 32767 {
                        32767
                    } else {
                        a as I16
                    };
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else if bd == BD_16F {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = (*p_src
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                        * c_mul)
                        >> r_shift_y;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U16>()
                        .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                    *p_dst.add(i_alpha_pos) = backward_half(a);
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else if bd == BD_32S {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = ((*p_src
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                        * c_mul)
                        >> r_shift_y)
                        << n_len;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<I32>()
                        .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                    *p_dst.add(i_alpha_pos) = a;
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else if bd == BD_32F {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits);
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let a = (*p_src
                        .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize)
                        * c_mul)
                        >> r_shift_y;
                    let p_dst = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<libc::c_float>()
                        .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                    *p_dst.add(i_alpha_pos) = pixel2float(a, n_exp_bias, n_len);
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else {
            return ICERR_ERROR;
        }
    }

    ICERR_OK
}

/// Original function: `decodeThumbnail` at `original/jxrlib/image/decode/strdec.c:1913`.
pub unsafe fn decode_thumbnail(pSC: *mut CWMImageStrCodec) -> Int {
    let t_scale = (*(*pSC).m_Dparam).cThumbnailScale;
    let c_height = std::cmp::min(
        (if (*(*pSC).m_Dparam).bDecodeFullFrame != 0 {
            (*pSC).WMII.cHeight
        } else {
            (*(*pSC).m_Dparam).cROIBottomY + 1
        }) - ((*pSC).cRow - 1) * 16,
        16,
    );
    let c_width = if (*(*pSC).m_Dparam).bDecodeFullFrame != 0 {
        (*pSC).WMII.cWidth
    } else {
        (*(*pSC).m_Dparam).cROIRightX + 1
    };
    let i_first_row = (((if ((*pSC).cRow - 1) * 16 > (*(*pSC).m_Dparam).cROITopY {
        0
    } else {
        (*(*pSC).m_Dparam).cROITopY & 0xf
    }) + t_scale
        - 1)
        / t_scale)
        * t_scale;
    let i_first_column = ((*(*pSC).m_Dparam).cROILeftX + t_scale - 1) / t_scale * t_scale;
    let cf_int = (*pSC).m_param.cfColorFormat;
    let cf_ext = if (*pSC).m_param.cfColorFormat == Y_ONLY {
        Y_ONLY
    } else {
        (*pSC).WMII.cfColorFormat
    };
    let bd = (*pSC).WMII.bdBitDepth;
    let ol = (*pSC).WMISCP.olOverlap;
    let i_b = if (*pSC).WMII.bRGB != 0 { 2 } else { 0 };
    let i_r = 2 - i_b;
    let n_len = (*pSC).WMISCP.nLenMantissaOrShift;
    let n_exp_bias = (*pSC).WMISCP.nExpBias;
    let mut offset: PixelI;
    let p_src_y = (*pSC).a0MBbuffer[0];
    let mut p_src_u = (*pSC).a0MBbuffer[1];
    let mut p_src_v = (*pSC).a0MBbuffer[2];
    let p_offset_x = (*(*pSC).m_Dparam).pOffsetX;
    let p_offset_y = (*(*pSC).m_Dparam)
        .pOffsetY
        .add(((*pSC).cRow - 1) * 16 / t_scale);
    let c_mul: PixelI = if t_scale >= 16 {
        if ol == crate::image::sys::windowsmediaphoto::OL_NONE {
            16
        } else if ol == crate::image::sys::windowsmediaphoto::OL_ONE {
            23
        } else {
            34
        }
    } else if t_scale >= 4 {
        if ol == crate::image::sys::windowsmediaphoto::OL_NONE {
            64
        } else {
            93
        }
    } else {
        258
    };
    let r_shift_y: usize = 8 + if (*pSC).m_param.bScaledArith != 0 {
        (SHIFTZERO + QPFRACBITS) as usize
    } else {
        0
    };
    let r_shift_uv = r_shift_y
        - if (*pSC).m_param.bScaledArith != 0 && t_scale >= 16 {
            if cf_int == YUV_420 || cf_int == YUV_422 {
                2
            } else {
                1
            }
        } else {
            0
        };
    let mut n_bits = 0_usize;
    while (1_usize << n_bits) < t_scale {
        n_bits += 1;
    }

    debug_assert!(t_scale == (1_usize << n_bits));

    if check_image_buffer(
        pSC,
        if (*pSC).WMII.oOrientation < O_RCW {
            (*pSC).WMII.cROIWidth
        } else {
            (*pSC).WMII.cROIHeight
        },
        (c_height - i_first_row) / (*(*pSC).m_Dparam).cThumbnailScale,
    ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    if (((*pSC).cRow - 1) * 16) % t_scale != 0 {
        return ICERR_OK;
    }
    if (*pSC).cRow * 16 <= (*(*pSC).m_Dparam).cROITopY
        || (*pSC).cRow * 16 > (*(*pSC).m_Dparam).cROIBottomY + 16
    {
        return ICERR_OK;
    }

    if (cf_int == YUV_422 || cf_int == YUV_420) && cf_ext != Y_ONLY {
        let p_dst_u = (*pSC).pResU;
        let p_dst_v = (*pSC).pResV;
        let mut i_row = 0;
        while i_row < 16 {
            let mut i_column = 0;
            while i_column < c_width {
                let i_idx1 = if cf_int == YUV_422 {
                    ((i_column >> 4) << 7) + idx_cc[i_row][(i_column >> 1) & 7] as usize
                } else {
                    ((i_column >> 4) << 6) + idx_cc_420[i_row >> 1][(i_column >> 1) & 7] as usize
                };
                let i_idx2 = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                *p_dst_u.add(i_idx2) = *p_src_u.add(i_idx1);
                *p_dst_v.add(i_idx2) = *p_src_v.add(i_idx1);
                i_column += t_scale;
            }
            i_row += t_scale;
        }

        if t_scale == 4 {
            if cf_int == YUV_420 {
                let mut i_column = 0;
                while i_column < c_width {
                    let i_idx1 = ((i_column >> 4) << 8) + idx_cc[0][i_column & 15] as usize;
                    let i_idx2 = ((i_column >> 4) << 8) + idx_cc[4][i_column & 15] as usize;
                    let i_idx3 = ((i_column >> 4) << 8) + idx_cc[8][i_column & 15] as usize;
                    *p_dst_u.add(i_idx2) = (*p_dst_u.add(i_idx1) + *p_dst_u.add(i_idx3) + 1) >> 1;
                    *p_dst_v.add(i_idx2) = (*p_dst_v.add(i_idx1) + *p_dst_v.add(i_idx3) + 1) >> 1;
                    let i_idx1 = ((i_column >> 4) << 8) + idx_cc[12][i_column & 15] as usize;
                    *p_dst_u.add(i_idx1) = *p_dst_u.add(i_idx3);
                    *p_dst_v.add(i_idx1) = *p_dst_v.add(i_idx3);
                    i_column += 8;
                }
            }

            let mut i_row = 0;
            while i_row < 16 {
                let mut i_idx3 = 0_usize;
                let mut i_column = 0;
                while i_column < c_width - 8 {
                    let i_idx1 = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize;
                    let i_idx2 =
                        ((i_column >> 4) << 8) + idx_cc[i_row][(i_column + 4) & 15] as usize;
                    i_idx3 = ((i_column >> 4) << 8) + idx_cc[i_row][(i_column + 8) & 15] as usize;
                    *p_dst_u.add(i_idx2) = (*p_dst_u.add(i_idx1) + *p_dst_u.add(i_idx3) + 1) >> 1;
                    *p_dst_v.add(i_idx2) = (*p_dst_v.add(i_idx1) + *p_dst_v.add(i_idx3) + 1) >> 1;
                    i_column += 8;
                }
                let i_idx2 = ((i_column >> 4) << 8) + idx_cc[i_row][(i_column + 4) & 15] as usize;
                *p_dst_u.add(i_idx2) = *p_dst_u.add(i_idx3);
                *p_dst_v.add(i_idx2) = *p_dst_v.add(i_idx3);
                i_row += 4;
            }
        }
        p_src_u = p_dst_u;
        p_src_v = p_dst_v;
    }

    if bd == BD_8 {
        offset = (128 << r_shift_y) / c_mul;
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = ((*p_src_y.add(i_pos) + offset) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        *p_dst.add(i_b) = if b < 0 {
                            0
                        } else if b > 255 {
                            255
                        } else {
                            b as U8
                        };
                        *p_dst.add(1) = if g < 0 {
                            0
                        } else if g > 255 {
                            255
                        } else {
                            g as U8
                        };
                        *p_dst.add(i_r) = if r < 0 {
                            0
                        } else if r > 255 {
                            255
                        } else {
                            r as U8
                        };
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            CF_RGBE => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = (*p_src_y.add(i_pos) * c_mul) >> r_shift_y;
                        let mut r = -((*p_src_u.add(i_pos) * c_mul) >> r_shift_uv);
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        inverse_convert_rgbe(
                            r,
                            g,
                            b,
                            p_dst,
                            p_dst.add(1),
                            p_dst.add(2),
                            p_dst.add(3),
                        );
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            CMYK => {
                let p_src_k = (*pSC).a0MBbuffer[3];
                let i_bias1 = (128 << r_shift_y) / c_mul;
                let i_bias2 = ((128 << r_shift_uv) / c_mul) >> 1;
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut m = ((-*p_src_y.add(i_pos) + i_bias1) * c_mul) >> r_shift_y;
                        let mut c = (*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let y = -(*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut k = ((*p_src_k.add(i_pos) + i_bias2) * c_mul) >> r_shift_uv;
                        k -= c >> 2;
                        c += k;
                        k += m;
                        c += m;
                        m += y;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U8>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        *p_dst.add(0) = if c < 0 {
                            0
                        } else if c > 255 {
                            255
                        } else {
                            c as U8
                        };
                        *p_dst.add(1) = if m < 0 {
                            0
                        } else if m > 255 {
                            255
                        } else {
                            m as U8
                        };
                        *p_dst.add(2) = if y < 0 {
                            0
                        } else if y > 255 {
                            255
                        } else {
                            y as U8
                        };
                        *p_dst.add(3) = if k < 0 {
                            0
                        } else if k > 255 {
                            255
                        } else {
                            k as U8
                        };
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            _ => debug_assert!(false),
        }
    }
    if bd == BD_16 {
        offset = ((((1_i64 << 15) >> n_len) << r_shift_y) / c_mul as i64) as PixelI;
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = ((*p_src_y.add(i_pos) + offset) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        r <<= n_len;
                        g <<= n_len;
                        b <<= n_len;
                        *p_dst.add(0) = if r < 0 {
                            0
                        } else if r > 65535 {
                            65535
                        } else {
                            r as U16
                        };
                        *p_dst.add(1) = if g < 0 {
                            0
                        } else if g > 65535 {
                            65535
                        } else {
                            g as U16
                        };
                        *p_dst.add(2) = if b < 0 {
                            0
                        } else if b > 65535 {
                            65535
                        } else {
                            b as U16
                        };
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            CMYK => {
                let p_src_k = (*pSC).a0MBbuffer[3];
                let i_bias1 = (32768 << r_shift_y) / c_mul;
                let i_bias2 = ((32768 << r_shift_uv) / c_mul) >> 1;
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut m = ((-*p_src_y.add(i_pos) + i_bias1) * c_mul) >> r_shift_y;
                        let mut c = (*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut y = -(*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut k = ((*p_src_k.add(i_pos) + i_bias2) * c_mul) >> r_shift_uv;
                        k -= c >> 2;
                        c += k;
                        k += m;
                        c += m;
                        m += y;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        c <<= n_len;
                        m <<= n_len;
                        y <<= n_len;
                        k <<= n_len;
                        *p_dst.add(0) = if c < 0 {
                            0
                        } else if c > 65535 {
                            65535
                        } else {
                            c as U16
                        };
                        *p_dst.add(1) = if m < 0 {
                            0
                        } else if m > 65535 {
                            65535
                        } else {
                            m as U16
                        };
                        *p_dst.add(2) = if y < 0 {
                            0
                        } else if y > 65535 {
                            65535
                        } else {
                            y as U16
                        };
                        *p_dst.add(3) = if k < 0 {
                            0
                        } else if k > 65535 {
                            65535
                        } else {
                            k as U16
                        };
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            _ => debug_assert!(false),
        }
    }
    if bd == BD_16S {
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = (*p_src_y.add(i_pos) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<I16>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        r <<= n_len;
                        g <<= n_len;
                        b <<= n_len;
                        *p_dst.add(0) = if r < -32768 {
                            -32768
                        } else if r > 32767 {
                            32767
                        } else {
                            r as I16
                        };
                        *p_dst.add(1) = if g < -32768 {
                            -32768
                        } else if g > 32767 {
                            32767
                        } else {
                            g as I16
                        };
                        *p_dst.add(2) = if b < -32768 {
                            -32768
                        } else if b > 32767 {
                            32767
                        } else {
                            b as I16
                        };
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            CMYK => {
                let p_src_k = (*pSC).a0MBbuffer[3];
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut m = -(*p_src_y.add(i_pos) * c_mul) >> r_shift_y;
                        let mut c = (*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut y = -(*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut k = (*p_src_k.add(i_pos) * c_mul) >> r_shift_uv;
                        k -= c >> 2;
                        c += k;
                        k += m;
                        c += m;
                        m += y;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<I16>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        c <<= n_len;
                        m <<= n_len;
                        y <<= n_len;
                        k <<= n_len;
                        *p_dst.add(0) = if c < -32768 {
                            -32768
                        } else if c > 32767 {
                            32767
                        } else {
                            c as I16
                        };
                        *p_dst.add(1) = if m < -32768 {
                            -32768
                        } else if m > 32767 {
                            32767
                        } else {
                            m as I16
                        };
                        *p_dst.add(2) = if y < -32768 {
                            -32768
                        } else if y > 32767 {
                            32767
                        } else {
                            y as I16
                        };
                        *p_dst.add(3) = if k < -32768 {
                            -32768
                        } else if k > 32767 {
                            32767
                        } else {
                            k as I16
                        };
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_16F {
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = (*p_src_y.add(i_pos) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U16>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        *p_dst.add(0) = backward_half(r);
                        *p_dst.add(1) = backward_half(g);
                        *p_dst.add(2) = backward_half(b);
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_32 {
        offset = ((((1_i64 << 31) >> n_len) << r_shift_y) / c_mul as i64) as PixelI;
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = ((*p_src_y.add(i_pos) + offset) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<U32>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        *p_dst.add(0) = (r << n_len) as U32;
                        *p_dst.add(1) = (g << n_len) as U32;
                        *p_dst.add(2) = (b << n_len) as U32;
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_32S {
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = (*p_src_y.add(i_pos) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<I32>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        *p_dst.add(0) = (r << n_len) as I32;
                        *p_dst.add(1) = (g << n_len) as I32;
                        *p_dst.add(2) = (b << n_len) as I32;
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_32F {
        match cf_ext {
            CF_RGB => {
                let mut i_row = i_first_row;
                while i_row < c_height {
                    let i_y = *p_offset_y.add(i_row >> n_bits);
                    let mut i_column = i_first_column;
                    while i_column < c_width {
                        let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                        let mut g = (*p_src_y.add(i_pos) * c_mul) >> r_shift_y;
                        let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                        let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                        g -= r >> 1;
                        r -= ((b + 1) >> 1) - g;
                        b += r;
                        let p_dst = (*pSC)
                            .WMIBI
                            .pv
                            .cast::<libc::c_float>()
                            .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                        *p_dst.add(0) = pixel2float(r, n_exp_bias, n_len);
                        *p_dst.add(1) = pixel2float(g, n_exp_bias, n_len);
                        *p_dst.add(2) = pixel2float(b, n_exp_bias, n_len);
                        i_column += t_scale;
                    }
                    i_row += t_scale;
                }
            }
            Y_ONLY | YUV_444 | NCOMPONENT => {
                output_n_channel_thumbnail(pSC, c_mul, r_shift_y, i_first_row, i_first_column);
            }
            _ => debug_assert!(false),
        }
    } else if bd == BD_1 {
        let i_pos = (*pSC).WMII.cLeadingPadding;
        debug_assert!(cf_ext == Y_ONLY && (*pSC).m_param.cfColorFormat == Y_ONLY);
        if (*pSC).WMII.oOrientation < O_RCW {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits) + i_pos;
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let b_bw = ((*pSC).WMISCP.bBlackWhite
                        ^ ((*p_src_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            > 0) as Bool)) as U8;
                    let p_byte = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add((*p_offset_x.add(i_column >> n_bits) >> 3) + i_y);
                    let c_byte = *p_byte;
                    let c_shift = (7 - (*p_offset_x.add(i_column >> n_bits) & 7)) as U8;
                    *p_byte ^= ((b_bw + (c_byte >> c_shift)) & 0x1) << c_shift;
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        } else {
            let mut i_row = i_first_row;
            while i_row < c_height {
                let i_y = *p_offset_y.add(i_row >> n_bits) + i_pos;
                let mut i_column = i_first_column;
                while i_column < c_width {
                    let b_bw = ((*pSC).WMISCP.bBlackWhite
                        ^ ((*p_src_y
                            .add(((i_column >> 4) << 8) + idx_cc[i_row][i_column & 15] as usize)
                            > 0) as Bool)) as U8;
                    let p_byte = (*pSC)
                        .WMIBI
                        .pv
                        .cast::<U8>()
                        .add(*p_offset_x.add(i_column >> n_bits) + (i_y >> 3));
                    let c_byte = *p_byte;
                    let c_shift = (7 - (i_y & 7)) as U8;
                    *p_byte ^= ((b_bw + (c_byte >> c_shift)) & 0x1) << c_shift;
                    i_column += t_scale;
                }
                i_row += t_scale;
            }
        }
    } else if bd == BD_5 {
        offset = (16 << r_shift_y) / c_mul;
        let mut i_row = i_first_row;
        while i_row < c_height {
            let i_y = *p_offset_y.add(i_row >> n_bits);
            let mut i_column = i_first_column;
            while i_column < c_width {
                let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                let mut g = ((*p_src_y.add(i_pos) + offset) * c_mul) >> r_shift_y;
                let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                g -= r >> 1;
                r -= ((b + 1) >> 1) - g;
                b += r;
                let p_dst = (*pSC)
                    .WMIBI
                    .pv
                    .cast::<U16>()
                    .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                let cr = if r < 0 {
                    0
                } else if r > 31 {
                    31
                } else {
                    r as U16
                };
                let cg = if g < 0 {
                    0
                } else if g > 31 {
                    31
                } else {
                    g as U16
                };
                let cb = if b < 0 {
                    0
                } else if b > 31 {
                    31
                } else {
                    b as U16
                };
                *p_dst = cr + (cg << 5) + (cb << 10);
                i_column += t_scale;
            }
            i_row += t_scale;
        }
    } else if bd == BD_565 {
        offset = (32 << r_shift_y) / c_mul;
        let mut i_row = i_first_row;
        while i_row < c_height {
            let i_y = *p_offset_y.add(i_row >> n_bits);
            let mut i_column = i_first_column;
            while i_column < c_width {
                let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                let mut g = ((*p_src_y.add(i_pos) + offset) * c_mul) >> r_shift_y;
                let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                g -= r >> 1;
                r -= ((b + 1) >> 1) - g;
                b += r;
                r /= 2;
                b /= 2;
                let p_dst = (*pSC)
                    .WMIBI
                    .pv
                    .cast::<U16>()
                    .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                let cr = if r < 0 {
                    0
                } else if r > 31 {
                    31
                } else {
                    r as U16
                };
                let cg = if g < 0 {
                    0
                } else if g > 63 {
                    63
                } else {
                    g as U16
                };
                let cb = if b < 0 {
                    0
                } else if b > 31 {
                    31
                } else {
                    b as U16
                };
                *p_dst = cr + (cg << 5) + (cb << 11);
                i_column += t_scale;
            }
            i_row += t_scale;
        }
    } else if bd == BD_10 {
        offset = (512 << r_shift_y) / c_mul;
        let mut i_row = i_first_row;
        while i_row < c_height {
            let i_y = *p_offset_y.add(i_row >> n_bits);
            let mut i_column = i_first_column;
            while i_column < c_width {
                let i_pos = ((i_column >> 4) << 8) + idx_cc[i_row][i_column & 0xf] as usize;
                let mut g = ((*p_src_y.add(i_pos) + offset) * c_mul) >> r_shift_y;
                let mut r = -(*p_src_u.add(i_pos) * c_mul) >> r_shift_uv;
                let mut b = (*p_src_v.add(i_pos) * c_mul) >> r_shift_uv;
                g -= r >> 1;
                r -= ((b + 1) >> 1) - g;
                b += r;
                let p_dst = (*pSC)
                    .WMIBI
                    .pv
                    .cast::<U32>()
                    .add(*p_offset_x.add(i_column >> n_bits) + i_y);
                let cr = if r < 0 {
                    0
                } else if r > 1023 {
                    1023
                } else {
                    r as U32
                };
                let cg = if g < 0 {
                    0
                } else if g > 1023 {
                    1023
                } else {
                    g as U32
                };
                let cb = if b < 0 {
                    0
                } else if b > 1023 {
                    1023
                } else {
                    b as U32
                };
                *p_dst = cr + (cg << 10) + (cb << 20);
                i_column += t_scale;
            }
            i_row += t_scale;
        }
    }

    if (*pSC).WMISCP.uAlphaMode > 0
        && decode_thumbnail_alpha(pSC, n_bits, c_mul, r_shift_y) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    ICERR_OK
}

/// Original function: `GetVLWordEsc` at `original/jxrlib/image/decode/strdec.c:2433`.
pub unsafe fn get_vl_word_esc(p_io: *mut tagBitIOInfo, i_escape: *mut Int) -> usize {
    let mut s: usize;

    if !i_escape.is_null() {
        *i_escape = 0;
    }

    s = get_bit32(p_io, 8) as usize;
    if s == 0xfd || s == 0xfe || s == 0xff {
        if !i_escape.is_null() {
            *i_escape = s as Int;
        }
        s = 0;
    } else if s < 0xfb {
        s = (s << 8) | get_bit32(p_io, 8) as usize;
    } else {
        s -= 0xfb;
        if s != 0 {
            s = (get_bit32(p_io, 16) as usize) << 16;
            s = (s | get_bit32(p_io, 16) as usize) << 16;
            s <<= 16;
        }
        s |= (get_bit32(p_io, 16) as usize) << 16;
        s |= get_bit32(p_io, 16) as usize;
    }
    s
}

/// Original function: `readIndexTable` at `original/jxrlib/image/decode/strdec.c:2463`.
pub unsafe fn read_index_table(p_sc: *mut CWMImageStrCodec) -> Int {
    let p_io = (*p_sc).pIOHeader;
    read_is(p_sc, p_io);

    if (*p_sc).cNumBitIO > 0 {
        let p_table = (*p_sc).pIndexTable;
        let i_entry = ((*p_sc).cNumBitIO as U32) * ((*p_sc).WMISCP.cNumOfSliceMinus1H + 1);

        if get_bit32(p_io, 16) != 1 {
            return ICERR_ERROR;
        }

        let mut i = 0;
        while i < i_entry {
            read_is(p_sc, p_io);
            *p_table.add(i as usize) = get_vl_word_esc(p_io, std::ptr::null_mut());
            i += 1;
        }
    }

    (*p_sc).cHeaderSize = get_vl_word_esc(p_io, std::ptr::null_mut());
    flush_to_byte(p_io);

    (*p_sc).cHeaderSize += get_pos_read((*p_sc).pIOHeader) as usize;

    ICERR_OK
}

/// Original function: `StrIODecInit` at `original/jxrlib/image/decode/strdec.c:2491`.
pub unsafe fn str_io_dec_init(p_sc: *mut CWMImageStrCodec) -> Int {
    if allocate_bit_io_info(p_sc) != ICERR_OK {
        return ICERR_ERROR;
    }

    attach_is_read((*p_sc).pIOHeader, (*p_sc).WMISCP.pWStream, p_sc);

    read_index_table(p_sc);

    if (*p_sc).WMISCP.bVerbose != 0 {
        libc::printf(
            b"\n%d horizontal tiles:\n\0".as_ptr().cast(),
            ((*p_sc).WMISCP.cNumOfSliceMinus1H + 1) as libc::c_int,
        );
        let mut i: U32 = 0;
        while i <= (*p_sc).WMISCP.cNumOfSliceMinus1H {
            libc::printf(
                b"    offset of tile %d in MBs: %d\n\0".as_ptr().cast(),
                i as libc::c_int,
                (*p_sc).WMISCP.uiTileY[i as usize] as libc::c_int,
            );
            i += 1;
        }

        libc::printf(
            b"\n%d vertical tiles:\n\0".as_ptr().cast(),
            ((*p_sc).WMISCP.cNumOfSliceMinus1V + 1) as libc::c_int,
        );
        i = 0;
        while i <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
            libc::printf(
                b"    offset of tile %d in MBs: %d\n\0".as_ptr().cast(),
                i as libc::c_int,
                (*p_sc).WMISCP.uiTileX[i as usize] as libc::c_int,
            );
            i += 1;
        }

        if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
            libc::printf(b"\nSpatial order bitstream\n\0".as_ptr().cast());
        } else {
            libc::printf(b"\nFrequency order bitstream\n\0".as_ptr().cast());
        }

        if (*p_sc).m_param.bIndexTable == 0 {
            libc::printf(b"\nstreaming mode, no index table.\n\0".as_ptr().cast());
        } else if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
            let mut j: U32 = 0;
            while j <= (*p_sc).WMISCP.cNumOfSliceMinus1H {
                i = 0;
                while i <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
                    let p = (*p_sc)
                        .pIndexTable
                        .add((j * ((*p_sc).WMISCP.cNumOfSliceMinus1V + 1) + i) as usize);
                    if i + j
                        != (*p_sc).WMISCP.cNumOfSliceMinus1H + (*p_sc).WMISCP.cNumOfSliceMinus1V
                    {
                        libc::printf(
                            b"bitstream size for tile (%d, %d): %d.\n\0".as_ptr().cast(),
                            j as libc::c_int,
                            i as libc::c_int,
                            (*p.add(1) - *p.add(0)) as libc::c_int,
                        );
                    } else {
                        libc::printf(
                            b"bitstream size for tile (%d, %d): unknown.\n\0"
                                .as_ptr()
                                .cast(),
                            j as libc::c_int,
                            i as libc::c_int,
                        );
                    }
                    i += 1;
                }
                j += 1;
            }
        } else {
            let mut j: U32 = 0;
            while j <= (*p_sc).WMISCP.cNumOfSliceMinus1H {
                i = 0;
                while i <= (*p_sc).WMISCP.cNumOfSliceMinus1V {
                    let p = (*p_sc)
                        .pIndexTable
                        .add(((j * ((*p_sc).WMISCP.cNumOfSliceMinus1V + 1) + i) * 4) as usize);
                    if i + j
                        != (*p_sc).WMISCP.cNumOfSliceMinus1H + (*p_sc).WMISCP.cNumOfSliceMinus1V
                    {
                        libc::printf(
                            b"bitstream size of (DC, LP, AC, FL) for tile (%d, %d): %d %d %d %d.\n\0".as_ptr().cast(),
                            j as libc::c_int,
                            i as libc::c_int,
                            (*p.add(1) - *p.add(0)) as libc::c_int,
                            (*p.add(2) - *p.add(1)) as libc::c_int,
                            (*p.add(3) - *p.add(2)) as libc::c_int,
                            (*p.add(4) - *p.add(3)) as libc::c_int,
                        );
                    } else {
                        libc::printf(
                            b"bitstream size of (DC, LP, AC, FL) for tile (%d, %d): %d %d %d unknown.\n\0".as_ptr().cast(),
                            j as libc::c_int,
                            i as libc::c_int,
                            (*p.add(1) - *p.add(0)) as libc::c_int,
                            (*p.add(2) - *p.add(1)) as libc::c_int,
                            (*p.add(3) - *p.add(2)) as libc::c_int,
                        );
                    }
                    i += 1;
                }
                j += 1;
            }
        }
    }

    0
}

/// Original function: `StrIODecTerm` at `original/jxrlib/image/decode/strdec.c:2557`.
pub unsafe fn str_io_dec_term(p_sc: *mut CWMImageStrCodec) -> Int {
    detach_is_read(p_sc, (*p_sc).pIOHeader);

    libc::free((*p_sc).m_ppBitIO.cast::<libc::c_void>());
    libc::free((*p_sc).pIndexTable.cast::<libc::c_void>());

    0
}

/// Original function: `initLookupTables` at `original/jxrlib/image/decode/strdec.c:2567`.
pub unsafe fn init_lookup_tables(p_sc: *mut CWMImageStrCodec) -> Int {
    const CB_CHANNELS: [U8; 11] = [1, 1, 2, 2, 2, 4, 4, 4, U8::MAX, U8::MAX, U8::MAX];
    const BD_32: libc::c_int = 5;

    let p_ii = std::ptr::addr_of_mut!((*p_sc).WMII);
    let mut c_stride_x: usize;
    let mut c_stride_y: usize;
    let mut i_first = 0_usize;
    let mut w: usize;
    let mut h: usize;
    let mut i: usize;
    let mut b_reverse: Bool;
    let p_dparam = (*p_sc).m_Dparam;

    if (*p_dparam).cThumbnailScale > 1 {
        w = (*p_ii).cThumbnailWidth;
        h = (*p_ii).cThumbnailHeight;
    } else {
        w = (*p_ii).cWidth;
        h = (*p_ii).cHeight;
    }

    w = w.wrapping_add(
        ((*p_dparam).cROILeftX + (*p_dparam).cThumbnailScale - 1) / (*p_dparam).cThumbnailScale,
    );
    h = h.wrapping_add(
        ((*p_dparam).cROITopY + (*p_dparam).cThumbnailScale - 1) / (*p_dparam).cThumbnailScale,
    );

    match (*p_ii).bdBitDepth {
        BD_16 | BD_16S | BD_5 | BD_565 | BD_16F => {
            c_stride_y = (*p_sc).WMIBI.cbStride / 2;
        }
        BD_32 | BD_32S | BD_32F | BD_10 => {
            c_stride_y = (*p_sc).WMIBI.cbStride / 4;
        }
        _ => {
            c_stride_y = (*p_sc).WMIBI.cbStride;
        }
    }

    match (*p_ii).cfColorFormat {
        YUV_420 => {
            c_stride_x = 6;
            w >>= 1;
            h >>= 1;
        }
        YUV_422 => {
            c_stride_x = 4;
            w >>= 1;
        }
        _ => {
            c_stride_x =
                ((*p_ii).cBitsPerUnit >> 3) / CB_CHANNELS[(*p_ii).bdBitDepth as usize] as usize;
        }
    }

    if (*p_ii).bdBitDepth == BD_1
        || (*p_ii).bdBitDepth == BD_5
        || (*p_ii).bdBitDepth == BD_10
        || (*p_ii).bdBitDepth == BD_565
    {
        c_stride_x = 1;
    }

    if (*p_ii).oOrientation > O_FLIPVH {
        i = c_stride_x;
        c_stride_x = c_stride_y;
        c_stride_y = i;
    }

    let cb_offset_x = w.wrapping_mul(std::mem::size_of::<usize>());
    (*p_dparam).pOffsetX = libc::malloc(cb_offset_x).cast::<usize>();
    if (*p_dparam).pOffsetX.is_null() || cb_offset_x < w {
        return ICERR_ERROR;
    }

    b_reverse = ((*p_ii).oOrientation == O_FLIPH
        || (*p_ii).oOrientation == O_FLIPVH
        || (*p_ii).oOrientation == O_RCW_FLIPV
        || (*p_ii).oOrientation == O_RCW_FLIPVH) as Bool;
    if (*p_dparam).bDecodeFullFrame == 0 {
        i_first =
            ((*p_dparam).cROILeftX + (*p_dparam).cThumbnailScale - 1) / (*p_dparam).cThumbnailScale;
    }

    i = 0;
    while i + i_first < w {
        let reverse_limit = if (*p_dparam).bDecodeFullFrame != 0 {
            w
        } else {
            let chroma_divisor =
                if (*p_ii).cfColorFormat == YUV_420 || (*p_ii).cfColorFormat == YUV_422 {
                    2
                } else {
                    1
                };
            ((*p_dparam).cROIRightX - (*p_dparam).cROILeftX + (*p_dparam).cThumbnailScale)
                / (*p_dparam).cThumbnailScale
                / chroma_divisor
        };
        let x = if b_reverse != 0 {
            reverse_limit - 1 - i
        } else {
            i
        };
        *(*p_dparam).pOffsetX.add(i + i_first) = (*p_ii).cLeadingPadding + x * c_stride_x;
        i += 1;
    }

    let cb_offset_y = h.wrapping_mul(std::mem::size_of::<usize>());
    (*p_dparam).pOffsetY = libc::malloc(cb_offset_y).cast::<usize>();
    if (*p_dparam).pOffsetY.is_null() || cb_offset_y < h {
        return ICERR_ERROR;
    }

    b_reverse = ((*p_ii).oOrientation == O_FLIPV
        || (*p_ii).oOrientation == O_FLIPVH
        || (*p_ii).oOrientation == O_RCW
        || (*p_ii).oOrientation == O_RCW_FLIPV) as Bool;
    if (*p_dparam).bDecodeFullFrame == 0 {
        i_first =
            ((*p_dparam).cROITopY + (*p_dparam).cThumbnailScale - 1) / (*p_dparam).cThumbnailScale;
    }

    i = 0;
    while i + i_first < h {
        let reverse_limit = if (*p_dparam).bDecodeFullFrame != 0 {
            h
        } else {
            ((*p_dparam).cROIBottomY - (*p_dparam).cROITopY + (*p_dparam).cThumbnailScale)
                / (*p_dparam).cThumbnailScale
                / if (*p_ii).cfColorFormat == YUV_420 {
                    2
                } else {
                    1
                }
        };
        let y = if b_reverse != 0 {
            reverse_limit - 1 - i
        } else {
            i
        };
        *(*p_dparam).pOffsetY.add(i + i_first) = y * c_stride_y;
        i += 1;
    }

    ICERR_OK
}

/// Original function: `setROI` at `original/jxrlib/image/decode/strdec.c:2662`.
pub unsafe fn set_roi(p_sc: *mut CWMImageStrCodec) {
    let p_wmii = std::ptr::addr_of_mut!((*p_sc).WMII);
    let p_scp = std::ptr::addr_of_mut!((*p_sc).WMISCP);
    let p_dparam = (*p_sc).m_Dparam;

    (*p_wmii).cWidth = (*p_wmii)
        .cWidth
        .wrapping_sub((*p_sc).m_param.cExtraPixelsLeft + (*p_sc).m_param.cExtraPixelsRight);
    (*p_wmii).cHeight = (*p_wmii)
        .cHeight
        .wrapping_sub((*p_sc).m_param.cExtraPixelsTop + (*p_sc).m_param.cExtraPixelsBottom);

    (*p_dparam).bSkipFlexbits = ((*p_scp).sbSubband == SB_NO_FLEXBITS) as Bool;
    (*p_dparam).bDecodeHP =
        ((*p_scp).sbSubband == SB_ALL || (*p_scp).sbSubband == SB_NO_FLEXBITS) as Bool;
    (*p_dparam).bDecodeLP = ((*p_scp).sbSubband != SB_DC_ONLY) as Bool;
    (*p_dparam).cThumbnailScale = 1;
    while (*p_dparam)
        .cThumbnailScale
        .wrapping_mul((*p_wmii).cThumbnailWidth)
        < (*p_wmii).cWidth
    {
        (*p_dparam).cThumbnailScale <<= 1;
    }
    if (*p_sc).WMISCP.bfBitstreamFormat == FREQUENCY {
        if (*p_dparam).cThumbnailScale >= 4 {
            (*p_dparam).bDecodeHP = FALSE;
        }
        if (*p_dparam).cThumbnailScale >= 16 {
            (*p_dparam).bDecodeLP = FALSE;
        }
    }

    (*p_wmii).cWidth = (*p_wmii)
        .cWidth
        .wrapping_add((*p_sc).m_param.cExtraPixelsLeft + (*p_sc).m_param.cExtraPixelsRight);
    (*p_wmii).cHeight = (*p_wmii)
        .cHeight
        .wrapping_add((*p_sc).m_param.cExtraPixelsTop + (*p_sc).m_param.cExtraPixelsBottom);

    (*p_dparam).cROILeftX = (*p_wmii)
        .cROILeftX
        .wrapping_mul((*p_dparam).cThumbnailScale)
        .wrapping_add((*p_sc).m_param.cExtraPixelsLeft);
    (*p_dparam).cROIRightX = (*p_dparam)
        .cROILeftX
        .wrapping_add(
            (*p_wmii)
                .cROIWidth
                .wrapping_mul((*p_dparam).cThumbnailScale),
        )
        .wrapping_sub(1);
    (*p_dparam).cROITopY = (*p_wmii)
        .cROITopY
        .wrapping_mul((*p_dparam).cThumbnailScale)
        .wrapping_add((*p_sc).m_param.cExtraPixelsTop);
    (*p_dparam).cROIBottomY = (*p_dparam)
        .cROITopY
        .wrapping_add(
            (*p_wmii)
                .cROIHeight
                .wrapping_mul((*p_dparam).cThumbnailScale),
        )
        .wrapping_sub(1);

    if (*p_dparam).cROIRightX >= (*p_wmii).cWidth {
        (*p_dparam).cROIRightX = (*p_wmii).cWidth.wrapping_sub(1);
    }
    if (*p_dparam).cROIBottomY >= (*p_wmii).cHeight {
        (*p_dparam).cROIBottomY = (*p_wmii).cHeight.wrapping_sub(1);
    }

    (*p_dparam).bDecodeFullFrame = (((*p_dparam).cROILeftX.wrapping_add((*p_dparam).cROITopY) == 0)
        && ((*p_dparam).cROIRightX.wrapping_add(15) / 16 >= (*p_wmii).cWidth.wrapping_add(14) / 16)
        && ((*p_dparam).cROIBottomY.wrapping_add(15) / 16
            >= (*p_wmii).cHeight.wrapping_add(14) / 16)) as Bool;

    (*p_dparam).bDecodeFullWidth = (((*p_dparam).cROILeftX == 0)
        && ((*p_dparam).cROIRightX.wrapping_add(15) / 16 >= (*p_wmii).cWidth.wrapping_add(14) / 16))
        as Bool;

    (*p_wmii).cWidth = (*p_wmii)
        .cWidth
        .wrapping_sub((*p_sc).m_param.cExtraPixelsLeft + (*p_sc).m_param.cExtraPixelsRight);
    (*p_wmii).cHeight = (*p_wmii)
        .cHeight
        .wrapping_sub((*p_sc).m_param.cExtraPixelsTop + (*p_sc).m_param.cExtraPixelsBottom);

    if (*p_sc).WMISCP.bfBitstreamFormat == FREQUENCY && (*p_wmii).bSkipFlexbits == TRUE {
        (*p_dparam).bSkipFlexbits = TRUE;
    }

    (*p_sc).cTileRow = 0;
    (*p_sc).cTileColumn = (*p_sc).cTileRow;
}

/// Original function: `StrDecInit` at `original/jxrlib/image/decode/strdec.c:2713`.
pub unsafe fn str_dec_init(p_sc: *mut CWMImageStrCodec) -> Int {
    let cf_int = (*p_sc).m_param.cfColorFormat;
    let cf_ext = (*p_sc).WMII.cfColorFormat;
    let mut i: usize;

    (*p_sc).m_bUVResolutionChange = ((cf_ext != Y_ONLY)
        && ((cf_int == YUV_420 && cf_ext != YUV_420) || (cf_int == YUV_422 && cf_ext != YUV_422))
        && (*p_sc).WMISCP.bYUVData == 0) as Bool;
    if (*p_sc).m_bUVResolutionChange != 0 {
        let c_res = if cf_ext == YUV_422 { 128 } else { 256 };
        (*p_sc).pResU =
            libc::malloc(c_res * (*p_sc).cmbWidth * std::mem::size_of::<PixelI>()).cast::<PixelI>();
        (*p_sc).pResV =
            libc::malloc(c_res * (*p_sc).cmbWidth * std::mem::size_of::<PixelI>()).cast::<PixelI>();
        if (*p_sc).pResU.is_null()
            || (*p_sc).pResV.is_null()
            || c_res * (*p_sc).cmbWidth * std::mem::size_of::<PixelI>() < (*p_sc).cmbWidth
        {
            return ICERR_ERROR;
        }
    }

    if allocate_pred_info(p_sc) != ICERR_OK {
        return ICERR_ERROR;
    }

    if allocate_tile_info(p_sc) != ICERR_OK {
        return ICERR_ERROR;
    }

    if ((*p_sc).m_param.uQPMode & 1) == 0 {
        if allocate_quantizer(
            (*(*p_sc).pTile.add(0)).pQuantizerDC.as_mut_ptr(),
            (*p_sc).m_param.cNumChannels,
            1,
        ) != ICERR_OK
        {
            return ICERR_ERROR;
        }
        set_uniform_quantizer(p_sc, 0);
        i = 0;
        while i < (*p_sc).m_param.cNumChannels {
            (*(*(*p_sc).pTile.add(0)).pQuantizerDC[i]).iIndex = (*p_sc).m_param.uiQPIndexDC[i];
            i += 1;
        }
        format_quantizer(
            (*(*p_sc).pTile.add(0)).pQuantizerDC.as_mut_ptr(),
            ((*p_sc).m_param.uQPMode >> 3) as U8 & 3,
            (*p_sc).m_param.cNumChannels,
            0,
            TRUE,
            (*p_sc).m_param.bScaledArith,
        );
    }

    if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
        if ((*p_sc).m_param.uQPMode & 2) == 0 {
            if allocate_quantizer(
                (*(*p_sc).pTile.add(0)).pQuantizerLP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                1,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }
            set_uniform_quantizer(p_sc, 1);
            if ((*p_sc).m_param.uQPMode & 0x200) == 0 {
                use_dc_quantizer(p_sc, 0);
            } else {
                i = 0;
                while i < (*p_sc).m_param.cNumChannels {
                    (*(*(*p_sc).pTile.add(0)).pQuantizerLP[i]).iIndex =
                        (*p_sc).m_param.uiQPIndexLP[i];
                    i += 1;
                }
                format_quantizer(
                    (*(*p_sc).pTile.add(0)).pQuantizerLP.as_mut_ptr(),
                    ((*p_sc).m_param.uQPMode >> 5) as U8 & 3,
                    (*p_sc).m_param.cNumChannels,
                    0,
                    TRUE,
                    (*p_sc).m_param.bScaledArith,
                );
            }
        }

        if (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS {
            if ((*p_sc).m_param.uQPMode & 4) == 0 {
                if allocate_quantizer(
                    (*(*p_sc).pTile.add(0)).pQuantizerHP.as_mut_ptr(),
                    (*p_sc).m_param.cNumChannels,
                    1,
                ) != ICERR_OK
                {
                    return ICERR_ERROR;
                }
                set_uniform_quantizer(p_sc, 2);

                if ((*p_sc).m_param.uQPMode & 0x400) == 0 {
                    use_lp_quantizer(p_sc, 1, 0);
                } else {
                    i = 0;
                    while i < (*p_sc).m_param.cNumChannels {
                        (*(*(*p_sc).pTile.add(0)).pQuantizerHP[i]).iIndex =
                            (*p_sc).m_param.uiQPIndexHP[i];
                        i += 1;
                    }
                    format_quantizer(
                        (*(*p_sc).pTile.add(0)).pQuantizerHP.as_mut_ptr(),
                        ((*p_sc).m_param.uQPMode >> 7) as U8 & 3,
                        (*p_sc).m_param.cNumChannels,
                        0,
                        FALSE,
                        (*p_sc).m_param.bScaledArith,
                    );
                }
            }
        }
    }

    if (*p_sc).WMISCP.cNumOfSliceMinus1V >= crate::image::sys::windowsmediaphoto::MAX_TILES
        || allocate_coding_context_dec(p_sc, (*p_sc).WMISCP.cNumOfSliceMinus1V as Int + 1)
            != ICERR_OK
    {
        return ICERR_ERROR;
    }

    if (*p_sc).m_bSecondary != 0 {
        (*p_sc).pIOHeader = (*(*p_sc).m_pNextSC).pIOHeader;
        (*p_sc).m_ppBitIO = (*(*p_sc).m_pNextSC).m_ppBitIO;
        (*p_sc).cNumBitIO = (*(*p_sc).m_pNextSC).cNumBitIO;
        (*p_sc).cSB = (*(*p_sc).m_pNextSC).cSB;
    }

    set_bit_io_pointers(p_sc);

    ICERR_OK
}

/// Original function: `StrDecTerm` at `original/jxrlib/image/decode/strdec.c:2794`.
pub unsafe fn str_dec_term(mut p_sc: *mut CWMImageStrCodec) -> Int {
    let jend = if !(*p_sc).m_pNextSC.is_null() { 1 } else { 0 };
    let mut j = 0;

    while j <= jend {
        if (*p_sc).m_bUVResolutionChange != 0 {
            if !(*p_sc).pResU.is_null() {
                libc::free((*p_sc).pResU.cast::<libc::c_void>());
            }
            if !(*p_sc).pResV.is_null() {
                libc::free((*p_sc).pResV.cast::<libc::c_void>());
            }
        }

        free_pred_info(p_sc);

        free_tile_info(p_sc);

        free_coding_context_dec(p_sc);

        if (*p_sc).WMII.cPostProcStrength != 0 {
            term_post_proc(
                std::ptr::addr_of_mut!((*p_sc).pPostProcInfo),
                (*p_sc).m_param.cNumChannels,
            );
        }

        if j == 0 {
            str_io_dec_term(p_sc);

            if !(*(*p_sc).m_Dparam).pOffsetX.is_null() {
                libc::free((*(*p_sc).m_Dparam).pOffsetX.cast::<libc::c_void>());
            }
            if !(*(*p_sc).m_Dparam).pOffsetY.is_null() {
                libc::free((*(*p_sc).m_Dparam).pOffsetY.cast::<libc::c_void>());
            }
        }

        p_sc = (*p_sc).m_pNextSC;
        j += 1;
    }

    0
}

/// Original function: `ReadImagePlaneHeader` at `original/jxrlib/image/decode/strdec.c:2831`.
pub unsafe fn read_image_plane_header(
    pII: *mut tagCWMImageInfo,
    pSCP: *mut tagCWMIStrCodecParam,
    pSC: *mut CWMImageStrCodecParameters,
    pSB: *mut tagSimpleBitIO,
) -> Int {
    (*pSC).cfColorFormat = get_bit32_sb(pSB, 3) as _;
    if (*pSC).cfColorFormat < Y_ONLY || (*pSC).cfColorFormat > NCOMPONENT {
        return ICERR_ERROR;
    }
    (*pSCP).cfColorFormat = (*pSC).cfColorFormat;
    (*pSC).bScaledArith = get_bit32_sb(pSB, 1) as Bool;

    (*pSCP).sbSubband = get_bit32_sb(pSB, 4) as _;

    match (*pSC).cfColorFormat {
        Y_ONLY => {
            (*pSC).cNumChannels = 1;
        }
        YUV_420 => {
            (*pSC).cNumChannels = 3;
            get_bit32_sb(pSB, 1);
            (*pII).cChromaCenteringX = get_bit32_sb(pSB, 3) as U8;
            get_bit32_sb(pSB, 1);
            (*pII).cChromaCenteringY = get_bit32_sb(pSB, 3) as U8;
        }
        YUV_422 => {
            (*pSC).cNumChannels = 3;
            get_bit32_sb(pSB, 1);
            (*pII).cChromaCenteringX = get_bit32_sb(pSB, 3) as U8;
            get_bit32_sb(pSB, 4);
        }
        YUV_444 => {
            (*pSC).cNumChannels = 3;
            get_bit32_sb(pSB, 4);
            get_bit32_sb(pSB, 4);
        }
        NCOMPONENT => {
            (*pSC).cNumChannels = get_bit32_sb(pSB, 4) as usize + 1;
            get_bit32_sb(pSB, 4);
        }
        CMYK => {
            (*pSC).cNumChannels = 4;
        }
        _ => {}
    }

    match (*pII).bdBitDepth {
        BD_16 | BD_16S | BD_32 | BD_32S => {
            (*pSCP).nLenMantissaOrShift = get_bit32_sb(pSB, 8) as U8;
        }
        BD_32F => {
            (*pSCP).nLenMantissaOrShift = get_bit32_sb(pSB, 8) as U8;
            (*pSCP).nExpBias = get_bit32_sb(pSB, 8) as i8;
        }
        _ => {}
    }

    (*pSC).uQPMode = 0;
    if get_bit32_sb(pSB, 1) == 1 {
        (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(
            (read_quantizer_sb((*pSC).uiQPIndexDC.as_mut_ptr(), pSB, (*pSC).cNumChannels) as U32)
                << 3,
        );
    } else {
        (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(1);
    }
    if (*pSCP).sbSubband != SB_DC_ONLY {
        if get_bit32_sb(pSB, 1) == 0 {
            (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(0x200);
            if get_bit32_sb(pSB, 1) == 1 {
                (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(
                    (read_quantizer_sb((*pSC).uiQPIndexLP.as_mut_ptr(), pSB, (*pSC).cNumChannels)
                        as U32)
                        << 5,
                );
            } else {
                (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(2);
            }
        } else {
            (*pSC).uQPMode = (*pSC)
                .uQPMode
                .wrapping_add(((*pSC).uQPMode & 1) << 1)
                .wrapping_add(((*pSC).uQPMode & 0x18) << 2);
        }

        if (*pSCP).sbSubband != SB_NO_HIGHPASS {
            if get_bit32_sb(pSB, 1) == 0 {
                (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(0x400);
                if get_bit32_sb(pSB, 1) == 1 {
                    (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(
                        (read_quantizer_sb(
                            (*pSC).uiQPIndexHP.as_mut_ptr(),
                            pSB,
                            (*pSC).cNumChannels,
                        ) as U32)
                            << 7,
                    );
                } else {
                    (*pSC).uQPMode = (*pSC).uQPMode.wrapping_add(4);
                }
            } else {
                (*pSC).uQPMode = (*pSC)
                    .uQPMode
                    .wrapping_add(((*pSC).uQPMode & 2) << 1)
                    .wrapping_add(((*pSC).uQPMode & 0x60) << 2);
            }
        }
    }

    if (*pSCP).sbSubband == SB_DC_ONLY {
        (*pSC).uQPMode |= 0x200;
    } else if (*pSCP).sbSubband == SB_NO_HIGHPASS {
        (*pSC).uQPMode |= 0x400;
    }

    if ((*pSC).uQPMode & 0x600) == 0 {
        return ICERR_ERROR;
    }

    flush_to_byte_sb(pSB);

    ICERR_OK
}

/// Original function: `ReadWMIHeader` at `original/jxrlib/image/decode/strdec.c:2941`.
pub unsafe fn read_wmi_header(
    pII: *mut tagCWMImageInfo,
    pSCP: *mut tagCWMIStrCodecParam,
    pSC: *mut CWMImageStrCodecParameters,
) -> Int {
    let mut i: U32;
    let b_tiling_present: Bool;
    let b_inscribed: Bool;
    let b_tile_stretch: Bool;
    let b_abbreviated_header: Bool;
    let p_ws = (*pSCP).pWStream;

    let mut sb: tagSimpleBitIO = std::mem::zeroed();
    let p_sb = std::ptr::addr_of_mut!(sb);

    let mut sz_ms = [0_u8; 8];
    let cb_stream: U32 = 0;

    let err = ((*p_ws).Read.unwrap_unchecked())(
        p_ws,
        sz_ms.as_mut_ptr().cast::<libc::c_void>(),
        sz_ms.len(),
    );
    if err != WMP_errSuccess {
        return ICERR_ERROR;
    }
    if &sz_ms[..7] != b"WMPHOTO" {
        return ICERR_ERROR;
    }

    if attach_sb(p_sb, p_ws) != WMP_errSuccess {
        return ICERR_ERROR;
    }

    i = get_bit32_sb(p_sb, 4);
    if i != CODEC_VERSION {
        return ICERR_ERROR;
    }
    (*pSC).cVersion = i as usize;
    i = get_bit32_sb(p_sb, 4);
    if i != CODEC_SUBVERSION as U32
        && i != CODEC_SUBVERSION_NEWSCALING_SOFT_TILES
        && i != CODEC_SUBVERSION_NEWSCALING_HARD_TILES
    {
        return ICERR_ERROR;
    }
    (*pSC).cSubVersion = i as usize;

    (*pSC).bUseHardTileBoundaries = FALSE;
    if (*pSC).cSubVersion == CODEC_SUBVERSION_NEWSCALING_HARD_TILES as usize {
        (*pSC).bUseHardTileBoundaries = TRUE;
    }

    (*pSCP).bUseHardTileBoundaries = (*pSC).bUseHardTileBoundaries;

    b_tiling_present = get_bit32_sb(p_sb, 1) as Bool;
    (*pSCP).bfBitstreamFormat = get_bit32_sb(p_sb, 1) as _;
    (*pII).oOrientation = get_bit32_sb(p_sb, 3) as _;
    (*pSC).bIndexTable = get_bit32_sb(p_sb, 1) as Bool;
    i = get_bit32_sb(p_sb, 2);
    if i == 3 {
        return ICERR_ERROR;
    }
    (*pSCP).olOverlap = i as _;

    b_abbreviated_header = get_bit32_sb(p_sb, 1) as Bool;
    (*pSCP).bdBitDepth = get_bit32_sb(p_sb, 1) as _;
    (*pSCP).bdBitDepth = BD_LONG;
    b_inscribed = get_bit32_sb(p_sb, 1) as Bool;
    (*pSC).bTrimFlexbitsFlag = get_bit32_sb(p_sb, 1) as Bool;
    b_tile_stretch = get_bit32_sb(p_sb, 1) as Bool;
    (*pSC).bRBSwapped = get_bit32_sb(p_sb, 1) as Bool;
    get_bit32_sb(p_sb, 1);
    (*pSC).bAlphaChannel = get_bit32_sb(p_sb, 1) as Bool;

    (*pII).cfColorFormat = get_bit32_sb(p_sb, 4) as _;
    (*pII).bdBitDepth = get_bit32_sb(p_sb, 4) as _;

    if (*pII).bdBitDepth == BD_1alt {
        (*pII).bdBitDepth = BD_1;
        (*pSCP).bBlackWhite = 1;
    }

    (*pII).cWidth = get_bit32_sb(
        p_sb,
        if b_abbreviated_header != FALSE {
            16
        } else {
            32
        },
    ) as usize
        + 1;
    (*pII).cHeight = get_bit32_sb(
        p_sb,
        if b_abbreviated_header != FALSE {
            16
        } else {
            32
        },
    ) as usize
        + 1;
    (*pSC).cExtraPixelsTop = 0;
    (*pSC).cExtraPixelsLeft = 0;
    (*pSC).cExtraPixelsBottom = 0;
    (*pSC).cExtraPixelsRight = 0;
    if b_inscribed == FALSE && ((*pII).cWidth & 0xf) != 0 {
        (*pSC).cExtraPixelsRight = 0x10 - ((*pII).cWidth & 0xf);
    }
    if b_inscribed == FALSE && ((*pII).cHeight & 0xf) != 0 {
        (*pSC).cExtraPixelsBottom = 0x10 - ((*pII).cHeight & 0xf);
    }

    (*pSCP).cNumOfSliceMinus1V = 0;
    (*pSCP).cNumOfSliceMinus1H = 0;
    if b_tiling_present != FALSE {
        (*pSCP).cNumOfSliceMinus1V = get_bit32_sb(p_sb, LOG_MAX_TILES);
        (*pSCP).cNumOfSliceMinus1H = get_bit32_sb(p_sb, LOG_MAX_TILES);
    }
    if (*pSC).bIndexTable == FALSE
        && ((*pSCP).bfBitstreamFormat == FREQUENCY
            || (*pSCP)
                .cNumOfSliceMinus1V
                .wrapping_add((*pSCP).cNumOfSliceMinus1H)
                > 0)
    {
        return ICERR_ERROR;
    }

    (*pSCP).uiTileX[0] = 0;
    (*pSCP).uiTileY[0] = 0;
    i = 0;
    while i < (*pSCP).cNumOfSliceMinus1V {
        (*pSCP).uiTileX[i as usize + 1] =
            get_bit32_sb(p_sb, if b_abbreviated_header != FALSE { 8 } else { 16 })
                .wrapping_add((*pSCP).uiTileX[i as usize]);
        i += 1;
    }
    i = 0;
    while i < (*pSCP).cNumOfSliceMinus1H {
        (*pSCP).uiTileY[i as usize + 1] =
            get_bit32_sb(p_sb, if b_abbreviated_header != FALSE { 8 } else { 16 })
                .wrapping_add((*pSCP).uiTileY[i as usize]);
        i += 1;
    }
    if b_tile_stretch != FALSE {
        i = 0;
        while i < ((*pSCP).cNumOfSliceMinus1V + 1).wrapping_mul((*pSCP).cNumOfSliceMinus1H + 1) {
            get_bit32_sb(p_sb, 8);
            i += 1;
        }
    }

    if b_inscribed != FALSE {
        (*pSC).cExtraPixelsTop = get_bit32_sb(p_sb, 6) as usize;
        (*pSC).cExtraPixelsLeft = get_bit32_sb(p_sb, 6) as usize;
        (*pSC).cExtraPixelsBottom = get_bit32_sb(p_sb, 6) as usize;
        (*pSC).cExtraPixelsRight = get_bit32_sb(p_sb, 6) as usize;
    }

    if (((*pII)
        .cWidth
        .wrapping_add((*pSC).cExtraPixelsLeft)
        .wrapping_add((*pSC).cExtraPixelsRight))
        & 0xf)
        + (((*pII)
            .cHeight
            .wrapping_add((*pSC).cExtraPixelsTop)
            .wrapping_add((*pSC).cExtraPixelsBottom))
            & 0xf)
        != 0
    {
        if ((*pII).cWidth & 0xf)
            .wrapping_add((*pII).cHeight & 0xf)
            .wrapping_add((*pSC).cExtraPixelsLeft)
            .wrapping_add((*pSC).cExtraPixelsTop)
            != 0
        {
            return ICERR_ERROR;
        }
        if (*pII).cWidth <= (*pSC).cExtraPixelsRight || (*pII).cHeight <= (*pSC).cExtraPixelsBottom
        {
            return ICERR_ERROR;
        }
        (*pII).cWidth = (*pII).cWidth.wrapping_sub((*pSC).cExtraPixelsRight);
        (*pII).cHeight = (*pII).cHeight.wrapping_sub((*pSC).cExtraPixelsBottom);
    }

    flush_to_byte_sb(p_sb);

    if read_image_plane_header(pII, pSCP, pSC, p_sb) != ICERR_OK {
        return ICERR_ERROR;
    }

    detach_sb(p_sb);
    (*pSCP).cbStream = (cb_stream.wrapping_sub(get_byte_read_sb(p_sb))) as usize;

    (*pSCP).uAlphaMode = if (*pSC).bAlphaChannel != FALSE {
        (*pSCP).uAlphaMode
    } else {
        0
    };
    (*pSCP).cChannel = (*pSC).cNumChannels;

    if ((*pII).bdBitDepth == BD_5 || (*pII).bdBitDepth == BD_10 || (*pII).bdBitDepth == BD_565)
        && ((*pSCP).cfColorFormat != YUV_444
            && (*pSCP).cfColorFormat != YUV_422
            && (*pSCP).cfColorFormat != YUV_420
            && (*pSCP).cfColorFormat != Y_ONLY)
    {
        return ICERR_ERROR;
    }

    ICERR_OK
}

/// Original function: `ImageStrDecGetInfo` at `original/jxrlib/image/decode/strdec.c:3086`.
pub unsafe fn image_str_dec_get_info(
    pII: *mut tagCWMImageInfo,
    pSCP: *mut tagCWMIStrCodecParam,
) -> Int {
    let mut cMarker: usize = 0;
    let mut aDummy: CWMImageStrCodecParameters = std::mem::zeroed();

    let mut err = ((*(*pSCP).pWStream).GetPos.unwrap_unchecked())(
        (*pSCP).pWStream,
        std::ptr::addr_of_mut!(cMarker),
    );
    if err != crate::WMP_errSuccess {
        return ICERR_ERROR;
    }
    if read_wmi_header(pII, pSCP, std::ptr::addr_of_mut!(aDummy)) != ICERR_OK {
        return ICERR_ERROR;
    }
    err = ((*(*pSCP).pWStream).SetPos.unwrap_unchecked())((*pSCP).pWStream, cMarker);
    if err != crate::WMP_errSuccess {
        return ICERR_ERROR;
    }
    ICERR_OK
}

/// Original function: `WMPhotoValidate` at `original/jxrlib/image/decode/strdec.c:3104`.
pub unsafe fn wm_photo_validate(pII: *mut tagCWMImageInfo, pSCP: *mut tagCWMIStrCodecParam) -> Int {
    let mut cII: tagCWMImageInfo = std::mem::zeroed();
    let cSCP = *pSCP;
    let mut cScale: usize = 1;

    if image_str_dec_get_info(std::ptr::addr_of_mut!(cII), pSCP) != ICERR_OK {
        return ICERR_ERROR;
    }

    (*pII).bdBitDepth = cII.bdBitDepth;
    (*pII).cWidth = cII.cWidth;
    (*pII).cHeight = cII.cHeight;

    if (*pII).cWidth == 0 || (*pII).cHeight == 0 {
        return ICERR_ERROR;
    }

    (*pSCP).bVerbose = cSCP.bVerbose;
    (*pSCP).cbStream = cSCP.cbStream;
    (*pSCP).pWStream = cSCP.pWStream;
    if (*pSCP).uAlphaMode > 1 {
        (*pSCP).uAlphaMode = cSCP.uAlphaMode;
    }

    if (*pSCP).cfColorFormat == NCOMPONENT {
        (*pII).cfColorFormat = NCOMPONENT;
    }
    if (*pSCP).cfColorFormat == CMYK
        && (*pII).cfColorFormat != Y_ONLY
        && (*pII).cfColorFormat != CF_RGB
    {
        (*pII).cfColorFormat = CMYK;
    }
    if (*pSCP).cfColorFormat == YUV_422 && (*pII).cfColorFormat == YUV_420 {
        (*pII).cfColorFormat = YUV_422;
    }
    if (*pSCP).cfColorFormat == YUV_444
        && ((*pII).cfColorFormat == YUV_422 || (*pII).cfColorFormat == YUV_420)
    {
        (*pII).cfColorFormat = YUV_444;
    }
    if cII.cfColorFormat == CF_RGB
        && (*pII).cfColorFormat != Y_ONLY
        && (*pII).cfColorFormat != NCOMPONENT
    {
        (*pII).cfColorFormat = cII.cfColorFormat;
    }
    if cII.cfColorFormat == CF_RGBE {
        (*pII).cfColorFormat = CF_RGBE;
    }

    if (*pII).cThumbnailWidth == 0 || (*pII).cThumbnailWidth > (*pII).cWidth {
        (*pII).cThumbnailWidth = (*pII).cWidth;
    }
    if (*pII).cThumbnailHeight == 0 || (*pII).cThumbnailHeight > (*pII).cHeight {
        (*pII).cThumbnailHeight = (*pII).cHeight;
    }
    if ((*pII).cWidth + (*pII).cThumbnailWidth - 1) / (*pII).cThumbnailWidth
        != ((*pII).cHeight + (*pII).cThumbnailHeight - 1) / (*pII).cThumbnailHeight
    {
        while ((*pII).cWidth + cScale - 1) / cScale > (*pII).cThumbnailWidth
            && ((*pII).cHeight + cScale - 1) / cScale > (*pII).cThumbnailHeight
            && (cScale << 1) != 0
        {
            cScale <<= 1;
        }
    } else {
        cScale = ((*pII).cWidth + (*pII).cThumbnailWidth - 1) / (*pII).cThumbnailWidth;
        if cScale == 0 {
            cScale = 1;
        }
    }
    (*pII).cThumbnailWidth = ((*pII).cWidth + cScale - 1) / cScale;
    (*pII).cThumbnailHeight = ((*pII).cHeight + cScale - 1) / cScale;

    if (*pII).cROIHeight == 0 || (*pII).cROIWidth == 0 {
        (*pII).cROILeftX = 0;
        (*pII).cROITopY = 0;
        (*pII).cROIWidth = (*pII).cThumbnailWidth;
        (*pII).cROIHeight = (*pII).cThumbnailHeight;
    }
    if (*pII).cROILeftX >= (*pII).cThumbnailWidth {
        (*pII).cROILeftX = 0;
    }
    if (*pII).cROITopY >= (*pII).cThumbnailHeight {
        (*pII).cROITopY = 0;
    }
    if (*pII).cROILeftX + (*pII).cROIWidth > (*pII).cThumbnailWidth {
        (*pII).cROIWidth = (*pII).cThumbnailWidth - (*pII).cROILeftX;
    }
    if (*pII).cROITopY + (*pII).cROIHeight > (*pII).cThumbnailHeight {
        (*pII).cROIHeight = (*pII).cThumbnailHeight - (*pII).cROITopY;
    }

    ICERR_OK
}

/// Original function: `InitializeStrDec` at `original/jxrlib/image/decode/strdec.c:3184`.
pub unsafe fn initialize_str_dec(
    pSC: *mut CWMImageStrCodec,
    pParams: *const CWMImageStrCodecParameters,
    pSCIn: *const CWMImageStrCodec,
) {
    (*pSC).m_param = (*pParams).clone();

    (*pSC).cbStruct = std::mem::size_of::<CWMImageStrCodec>();
    (*pSC).WMII = (*pSCIn).WMII;
    (*pSC).WMISCP = (*pSCIn).WMISCP;

    (*pSC).cRow = 0;
    (*pSC).cColumn = 0;

    (*pSC).cmbWidth = ((*pSC).WMII.cWidth + 15) / 16;
    (*pSC).cmbHeight = ((*pSC).WMII.cHeight + 15) / 16;

    (*pSC).Load = Some(output_mb_row);
    (*pSC).Transform = if (*pParams).cSubVersion == CODEC_SUBVERSION {
        Some(inv_transform_macroblock)
    } else {
        Some(inv_transform_macroblock_altered_operators_hard)
    };
    (*pSC).TransformCenter = (*pSC).Transform;

    (*pSC).ProcessTopLeft = Some(process_macroblock_dec);
    (*pSC).ProcessTop = Some(process_macroblock_dec);
    (*pSC).ProcessTopRight = Some(process_macroblock_dec);
    (*pSC).ProcessLeft = Some(process_macroblock_dec);
    (*pSC).ProcessCenter = Some(process_macroblock_dec);
    (*pSC).ProcessRight = Some(process_macroblock_dec);
    (*pSC).ProcessBottomLeft = Some(process_macroblock_dec);
    (*pSC).ProcessBottom = Some(process_macroblock_dec);
    (*pSC).ProcessBottomRight = Some(process_macroblock_dec);

    (*pSC).m_pNextSC = std::ptr::null_mut();
    (*pSC).m_bSecondary = FALSE;
}

/// Original function: `ImageStrDecInit` at `original/jxrlib/image/decode/strdec.c:3222`.
pub unsafe fn image_str_dec_init(
    pII: *mut tagCWMImageInfo,
    pSCP: *mut tagCWMIStrCodecParam,
    pctxSC: *mut *mut libc::c_void,
) -> Int {
    static CB_CHANNELS: [usize; BD_MAX as usize] = [2, 4];

    let cb_channel: usize;
    let cblk_chroma: usize;
    let mut cb_mac_block_stride: usize;
    let cb_mac_block_chroma: usize;
    let c_mac_block: usize;

    let mut sc: CWMImageStrCodec = std::mem::zeroed();
    let p_sc: *mut CWMImageStrCodec;
    let mut p_next_sc: *mut CWMImageStrCodec = std::ptr::null_mut();
    let mut pb: *mut libc::c_char;
    let mut cb: usize;
    let mut i: usize;
    let mut b_lossy_transcoding = FALSE;
    let b_use_hard_tile_boundaries: Bool;
    let b_less_than_64_bit = std::mem::size_of::<*mut libc::c_void>() < 8;

    *pctxSC = std::ptr::null_mut();

    if wm_photo_validate(pII, pSCP) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*pSCP).sbSubband == SB_ISOLATED {
        return ICERR_ERROR;
    }

    sc.WMISCP.pWStream = (*pSCP).pWStream;
    if read_wmi_header(
        std::ptr::addr_of_mut!(sc.WMII),
        std::ptr::addr_of_mut!(sc.WMISCP),
        std::ptr::addr_of_mut!(sc.m_param),
    ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    b_use_hard_tile_boundaries = sc.WMISCP.bUseHardTileBoundaries;
    if sc.WMII.cfColorFormat == CMYK && (*pII).cfColorFormat == CF_RGB {
        b_lossy_transcoding = TRUE;
    }
    let _ = b_lossy_transcoding;
    if (*pSCP).cfColorFormat != CMYK && (*pII).cfColorFormat == CMYK {
        return ICERR_ERROR;
    }

    sc.WMISCP = *pSCP;
    sc.WMII = *pII;

    sc.WMII.cWidth = sc
        .WMII
        .cWidth
        .wrapping_add(sc.m_param.cExtraPixelsLeft)
        .wrapping_add(sc.m_param.cExtraPixelsRight);
    sc.WMII.cHeight = sc
        .WMII
        .cHeight
        .wrapping_add(sc.m_param.cExtraPixelsTop)
        .wrapping_add(sc.m_param.cExtraPixelsBottom);
    (*pII).cROILeftX = (*pII).cROILeftX.wrapping_add(sc.m_param.cExtraPixelsLeft);
    (*pII).cROITopY = (*pII).cROITopY.wrapping_add(sc.m_param.cExtraPixelsTop);

    cb_channel = CB_CHANNELS[sc.WMISCP.bdBitDepth as usize];
    cblk_chroma = CBLK_CHROMAS[sc.m_param.cfColorFormat as usize] as usize;

    cb_mac_block_stride = cb_channel * 16 * 16;
    cb_mac_block_chroma = cb_channel * 16 * cblk_chroma;
    c_mac_block = (sc.WMII.cWidth + 15) / 16;

    cb = std::mem::size_of::<CWMImageStrCodec>()
        + (128 - 1)
        + std::mem::size_of::<CWMDecoderParameters>();
    cb += (PACKETLENGTH * 4 - 1) + (PACKETLENGTH * 2) + std::mem::size_of::<tagBitIOInfo>();

    i = (cb_mac_block_stride + cb_mac_block_chroma * (sc.m_param.cNumChannels - 1)) * 2;
    if b_less_than_64_bit && ((i * (c_mac_block >> 16)) & 0xffffc000) != 0 {
        return ICERR_ERROR;
    }
    cb += i * c_mac_block;

    pb = libc::malloc(cb).cast::<libc::c_char>();
    if pb.is_null() {
        return crate::WMP_errOutOfMemory;
    }
    std::ptr::write_bytes(pb.cast::<u8>(), 0, cb);

    p_sc = pb.cast::<CWMImageStrCodec>();
    pb = pb.add(std::mem::size_of::<CWMImageStrCodec>());
    if p_sc.is_null() {
        return ICERR_ERROR;
    }

    (*p_sc).m_fMeasurePerf = (*pSCP).fMeasurePerf;
    if (*p_sc).m_fMeasurePerf != 0 {
        perf_timer_new(std::ptr::addr_of_mut!((*p_sc).m_ptEndToEndPerf));
        perf_timer_new(std::ptr::addr_of_mut!((*p_sc).m_ptEncDecPerf));
        perf_timer_start((*p_sc).m_ptEndToEndPerf);
        perf_timer_start((*p_sc).m_ptEncDecPerf);
        perf_timer_copy_start_time((*p_sc).m_ptEncDecPerf, (*p_sc).m_ptEndToEndPerf);
    }

    (*p_sc).m_Dparam = pb.cast::<CWMDecoderParameters>();
    pb = pb.add(std::mem::size_of::<CWMDecoderParameters>());
    (*p_sc).cbChannel = cb_channel;
    (*p_sc).bUseHardTileBoundaries = b_use_hard_tile_boundaries;

    initialize_str_dec(p_sc, std::ptr::addr_of!(sc.m_param), std::ptr::addr_of!(sc));

    pb = ((pb as usize + 128 - 1) & !(128 - 1)) as *mut libc::c_char;
    i = 0;
    while i < (*p_sc).m_param.cNumChannels {
        (*p_sc).a0MBbuffer[i] = pb.cast::<PixelI>();
        pb = pb.add(cb_mac_block_stride * (*p_sc).cmbWidth);
        (*p_sc).a1MBbuffer[i] = pb.cast::<PixelI>();
        pb = pb.add(cb_mac_block_stride * (*p_sc).cmbWidth);
        cb_mac_block_stride = cb_mac_block_chroma;
        i += 1;
    }

    pb = (((pb as usize + PACKETLENGTH * 4 - 1) & !(PACKETLENGTH * 4 - 1)) as *mut libc::c_char)
        .add(PACKETLENGTH * 2);
    (*p_sc).pIOHeader = pb.cast::<tagBitIOInfo>();

    if (*p_sc).m_param.bAlphaChannel != 0 {
        let mut sb: tagSimpleBitIO = std::mem::zeroed();
        cb_mac_block_stride = cb_channel * 16 * 16;

        cb = std::mem::size_of::<CWMImageStrCodec>()
            + (128 - 1)
            + cb_mac_block_stride * c_mac_block * 2;
        pb = libc::malloc(cb).cast::<libc::c_char>();
        if pb.is_null() {
            return crate::WMP_errOutOfMemory;
        }
        std::ptr::write_bytes(pb.cast::<u8>(), 0, cb);

        p_next_sc = pb.cast::<CWMImageStrCodec>();
        pb = pb.add(std::mem::size_of::<CWMImageStrCodec>());

        if attach_sb(std::ptr::addr_of_mut!(sb), (*pSCP).pWStream) != crate::WMP_errSuccess {
            return ICERR_ERROR;
        }
        initialize_str_dec(
            p_next_sc,
            std::ptr::addr_of!(sc.m_param),
            std::ptr::addr_of!(sc),
        );
        read_image_plane_header(
            std::ptr::addr_of_mut!((*p_next_sc).WMII),
            std::ptr::addr_of_mut!((*p_next_sc).WMISCP),
            std::ptr::addr_of_mut!((*p_next_sc).m_param),
            std::ptr::addr_of_mut!(sb),
        );
        detach_sb(std::ptr::addr_of_mut!(sb));

        if p_next_sc.is_null() {
            return ICERR_ERROR;
        }
        (*p_next_sc).m_Dparam = (*p_sc).m_Dparam;
        (*p_next_sc).cbChannel = cb_channel;

        (*p_next_sc).m_param.cfColorFormat = Y_ONLY;
        (*p_next_sc).m_param.cNumChannels = 1;
        (*p_next_sc).m_param.bAlphaChannel = TRUE;

        pb = ((pb as usize + 128 - 1) & !(128 - 1)) as *mut libc::c_char;
        (*p_next_sc).a0MBbuffer[0] = pb.cast::<PixelI>();
        pb = pb.add(cb_mac_block_stride * (*p_next_sc).cmbWidth);
        (*p_next_sc).a1MBbuffer[0] = pb.cast::<PixelI>();

        (*p_next_sc).pIOHeader = (*p_sc).pIOHeader;

        (*p_next_sc).m_pNextSC = p_sc;
        (*p_next_sc).m_bSecondary = TRUE;
    } else {
        (*p_sc).WMISCP.uAlphaMode = 0;
    }

    if str_io_dec_init(p_sc) != ICERR_OK {
        return ICERR_ERROR;
    }
    if str_dec_init(p_sc) != ICERR_OK {
        return ICERR_ERROR;
    }
    if !p_next_sc.is_null() && str_dec_init(p_next_sc) != ICERR_OK {
        return ICERR_ERROR;
    }

    (*p_sc).m_pNextSC = p_next_sc;

    *pII = (*p_sc).WMII;
    *pSCP = (*p_sc).WMISCP;
    *pctxSC = p_sc.cast::<libc::c_void>();

    if (*p_sc).WMII.cPostProcStrength != 0 {
        init_post_proc(
            std::ptr::addr_of_mut!((*p_sc).pPostProcInfo),
            (*p_sc).cmbWidth,
            (*p_sc).m_param.cNumChannels,
        );
        if (*p_sc).m_param.bAlphaChannel != 0 {
            init_post_proc(
                std::ptr::addr_of_mut!((*p_next_sc).pPostProcInfo),
                (*p_next_sc).cmbWidth,
                (*p_next_sc).m_param.cNumChannels,
            );
        }
    }

    if (*p_sc).m_fMeasurePerf != 0 {
        perf_timer_stop((*p_sc).m_ptEncDecPerf);
    }

    ICERR_OK
}

/// Original function: `ImageStrDecDecode` at `original/jxrlib/image/decode/strdec.c:3408`.
pub unsafe fn image_str_dec_decode(
    ctx_sc: *mut libc::c_void,
    p_bi: *const tagCWMImageBufferInfo,
) -> Int {
    let p_sc = ctx_sc.cast::<CWMImageStrCodec>();
    let p_next_sc = (*p_sc).m_pNextSC;
    let c_mb_row: usize;
    let mut k: usize;

    let mut process_left;
    let mut process_center;
    let mut process_right;
    let mut transform: Option<ImageDataProc>;
    let i_chroma_elements = if (*p_sc).m_param.cfColorFormat == YUV_420 {
        8 * 8
    } else if (*p_sc).m_param.cfColorFormat == YUV_422 {
        8 * 16
    } else {
        16 * 16
    };

    if std::mem::size_of::<CWMImageStrCodec>() != (*p_sc).cbStruct {
        return ICERR_ERROR;
    }

    if (*p_sc).m_fMeasurePerf != 0 {
        perf_timer_start((*p_sc).m_ptEncDecPerf);
    }

    (*p_sc).WMIBI = *p_bi;

    set_roi(p_sc);
    if !p_next_sc.is_null() {
        (*p_next_sc).WMIBI = (*p_sc).WMIBI;
        set_roi(p_next_sc);
    }

    c_mb_row = if (*(*p_sc).m_Dparam).bDecodeFullFrame != 0 {
        (*p_sc).cmbHeight
    } else {
        ((*(*p_sc).m_Dparam).cROIBottomY + 16) >> 4
    };

    if init_lookup_tables(p_sc) != ICERR_OK {
        return ICERR_ERROR;
    }
    if !p_next_sc.is_null() && init_lookup_tables(p_next_sc) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*p_sc).WMII.bdBitDepth == BD_1 {
        let mut i = 0;
        while i < (*p_sc).WMIBI.cLine {
            std::ptr::write_bytes((*p_sc).WMIBI.pv.cast::<U8>(), 0, (*p_sc).WMIBI.cbStride);
            i += 1;
        }
    }

    (*p_sc).cRow = 0;
    process_left = (*p_sc).ProcessTopLeft;
    process_center = (*p_sc).ProcessTop;
    process_right = (*p_sc).ProcessTopRight;
    transform = if (*p_sc).m_param.cSubVersion == CODEC_SUBVERSION {
        Some(inv_transform_macroblock)
    } else {
        Some(inv_transform_macroblock_altered_operators_hard)
    };

    (*p_sc).cRow = 0;
    while (*p_sc).cRow <= c_mb_row {
        (*p_sc).cColumn = 0;
        init_mr_ptr(p_sc);

        std::ptr::write_bytes((*p_sc).p1MBbuffer[0], 0, 16 * 16 * (*p_sc).cmbWidth);
        k = 1;
        while k < (*p_sc).m_param.cNumChannels {
            std::ptr::write_bytes(
                (*p_sc).p1MBbuffer[k],
                0,
                i_chroma_elements * (*p_sc).cmbWidth,
            );
            k += 1;
        }
        if !(*p_sc).m_pNextSC.is_null() {
            std::ptr::write_bytes(
                (*(*p_sc).m_pNextSC).p1MBbuffer[0],
                0,
                16 * 16 * (*(*p_sc).m_pNextSC).cmbWidth,
            );
        }

        if (process_left.unwrap_unchecked())(p_sc) != ICERR_OK {
            return ICERR_ERROR;
        }
        advance_mr_ptr(p_sc);

        (*p_sc).Transform = transform;
        (*p_sc).cColumn = 1;
        while (*p_sc).cColumn < (*p_sc).cmbWidth {
            if (process_center.unwrap_unchecked())(p_sc) != ICERR_OK {
                return ICERR_ERROR;
            }
            advance_mr_ptr(p_sc);
            (*p_sc).cColumn += 1;
        }
        (*p_sc).Transform = if (*p_sc).m_param.cSubVersion == CODEC_SUBVERSION {
            Some(inv_transform_macroblock)
        } else {
            Some(inv_transform_macroblock_altered_operators_hard)
        };

        if (process_right.unwrap_unchecked())(p_sc) != ICERR_OK {
            return ICERR_ERROR;
        }

        if (*p_sc).cRow != 0 {
            if (*(*p_sc).m_Dparam).cThumbnailScale < 2
                && ((*(*p_sc).m_Dparam).bDecodeFullFrame != 0
                    || (((*p_sc).cRow * 16 > (*(*p_sc).m_Dparam).cROITopY)
                        && ((*p_sc).cRow * 16 <= (*(*p_sc).m_Dparam).cROIBottomY + 16)))
            {
                if ((*p_sc).Load.unwrap_unchecked())(p_sc) != ICERR_OK {
                    return ICERR_ERROR;
                }
            }

            if (*(*p_sc).m_Dparam).cThumbnailScale >= 2 && decode_thumbnail(p_sc) != ICERR_OK {
                return ICERR_ERROR;
            }
        }

        advance_one_mb_row(p_sc);
        swap_mr_ptr(p_sc);

        if (*p_sc).cRow == c_mb_row.wrapping_sub(1) {
            process_left = (*p_sc).ProcessBottomLeft;
            process_center = (*p_sc).ProcessBottom;
            process_right = (*p_sc).ProcessBottomRight;
            transform = if (*p_sc).m_param.cSubVersion == CODEC_SUBVERSION {
                Some(inv_transform_macroblock)
            } else {
                Some(inv_transform_macroblock_altered_operators_hard)
            };
        } else {
            process_left = (*p_sc).ProcessLeft;
            process_center = (*p_sc).ProcessCenter;
            process_right = (*p_sc).ProcessRight;
            transform = (*p_sc).TransformCenter;
        }

        (*p_sc).cRow += 1;
    }

    fixup_y_only_to_others(p_sc, p_bi);

    if (*p_sc).m_fMeasurePerf != 0 {
        perf_timer_stop((*p_sc).m_ptEncDecPerf);
    }
    ICERR_OK
}

/// Original function: `ImageStrDecTerm` at `original/jxrlib/image/decode/strdec.c:3603`.
pub unsafe fn image_str_dec_term(ctx_sc: *mut libc::c_void) -> Int {
    let p_sc = ctx_sc.cast::<CWMImageStrCodec>();
    if p_sc.is_null() {
        return ICERR_OK;
    }
    if std::mem::size_of::<CWMImageStrCodec>() != (*p_sc).cbStruct {
        return ICERR_ERROR;
    }

    if (*p_sc).m_fMeasurePerf != 0 {
        perf_timer_start((*p_sc).m_ptEncDecPerf);
    }

    let p_next_sc = (*p_sc).m_pNextSC;
    str_dec_term(p_sc);
    if (*p_sc).m_fMeasurePerf != 0 {
        perf_timer_stop((*p_sc).m_ptEncDecPerf);
        output_perf_timer_report(p_sc);
        perf_timer_delete((*p_sc).m_ptEncDecPerf);
        perf_timer_delete((*p_sc).m_ptEndToEndPerf);
    }

    if !p_next_sc.is_null() {
        libc::free(p_next_sc.cast::<libc::c_void>());
    }
    libc::free(p_sc.cast::<libc::c_void>());

    ICERR_OK
}
