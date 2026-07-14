// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::decode::decode::{free_coding_context_dec, CWMDecoderParameters};
use crate::image::decode::segdec::{
    decode_macroblock_dc, decode_macroblock_highpass, decode_macroblock_lowpass,
};
use crate::image::decode::str_pred_quant_dec::{pred_ac_dec, pred_dcac_dec};
use crate::image::decode::strdec::{
    read_image_plane_header, read_packets, read_wmi_header, str_dec_init, str_io_dec_init,
    str_io_dec_term,
};
use crate::image::encode::encode::free_coding_context_enc;
use crate::image::encode::strenc::{
    copy_to, encode_mb, str_enc_init, str_io_enc_term, write_image_plane_header, write_index_table,
    write_index_table_null, write_wmi_header,
};
use crate::image::sys::str_pred_quant::{free_pred_info, update_pred_info};
use crate::image::sys::strcodec::{
    advance_one_mb_row, attach_is_write, attach_sb, dct_index, detach_is_write, detach_sb,
    dquant_bits, free_tile_info, get_tile_pos, put_bit16, tagBitIOInfo, tagCWMIMBInfo,
    tagSimpleBitIO, CCodingContext, CWMITile, CWMImageStrCodec, CWMImageStrCodecParameters,
    MAX_CHANNELS, PACKETLENGTH,
};
use crate::image::sys::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMImageInfo, tagCWMTranscodingParam, WMPStream, MAX_TILES, OL_NONE,
    OL_TWO, ORIENTATION, O_FLIPH, O_FLIPV, O_FLIPVH, O_NONE, O_RCW, O_RCW_FLIPH, O_RCW_FLIPV,
    O_RCW_FLIPVH, SB_ALL, SB_DC_ONLY, SB_MAX, SB_NO_FLEXBITS, SB_NO_HIGHPASS, SPATIAL,
};
use crate::jxrgluelib::jxrglue::{YUV_420, YUV_422, YUV_444, Y_ONLY};
use crate::{Bool, Int, PixelI, FALSE, ICERR_ERROR, ICERR_OK, TRUE, U32, U8};

use crate::image::encode::strenc::write_packet_header;

const B_FLIP_V: [Bool; 8] = [FALSE, TRUE, FALSE, TRUE, TRUE, TRUE, FALSE, FALSE];
const B_FLIP_H: [Bool; 8] = [FALSE, FALSE, TRUE, TRUE, FALSE, TRUE, FALSE, TRUE];

/// Original struct: `CTileQPInfo` at `original/jxrlib/image/decode/JXRTranscode.c:63`.
#[derive(Debug, Clone, Default)]
pub struct CTileQPInfo {
    pub dcMode: U8,
    pub dcIndex: [U8; MAX_CHANNELS],
    pub bUseDC: Bool,
    pub lpNum: U8,
    pub bUseDCAlpha: Bool,
    pub lpNumAlpha: U8,
    pub lpMode: [U8; 16],
    pub lpIndex: [[U8; MAX_CHANNELS]; 16],
    pub bUseLP: Bool,
    pub hpNum: U8,
    pub bUseLPAlpha: Bool,
    pub hpNumAlpha: U8,
    pub hpMode: [U8; 16],
    pub hpIndex: [[U8; MAX_CHANNELS]; 16],
}

/// Original function: `transcodeQuantizer` at `original/jxrlib/image/decode/JXRTranscode.c:83`.
pub unsafe fn transcode_quantizer(
    p_io: *mut tagBitIOInfo,
    c_index: *mut U8,
    mut c_ch_mode: U8,
    c_channel: usize,
) {
    if c_ch_mode > 2 {
        c_ch_mode = 2;
    }

    if c_channel > 1 {
        put_bit16(p_io, c_ch_mode as U32, 2);
    } else {
        c_ch_mode = 0;
    }

    put_bit16(p_io, *c_index.add(0) as U32, 8);

    if c_ch_mode == 1 {
        put_bit16(p_io, *c_index.add(1) as U32, 8);
    } else if c_ch_mode > 0 {
        let mut i = 1;
        while i < c_channel {
            put_bit16(p_io, *c_index.add(i) as U32, 8);
            i += 1;
        }
    }
}

/// Original function: `transcodeQuantizers` at `original/jxrlib/image/decode/JXRTranscode.c:105`.
pub unsafe fn transcode_quantizers(
    p_io: *mut tagBitIOInfo,
    c_index: *mut [U8; MAX_CHANNELS],
    c_ch_mode: *mut U8,
    c_num: U32,
    c_channel: usize,
    b_copy: Bool,
) {
    put_bit16(p_io, if b_copy == TRUE { 1 } else { 0 }, 1);
    if b_copy == FALSE {
        let mut i = 0;

        put_bit16(p_io, c_num - 1, 4);

        while i < c_num {
            transcode_quantizer(
                p_io,
                (*c_index.add(i as usize)).as_mut_ptr(),
                *c_ch_mode.add(i as usize),
                c_channel,
            );
            i += 1;
        }
    }
}

/// Original function: `transcodeQuantizersAlpha` at `original/jxrlib/image/decode/JXRTranscode.c:118`.
pub unsafe fn transcode_quantizers_alpha(
    p_io: *mut tagBitIOInfo,
    c_index: *mut [U8; MAX_CHANNELS],
    c_num: U32,
    i_channel: usize,
    b_copy: Bool,
) {
    put_bit16(p_io, if b_copy == TRUE { 1 } else { 0 }, 1);
    if b_copy == FALSE {
        let mut i = 0;

        put_bit16(p_io, c_num - 1, 4);

        while i < c_num {
            put_bit16(p_io, (*c_index.add(i as usize))[i_channel] as U32, 8);
            i += 1;
        }
    }
}

/// Original function: `transcodeTileHeader` at `original/jxrlib/image/decode/JXRTranscode.c:131`.
pub unsafe fn transcode_tile_header(p_sc: *mut CWMImageStrCodec, p_tile_qp_info: *mut CTileQPInfo) {
    if (*p_sc).m_bCtxLeft != 0 && (*p_sc).m_bCtxTop != 0 && (*p_sc).m_bSecondary == FALSE {
        let p_context = (*p_sc).m_pCodingContext.add((*p_sc).cTileColumn);
        let mut p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);
        let p_id = (((*p_sc).cTileRow * ((*p_sc).WMISCP.cNumOfSliceMinus1V as usize + 1)
            + (*p_sc).cTileColumn)
            & 0x1f) as U8;
        let p_sc_alpha = if (*p_sc).m_param.bAlphaChannel != 0 {
            (*p_sc).m_pNextSC
        } else {
            std::ptr::null_mut()
        };
        let i_alpha_pos = (*p_sc).m_param.cNumChannels;

        write_packet_header(
            (*p_context).m_pIODC,
            if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
                0
            } else {
                1
            },
            p_id,
        );
        if (*p_sc).m_param.bTrimFlexbitsFlag != 0 && (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
            put_bit16((*p_context).m_pIODC, (*p_context).m_iTrimFlexBits as U32, 4);
        }

        if ((*p_sc).m_param.uQPMode & 1) != 0 {
            transcode_quantizer(
                (*p_context).m_pIODC,
                (*p_tile_qp_info).dcIndex.as_mut_ptr(),
                (*p_tile_qp_info).dcMode,
                (*p_sc).WMISCP.cChannel,
            );
        }
        if !p_sc_alpha.is_null() && ((*p_sc_alpha).m_param.uQPMode & 1) != 0 {
            put_bit16(
                (*p_context).m_pIODC,
                (*p_tile_qp_info).dcIndex[i_alpha_pos] as U32,
                8,
            );
        }

        if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL {
            if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
                if ((*p_sc).m_param.uQPMode & 2) != 0 {
                    transcode_quantizers(
                        (*p_context).m_pIODC,
                        (*p_tile_qp_info).lpIndex.as_mut_ptr(),
                        (*p_tile_qp_info).lpMode.as_mut_ptr(),
                        (*p_tile_qp_info).lpNum as U32,
                        (*p_sc).WMISCP.cChannel,
                        (*p_tile_qp_info).bUseDC,
                    );
                }
                if !p_sc_alpha.is_null() && ((*p_sc_alpha).m_param.uQPMode & 2) != 0 {
                    transcode_quantizers_alpha(
                        (*p_context).m_pIODC,
                        (*p_tile_qp_info).lpIndex.as_mut_ptr(),
                        (*p_tile_qp_info).lpNumAlpha as U32,
                        i_alpha_pos,
                        (*p_tile_qp_info).bUseDCAlpha,
                    );
                }
                if (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS {
                    if ((*p_sc).m_param.uQPMode & 4) != 0 {
                        transcode_quantizers(
                            (*p_context).m_pIODC,
                            (*p_tile_qp_info).hpIndex.as_mut_ptr(),
                            (*p_tile_qp_info).hpMode.as_mut_ptr(),
                            (*p_tile_qp_info).hpNum as U32,
                            (*p_sc).WMISCP.cChannel,
                            (*p_tile_qp_info).bUseLP,
                        );
                    }
                    if !p_sc_alpha.is_null() && ((*p_sc_alpha).m_param.uQPMode & 4) != 0 {
                        transcode_quantizers_alpha(
                            (*p_context).m_pIODC,
                            (*p_tile_qp_info).hpIndex.as_mut_ptr(),
                            (*p_tile_qp_info).hpNumAlpha as U32,
                            i_alpha_pos,
                            (*p_tile_qp_info).bUseLPAlpha,
                        );
                    }
                }
            }
        } else if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
            write_packet_header((*p_context).m_pIOLP, 2, p_id);
            if ((*p_sc).m_param.uQPMode & 2) != 0 {
                transcode_quantizers(
                    (*p_context).m_pIOLP,
                    (*p_tile_qp_info).lpIndex.as_mut_ptr(),
                    (*p_tile_qp_info).lpMode.as_mut_ptr(),
                    (*p_tile_qp_info).lpNum as U32,
                    (*p_sc).WMISCP.cChannel,
                    (*p_tile_qp_info).bUseDC,
                );
            }
            if !p_sc_alpha.is_null() && ((*p_sc_alpha).m_param.uQPMode & 2) != 0 {
                transcode_quantizers_alpha(
                    (*p_context).m_pIOLP,
                    (*p_tile_qp_info).lpIndex.as_mut_ptr(),
                    (*p_tile_qp_info).lpNumAlpha as U32,
                    i_alpha_pos,
                    (*p_tile_qp_info).bUseDCAlpha,
                );
            }

            if (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS {
                write_packet_header((*p_context).m_pIOAC, 3, p_id);
                if ((*p_sc).m_param.uQPMode & 4) != 0 {
                    transcode_quantizers(
                        (*p_context).m_pIOAC,
                        (*p_tile_qp_info).hpIndex.as_mut_ptr(),
                        (*p_tile_qp_info).hpMode.as_mut_ptr(),
                        (*p_tile_qp_info).hpNum as U32,
                        (*p_sc).WMISCP.cChannel,
                        (*p_tile_qp_info).bUseLP,
                    );
                }
                if !p_sc_alpha.is_null() && ((*p_sc_alpha).m_param.uQPMode & 4) != 0 {
                    transcode_quantizers_alpha(
                        (*p_context).m_pIOAC,
                        (*p_tile_qp_info).hpIndex.as_mut_ptr(),
                        (*p_tile_qp_info).hpNumAlpha as U32,
                        i_alpha_pos,
                        (*p_tile_qp_info).bUseLPAlpha,
                    );
                }

                if (*p_sc).WMISCP.sbSubband != SB_NO_FLEXBITS {
                    write_packet_header((*p_context).m_pIOFL, 4, p_id);
                    if (*p_sc).m_param.bTrimFlexbitsFlag != 0 {
                        put_bit16((*p_context).m_pIOFL, (*p_context).m_iTrimFlexBits as U32, 4);
                    }
                }
            }
        }
        (*p_tile).cBitsLP = if (*p_tile_qp_info).bUseDC != 0 {
            0
        } else {
            dquant_bits((*p_tile_qp_info).lpNum) as U8
        };
        (*p_tile).cBitsHP = if (*p_tile_qp_info).bUseLP != 0 {
            0
        } else {
            dquant_bits((*p_tile_qp_info).hpNum) as U8
        };
        if !p_sc_alpha.is_null() {
            p_tile = (*p_sc_alpha).pTile.add((*p_sc).cTileColumn);
            (*p_tile).cBitsLP = if (*p_tile_qp_info).bUseDCAlpha != 0 {
                0
            } else {
                dquant_bits((*p_tile_qp_info).lpNumAlpha) as U8
            };
            (*p_tile).cBitsHP = if (*p_tile_qp_info).bUseLPAlpha != 0 {
                0
            } else {
                dquant_bits((*p_tile_qp_info).hpNumAlpha) as U8
            };
        }
    }
}

/// Original function: `transformDCBlock` at `original/jxrlib/image/decode/JXRTranscode.c:196`.
pub unsafe fn transform_dc_block(
    p_org: *mut PixelI,
    p_dst: *mut PixelI,
    o_orientation: ORIENTATION,
) {
    let o = o_orientation as usize;
    let mut i;

    if B_FLIP_V[o] != FALSE {
        i = 0;
        while i < 16 {
            *p_org.add(i + 1) = -*p_org.add(i + 1);
            *p_org.add(i + 3) = -*p_org.add(i + 3);
            i += 4;
        }
    }

    if B_FLIP_H[o] != FALSE {
        i = 0;
        while i < 4 {
            *p_org.add(i + 4) = -*p_org.add(i + 4);
            *p_org.add(i + 12) = -*p_org.add(i + 12);
            i += 1;
        }
    }

    if o_orientation < O_RCW {
        std::ptr::copy_nonoverlapping(p_org, p_dst, 16);
    } else {
        i = 0;
        while i < 16 {
            *p_dst.add(i) = *p_org.add((i >> 2) + ((i & 3) << 2));
            i += 1;
        }
    }
}

/// Original function: `transformDCBlock422` at `original/jxrlib/image/decode/JXRTranscode.c:215`.
pub unsafe fn transform_dc_block422(
    p_org: *mut PixelI,
    p_dst: *mut PixelI,
    o_orientation: ORIENTATION,
) {
    debug_assert!(o_orientation < O_RCW);
    let o = o_orientation as usize;

    if B_FLIP_V[o] != FALSE {
        *p_org.add(1) = -*p_org.add(1);
        *p_org.add(3) = -*p_org.add(3);
        *p_org.add(4) = -*p_org.add(4);
        *p_org.add(5) = -*p_org.add(5);
        *p_org.add(7) = -*p_org.add(7);
    }

    if B_FLIP_H[o] != FALSE {
        *p_org.add(2) = -*p_org.add(2);
        *p_org.add(3) = -*p_org.add(3);
        *p_org.add(6) = -*p_org.add(6);
        *p_org.add(7) = -*p_org.add(7);
    }

    if B_FLIP_V[o] != FALSE {
        *p_dst.add(0) = *p_org.add(0);
        *p_dst.add(1) = *p_org.add(5);
        *p_dst.add(2) = *p_org.add(6);
        *p_dst.add(3) = *p_org.add(7);
        *p_dst.add(4) = *p_org.add(4);
        *p_dst.add(5) = *p_org.add(1);
        *p_dst.add(6) = *p_org.add(2);
        *p_dst.add(7) = *p_org.add(3);
    } else {
        std::ptr::copy_nonoverlapping(p_org, p_dst, 8);
    }
}

/// Original function: `transformDCBlock420` at `original/jxrlib/image/decode/JXRTranscode.c:231`.
pub unsafe fn transform_dc_block420(
    p_org: *mut PixelI,
    p_dst: *mut PixelI,
    o_orientation: ORIENTATION,
) {
    let o = o_orientation as usize;

    if B_FLIP_V[o] != FALSE {
        *p_org.add(1) = -*p_org.add(1);
        *p_org.add(3) = -*p_org.add(3);
    }

    if B_FLIP_H[o] != FALSE {
        *p_org.add(2) = -*p_org.add(2);
        *p_org.add(3) = -*p_org.add(3);
    }

    *p_dst.add(0) = *p_org.add(0);
    *p_dst.add(3) = *p_org.add(3);
    if o_orientation < O_RCW {
        *p_dst.add(1) = *p_org.add(1);
        *p_dst.add(2) = *p_org.add(2);
    } else {
        *p_dst.add(1) = *p_org.add(2);
        *p_dst.add(2) = *p_org.add(1);
    }
}

/// Original function: `transformACBlocks` at `original/jxrlib/image/decode/JXRTranscode.c:246`.
pub unsafe fn transform_ac_blocks(
    p_org: *mut PixelI,
    p_dst: *mut PixelI,
    o_orientation: ORIENTATION,
) {
    let p_t = dct_index[0].as_ptr();
    let o = o_orientation as usize;
    let mut j = 0;
    let mut p_o = p_org;

    while j < 16 {
        if B_FLIP_V[o] != FALSE {
            let mut i = 0;
            while i < 16 {
                let i1 = *p_t.add(i + 1) as usize;
                let i3 = *p_t.add(i + 3) as usize;
                *p_o.add(i1) = -*p_o.add(i1);
                *p_o.add(i3) = -*p_o.add(i3);
                i += 4;
            }
        }

        if B_FLIP_H[o] != FALSE {
            let mut i = 0;
            while i < 4 {
                let i4 = *p_t.add(i + 4) as usize;
                let i12 = *p_t.add(i + 12) as usize;
                *p_o.add(i4) = -*p_o.add(i4);
                *p_o.add(i12) = -*p_o.add(i12);
                i += 1;
            }
        }

        j += 1;
        p_o = p_o.add(16);
    }

    j = 0;
    while j < 4 {
        let mut i = 0;
        while i < 4 {
            let ii = if B_FLIP_V[o] != FALSE { 3 - i } else { i };
            let jj = if B_FLIP_H[o] != FALSE { 3 - j } else { j };

            if o_orientation < O_RCW {
                std::ptr::copy_nonoverlapping(
                    p_org.add((j * 4 + i) * 16),
                    p_dst.add((jj * 4 + ii) * 16),
                    16,
                );
            } else {
                p_o = p_org.add((j * 4 + i) * 16);
                let p_d = p_dst.add((ii * 4 + jj) * 16);
                let mut k = 1;
                while k < 16 {
                    *p_d.add(*p_t.add(k) as usize) =
                        *p_o.add(*p_t.add((k >> 2) + ((k & 3) << 2)) as usize);
                    k += 1;
                }
            }
            i += 1;
        }
        j += 1;
    }
}

/// Original function: `transformACBlocks422` at `original/jxrlib/image/decode/JXRTranscode.c:278`.
pub unsafe fn transform_ac_blocks422(
    p_org: *mut PixelI,
    p_dst: *mut PixelI,
    o_orientation: ORIENTATION,
) {
    debug_assert!(o_orientation < O_RCW);
    let p_t = dct_index[0].as_ptr();
    let o = o_orientation as usize;
    let mut j = 0;
    let mut p_o = p_org;

    while j < 8 {
        if B_FLIP_V[o] != FALSE {
            let mut i = 0;
            while i < 16 {
                let i1 = *p_t.add(i + 1) as usize;
                let i3 = *p_t.add(i + 3) as usize;
                *p_o.add(i1) = -*p_o.add(i1);
                *p_o.add(i3) = -*p_o.add(i3);
                i += 4;
            }
        }

        if B_FLIP_H[o] != FALSE {
            let mut i = 0;
            while i < 4 {
                let i4 = *p_t.add(i + 4) as usize;
                let i12 = *p_t.add(i + 12) as usize;
                *p_o.add(i4) = -*p_o.add(i4);
                *p_o.add(i12) = -*p_o.add(i12);
                i += 1;
            }
        }

        j += 1;
        p_o = p_o.add(16);
    }

    j = 0;
    while j < 2 {
        let mut i = 0;
        while i < 4 {
            let ii = if B_FLIP_V[o] != FALSE { 3 - i } else { i };
            let jj = if B_FLIP_H[o] != FALSE { 1 - j } else { j };

            std::ptr::copy_nonoverlapping(
                p_org.add((j * 4 + i) * 16),
                p_dst.add((jj * 4 + ii) * 16),
                16,
            );
            i += 1;
        }
        j += 1;
    }
}

/// Original function: `transformACBlocks420` at `original/jxrlib/image/decode/JXRTranscode.c:305`.
pub unsafe fn transform_ac_blocks420(
    p_org: *mut PixelI,
    p_dst: *mut PixelI,
    o_orientation: ORIENTATION,
) {
    let p_t = dct_index[0].as_ptr();
    let o = o_orientation as usize;
    let mut j = 0;
    let mut p_o = p_org;

    while j < 4 {
        if B_FLIP_V[o] != FALSE {
            let mut i = 0;
            while i < 16 {
                let i1 = *p_t.add(i + 1) as usize;
                let i3 = *p_t.add(i + 3) as usize;
                *p_o.add(i1) = -*p_o.add(i1);
                *p_o.add(i3) = -*p_o.add(i3);
                i += 4;
            }
        }

        if B_FLIP_H[o] != FALSE {
            let mut i = 0;
            while i < 4 {
                let i4 = *p_t.add(i + 4) as usize;
                let i12 = *p_t.add(i + 12) as usize;
                *p_o.add(i4) = -*p_o.add(i4);
                *p_o.add(i12) = -*p_o.add(i12);
                i += 1;
            }
        }

        j += 1;
        p_o = p_o.add(16);
    }

    j = 0;
    while j < 2 {
        let mut i = 0;
        while i < 2 {
            let ii = if B_FLIP_V[o] != FALSE { 1 - i } else { i };
            let jj = if B_FLIP_H[o] != FALSE { 1 - j } else { j };

            if o_orientation < O_RCW {
                std::ptr::copy_nonoverlapping(
                    p_org.add((j * 2 + i) * 16),
                    p_dst.add((jj * 2 + ii) * 16),
                    16,
                );
            } else {
                p_o = p_org.add((j * 2 + i) * 16);
                let p_d = p_dst.add((ii * 2 + jj) * 16);
                let mut k = 1;
                while k < 16 {
                    *p_d.add(*p_t.add(k) as usize) =
                        *p_o.add(*p_t.add((k >> 2) + ((k & 3) << 2)) as usize);
                    k += 1;
                }
            }
            i += 1;
        }
        j += 1;
    }
}

/// Original function: `getROI` at `original/jxrlib/image/decode/JXRTranscode.c:337`.
pub unsafe fn get_roi(
    p_ii: *mut tagCWMImageInfo,
    p_core: *mut CWMImageStrCodecParameters,
    p_scp: *mut tagCWMIStrCodecParam,
    p_param: *mut tagCWMTranscodingParam,
) -> Int {
    let o_o = (*p_param).oOrientation;
    let mut i: usize;
    let mut j: usize;
    let i_tile = libc::malloc(MAX_TILES as usize * std::mem::size_of::<usize>()).cast::<usize>();

    if i_tile.is_null() {
        return ICERR_ERROR;
    }

    if (*p_param).cLeftX + (*p_param).cWidth > (*p_ii).cWidth
        || (*p_param).cTopY + (*p_param).cHeight > (*p_ii).cHeight
    {
        return ICERR_ERROR;
    }

    let mut c_width = (*p_param).cWidth;
    let mut c_height = (*p_param).cHeight;
    let mut i_left = (*p_param).cLeftX + (*p_core).cExtraPixelsLeft;
    let mut i_top = (*p_param).cTopY + (*p_core).cExtraPixelsTop;
    if (*p_scp).olOverlap != OL_NONE && (*p_param).bIgnoreOverlap == FALSE {
        let c_blurred = if (*p_scp).olOverlap == OL_TWO { 10 } else { 2 };

        if i_left > c_blurred {
            i_left -= c_blurred;
            c_width += c_blurred;
        } else {
            c_width += i_left;
            i_left = 0;
        }
        if i_top > c_blurred {
            i_top -= c_blurred;
            c_height += c_blurred;
        } else {
            c_height += i_top;
            i_top = 0;
        }
        c_width += c_blurred;
        c_height += c_blurred;
        if i_left + c_width
            > (*p_ii).cWidth + (*p_core).cExtraPixelsLeft + (*p_core).cExtraPixelsRight
        {
            c_width =
                (*p_ii).cWidth + (*p_core).cExtraPixelsLeft + (*p_core).cExtraPixelsRight - i_left;
        }
        if i_top + c_height
            > (*p_ii).cHeight + (*p_core).cExtraPixelsTop + (*p_core).cExtraPixelsBottom
        {
            c_height =
                (*p_ii).cHeight + (*p_core).cExtraPixelsTop + (*p_core).cExtraPixelsBottom - i_top;
        }
    }

    let mb_top = i_top >> 4;
    let mb_left = i_left >> 4;
    let mb_bottom = (i_top + c_height + 15) >> 4;
    let mb_right = (i_left + c_width + 15) >> 4;
    (*p_core).cExtraPixelsLeft += (*p_param).cLeftX - (mb_left << 4);
    (*p_core).cExtraPixelsRight =
        ((mb_right - mb_left) << 4) - (*p_param).cWidth - (*p_core).cExtraPixelsLeft;
    (*p_core).cExtraPixelsTop += (*p_param).cTopY - (mb_top << 4);
    (*p_core).cExtraPixelsBottom =
        ((mb_bottom - mb_top) << 4) - (*p_param).cHeight - (*p_core).cExtraPixelsTop;

    (*p_ii).cWidth =
        ((mb_right - mb_left) << 4) - (*p_core).cExtraPixelsLeft - (*p_core).cExtraPixelsRight;
    (*p_ii).cHeight =
        ((mb_bottom - mb_top) << 4) - (*p_core).cExtraPixelsTop - (*p_core).cExtraPixelsBottom;
    (*p_param).cLeftX = i_left;
    (*p_param).cTopY = i_top;
    (*p_param).cWidth = c_width;
    (*p_param).cHeight = c_height;

    if o_o == O_FLIPH || o_o == O_FLIPVH || o_o == O_RCW_FLIPV || o_o == O_RCW_FLIPVH {
        i = (*p_core).cExtraPixelsLeft;
        (*p_core).cExtraPixelsLeft = (*p_core).cExtraPixelsRight;
        (*p_core).cExtraPixelsRight = i;
    }
    if o_o == O_FLIPV || o_o == O_FLIPVH || o_o == O_RCW || o_o == O_RCW_FLIPV {
        i = (*p_core).cExtraPixelsTop;
        (*p_core).cExtraPixelsTop = (*p_core).cExtraPixelsBottom;
        (*p_core).cExtraPixelsBottom = i;
    }
    if o_o >= O_RCW {
        i = (*p_core).cExtraPixelsLeft;
        (*p_core).cExtraPixelsLeft = (*p_core).cExtraPixelsTop;
        (*p_core).cExtraPixelsTop = i;
        i = (*p_core).cExtraPixelsRight;
        (*p_core).cExtraPixelsRight = (*p_core).cExtraPixelsBottom;
        (*p_core).cExtraPixelsBottom = i;
    }

    i = 0;
    j = 0;
    *i_tile.add(0) = 0;
    while i <= (*p_scp).cNumOfSliceMinus1V as usize {
        if (*p_scp).uiTileX[i] as usize >= mb_left && ((*p_scp).uiTileX[i] as usize) < mb_right {
            if j >= MAX_TILES as usize {
                j = MAX_TILES as usize - 1;
            }
            *i_tile.add(j) = (*p_scp).uiTileX[i] as usize - mb_left;
            j += 1;
        }
        i += 1;
    }
    if *i_tile.add(0) == 0 {
        (*p_scp).cNumOfSliceMinus1V = if j == 0 { 0 } else { (j - 1) as U32 };
        i = 0;
        while i < j {
            (*p_scp).uiTileX[i] = *i_tile.add(i) as U32;
            i += 1;
        }
    } else {
        (*p_scp).uiTileX[0] = 0;
        (*p_scp).cNumOfSliceMinus1V = j as U32;
        i = 1;
        while i <= j {
            (*p_scp).uiTileX[i] = *i_tile.add(i - 1) as U32;
            i += 1;
        }
    }
    if o_o == O_FLIPH || o_o == O_FLIPVH || o_o == O_RCW_FLIPV || o_o == O_RCW_FLIPVH {
        i = 0;
        while i <= (*p_scp).cNumOfSliceMinus1V as usize {
            *i_tile.add(i) = mb_right - mb_left - (*p_scp).uiTileX[i] as usize;
            i += 1;
        }
        (*p_scp).uiTileX[0] = 0;
        i = 1;
        while i <= (*p_scp).cNumOfSliceMinus1V as usize {
            (*p_scp).uiTileX[i] = *i_tile.add((*p_scp).cNumOfSliceMinus1V as usize - i + 1) as U32;
            i += 1;
        }
    }

    i = 0;
    j = 0;
    *i_tile.add(0) = 0;
    while i <= (*p_scp).cNumOfSliceMinus1H as usize {
        if (*p_scp).uiTileY[i] as usize >= mb_top && ((*p_scp).uiTileY[i] as usize) < mb_bottom {
            if j >= MAX_TILES as usize {
                j = MAX_TILES as usize - 1;
            }
            *i_tile.add(j) = (*p_scp).uiTileY[i] as usize - mb_top;
            j += 1;
        }
        i += 1;
    }
    if *i_tile.add(0) == 0 {
        (*p_scp).cNumOfSliceMinus1H = if j == 0 { 0 } else { (j - 1) as U32 };
        i = 0;
        while i < j {
            (*p_scp).uiTileY[i] = *i_tile.add(i) as U32;
            i += 1;
        }
    } else {
        (*p_scp).uiTileY[0] = 0;
        (*p_scp).cNumOfSliceMinus1H = j as U32;
        i = 1;
        while i <= j {
            (*p_scp).uiTileY[i] = *i_tile.add(i - 1) as U32;
            i += 1;
        }
    }
    if o_o == O_FLIPV || o_o == O_FLIPVH || o_o == O_RCW || o_o == O_RCW_FLIPV {
        i = 0;
        while i <= (*p_scp).cNumOfSliceMinus1H as usize {
            *i_tile.add(i) = mb_bottom - mb_top - (*p_scp).uiTileY[i] as usize;
            i += 1;
        }
        (*p_scp).uiTileY[0] = 0;
        i = 1;
        while i <= (*p_scp).cNumOfSliceMinus1H as usize {
            (*p_scp).uiTileY[i] = *i_tile.add((*p_scp).cNumOfSliceMinus1H as usize - i + 1) as U32;
            i += 1;
        }
    }
    if o_o >= O_RCW {
        i = 0;
        while i <= (*p_scp).cNumOfSliceMinus1V as usize {
            *i_tile.add(i) = (*p_scp).uiTileX[i] as usize;
            i += 1;
        }
        i = 0;
        while i <= (*p_scp).cNumOfSliceMinus1H as usize {
            (*p_scp).uiTileX[i] = (*p_scp).uiTileY[i];
            i += 1;
        }
        i = 0;
        while i <= (*p_scp).cNumOfSliceMinus1V as usize {
            (*p_scp).uiTileY[i] = *i_tile.add(i) as U32;
            i += 1;
        }
        i = (*p_scp).cNumOfSliceMinus1H as usize;
        (*p_scp).cNumOfSliceMinus1H = (*p_scp).cNumOfSliceMinus1V;
        (*p_scp).cNumOfSliceMinus1V = i as U32;
    }

    libc::free(i_tile.cast::<libc::c_void>());

    ICERR_OK
}

/// Original function: `isTileBoundary` at `original/jxrlib/image/decode/JXRTranscode.c:445`.
pub unsafe fn is_tile_boundary(p_tile_pos: *mut U32, c_tiles: U32, c_mbs: U32, i_pos: U32) -> Bool {
    let mut i = 0;

    while i < c_tiles {
        if i_pos == *p_tile_pos.add(i as usize) * 16 {
            break;
        }
        i += 1;
    }

    if i < c_tiles || (i_pos + 15) / 16 >= c_mbs {
        TRUE
    } else {
        FALSE
    }
}

/// Original function: `isTileExtraction` at `original/jxrlib/image/decode/JXRTranscode.c:456`.
pub unsafe fn is_tile_extraction(
    p_sc: *mut CWMImageStrCodec,
    p_param: *mut tagCWMTranscodingParam,
) -> Bool {
    if (*p_param).bIgnoreOverlap == FALSE && (*p_sc).WMISCP.olOverlap == OL_NONE {
        (*p_param).bIgnoreOverlap = TRUE;
    }

    if (*p_param).bIgnoreOverlap == TRUE
        && (*p_param).oOrientation == O_NONE
        && (*p_param).bfBitstreamFormat == (*p_sc).WMISCP.bfBitstreamFormat
    {
        if (*p_param).bfBitstreamFormat == SPATIAL
            && (*p_param).sbSubband != (*p_sc).WMISCP.sbSubband
        {
            return FALSE;
        }

        if is_tile_boundary(
            (*p_sc).WMISCP.uiTileX.as_mut_ptr(),
            (*p_sc).WMISCP.cNumOfSliceMinus1V + 1,
            (*p_sc).cmbWidth as U32,
            ((*p_param).cLeftX + (*p_sc).m_param.cExtraPixelsLeft) as U32,
        ) != FALSE
            && is_tile_boundary(
                (*p_sc).WMISCP.uiTileY.as_mut_ptr(),
                (*p_sc).WMISCP.cNumOfSliceMinus1H + 1,
                (*p_sc).cmbHeight as U32,
                ((*p_param).cTopY + (*p_sc).m_param.cExtraPixelsTop) as U32,
            ) != FALSE
            && is_tile_boundary(
                (*p_sc).WMISCP.uiTileX.as_mut_ptr(),
                (*p_sc).WMISCP.cNumOfSliceMinus1V + 1,
                (*p_sc).cmbWidth as U32,
                ((*p_param).cLeftX + (*p_param).cWidth + (*p_sc).m_param.cExtraPixelsLeft) as U32,
            ) != FALSE
            && is_tile_boundary(
                (*p_sc).WMISCP.uiTileY.as_mut_ptr(),
                (*p_sc).WMISCP.cNumOfSliceMinus1H + 1,
                (*p_sc).cmbHeight as U32,
                ((*p_param).cTopY + (*p_param).cHeight + (*p_sc).m_param.cExtraPixelsTop) as U32,
            ) != FALSE
        {
            return TRUE;
        }

        return FALSE;
    }

    FALSE
}

/// Original function: `WMPhotoTranscode` at `original/jxrlib/image/decode/JXRTranscode.c:474`.
pub unsafe fn wm_photo_transcode(
    p_stream_in: *mut WMPStream,
    p_stream_out: *mut WMPStream,
    p_param: *mut tagCWMTranscodingParam,
) -> Int {
    let mut mb_buf_alpha = [0 as PixelI; 256];
    let mut p_frame_buf: *mut PixelI = std::ptr::null_mut();
    let mut p_frame_buf_alpha: *mut PixelI = std::ptr::null_mut();
    let mut p_mb_info: *mut tagCWMIMBInfo = std::ptr::null_mut();
    let mut p_mb_info_alpha: *mut tagCWMIMBInfo = std::ptr::null_mut();
    let mut a_decoder_param = CWMDecoderParameters::default();
    let mut p_io_header_dec: *mut U8 = std::ptr::null_mut();
    let mut p_io_header_enc: *mut U8 = std::ptr::null_mut();
    let mut p_tile_qp_info: *mut CTileQPInfo = std::ptr::null_mut();
    let mut i_alpha_pos = 0usize;

    if p_stream_in.is_null() || p_stream_out.is_null() || p_param.is_null() {
        return ICERR_ERROR;
    }

    let mut o_o = (*p_param).oOrientation;
    let p_sc_dec =
        libc::calloc(1, std::mem::size_of::<CWMImageStrCodec>()).cast::<CWMImageStrCodec>();
    if p_sc_dec.is_null() {
        return ICERR_ERROR;
    }

    (*p_sc_dec).WMISCP.pWStream = p_stream_in;
    if read_wmi_header(
        std::ptr::addr_of_mut!((*p_sc_dec).WMII),
        std::ptr::addr_of_mut!((*p_sc_dec).WMISCP),
        std::ptr::addr_of_mut!((*p_sc_dec).m_param),
    ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    if (*p_sc_dec).WMISCP.cfColorFormat == YUV_422 && o_o >= O_RCW {
        (*p_param).oOrientation = O_NONE;
        o_o = O_NONE;
    }

    (*p_sc_dec).cmbWidth = ((*p_sc_dec).WMII.cWidth
        + (*p_sc_dec).m_param.cExtraPixelsLeft
        + (*p_sc_dec).m_param.cExtraPixelsRight
        + 15)
        / 16;
    (*p_sc_dec).cmbHeight = ((*p_sc_dec).WMII.cHeight
        + (*p_sc_dec).m_param.cExtraPixelsTop
        + (*p_sc_dec).m_param.cExtraPixelsBottom
        + 15)
        / 16;
    (*p_sc_dec).m_param.cNumChannels = (*p_sc_dec).WMISCP.cChannel;
    (*p_sc_dec).m_Dparam = std::ptr::addr_of_mut!(a_decoder_param);
    (*(*p_sc_dec).m_Dparam).bSkipFlexbits =
        ((*p_sc_dec).WMISCP.sbSubband == SB_NO_FLEXBITS) as Bool;
    (*p_sc_dec).m_param.bTranscode = TRUE;

    (*p_param).bIgnoreOverlap = is_tile_extraction(p_sc_dec, p_param);

    let c_unit = if (*p_sc_dec).m_param.cfColorFormat == YUV_420 {
        384
    } else if (*p_sc_dec).m_param.cfColorFormat == YUV_422 {
        512
    } else {
        256 * (*p_sc_dec).m_param.cNumChannels
    };
    if c_unit > 256 * MAX_CHANNELS {
        return ICERR_ERROR;
    }
    let p_mb_buf = libc::malloc(c_unit * std::mem::size_of::<PixelI>()).cast::<PixelI>();
    if p_mb_buf.is_null() {
        return ICERR_ERROR;
    }
    (*p_sc_dec).p1MBbuffer[0] = p_mb_buf;
    (*p_sc_dec).p1MBbuffer[1] = (*p_sc_dec).p1MBbuffer[0].add(256);
    let mut i = 2usize;
    while i < (*p_sc_dec).m_param.cNumChannels {
        (*p_sc_dec).p1MBbuffer[i] =
            (*p_sc_dec).p1MBbuffer[i - 1].add(if (*p_sc_dec).m_param.cfColorFormat == YUV_420 {
                64
            } else if (*p_sc_dec).m_param.cfColorFormat == YUV_422 {
                128
            } else {
                256
            });
        i += 1;
    }

    if (*p_sc_dec).m_param.bAlphaChannel != 0 {
        let mut sb: tagSimpleBitIO = std::mem::zeroed();
        i_alpha_pos = (*p_sc_dec).m_param.cNumChannels;
        (*p_sc_dec).m_pNextSC =
            libc::malloc(std::mem::size_of::<CWMImageStrCodec>()).cast::<CWMImageStrCodec>();
        if (*p_sc_dec).m_pNextSC.is_null() {
            return ICERR_ERROR;
        }
        *(*p_sc_dec).m_pNextSC = (*p_sc_dec).clone();
        (*(*p_sc_dec).m_pNextSC).p1MBbuffer[0] = mb_buf_alpha.as_mut_ptr();
        (*(*p_sc_dec).m_pNextSC).WMISCP.cfColorFormat = Y_ONLY;
        (*(*p_sc_dec).m_pNextSC).WMII.cfColorFormat = Y_ONLY;
        (*(*p_sc_dec).m_pNextSC).m_param.cfColorFormat = Y_ONLY;
        (*(*p_sc_dec).m_pNextSC).WMISCP.cChannel = 1;
        (*(*p_sc_dec).m_pNextSC).m_param.cNumChannels = 1;
        (*(*p_sc_dec).m_pNextSC).m_bSecondary = TRUE;
        (*(*p_sc_dec).m_pNextSC).m_pNextSC = p_sc_dec;

        if attach_sb(std::ptr::addr_of_mut!(sb), (*p_sc_dec).WMISCP.pWStream) != ICERR_OK {
            return ICERR_ERROR;
        }
        read_image_plane_header(
            std::ptr::addr_of_mut!((*(*p_sc_dec).m_pNextSC).WMII),
            std::ptr::addr_of_mut!((*(*p_sc_dec).m_pNextSC).WMISCP),
            std::ptr::addr_of_mut!((*(*p_sc_dec).m_pNextSC).m_param),
            std::ptr::addr_of_mut!(sb),
        );
        detach_sb(std::ptr::addr_of_mut!(sb));

        if str_dec_init((*p_sc_dec).m_pNextSC) != ICERR_OK {
            return ICERR_ERROR;
        }
    } else {
        (*p_param).uAlphaMode = 0;
    }

    let io_header_size =
        (PACKETLENGTH * 4 - 1) + PACKETLENGTH * 4 + std::mem::size_of::<tagBitIOInfo>();
    p_io_header_dec = libc::calloc(1, io_header_size).cast::<U8>();
    if p_io_header_dec.is_null() {
        return ICERR_ERROR;
    }
    (*p_sc_dec).pIOHeader = (((p_io_header_dec as usize + PACKETLENGTH * 4 - 1)
        & !(PACKETLENGTH * 4 - 1))
        + PACKETLENGTH * 2) as *mut tagBitIOInfo;

    if str_io_dec_init(p_sc_dec) != ICERR_OK {
        return ICERR_ERROR;
    }
    if str_dec_init(p_sc_dec) != ICERR_OK {
        return ICERR_ERROR;
    }
    if (*p_sc_dec).m_param.bAlphaChannel != 0 && str_dec_init((*p_sc_dec).m_pNextSC) != ICERR_OK {
        return ICERR_ERROR;
    }

    let p_sc_enc =
        libc::calloc(1, std::mem::size_of::<CWMImageStrCodec>()).cast::<CWMImageStrCodec>();
    if p_sc_enc.is_null() {
        return ICERR_ERROR;
    }

    (*p_sc_enc).WMII = (*p_sc_dec).WMII;
    (*p_sc_enc).WMISCP = (*p_sc_dec).WMISCP;
    (*p_sc_enc).m_param = (*p_sc_dec).m_param.clone();
    (*p_sc_enc).WMISCP.pWStream = p_stream_out;
    (*p_sc_enc).WMISCP.bfBitstreamFormat = (*p_param).bfBitstreamFormat;
    (*p_sc_enc).m_param.cfColorFormat = (*p_sc_enc).WMISCP.cfColorFormat;
    (*p_sc_enc).m_param.cNumChannels = if (*p_sc_enc).WMISCP.cfColorFormat == Y_ONLY {
        1
    } else if (*p_sc_enc).WMISCP.cfColorFormat == YUV_444 {
        3
    } else {
        (*p_sc_enc).WMISCP.cChannel
    };
    (*p_sc_enc).m_param.bAlphaChannel = ((*p_param).uAlphaMode > 0) as Bool;
    (*p_sc_enc).m_param.bTranscode = TRUE;
    if (*p_param).sbSubband >= SB_MAX {
        (*p_param).sbSubband = SB_ALL;
    }
    if (*p_param).sbSubband > (*p_sc_enc).WMISCP.sbSubband {
        (*p_sc_enc).WMISCP.sbSubband = (*p_param).sbSubband;
    }
    (*p_sc_enc).m_bSecondary = FALSE;

    p_io_header_enc = libc::calloc(1, io_header_size).cast::<U8>();
    if p_io_header_enc.is_null() {
        return ICERR_ERROR;
    }
    (*p_sc_enc).pIOHeader = (((p_io_header_enc as usize + PACKETLENGTH * 4 - 1)
        & !(PACKETLENGTH * 4 - 1))
        + PACKETLENGTH * 2) as *mut tagBitIOInfo;

    i = 0;
    while i < (*p_sc_enc).m_param.cNumChannels {
        (*p_sc_enc).pPlane[i] = (*p_sc_dec).p1MBbuffer[i];
        i += 1;
    }

    let total_dec_index =
        (*p_sc_dec).cNumBitIO * ((*p_sc_dec).WMISCP.cNumOfSliceMinus1H as usize + 1);
    i = 1;
    while i < total_dec_index {
        if *(*p_sc_dec).pIndexTable.add(i) == 0 && i + 1 != total_dec_index {
            *(*p_sc_dec).pIndexTable.add(i) = *(*p_sc_dec).pIndexTable.add(i + 1);
        }
        if *(*p_sc_dec).pIndexTable.add(i) != 0
            && *(*p_sc_dec).pIndexTable.add(i) < *(*p_sc_dec).pIndexTable.add(i - 1)
        {
            (*p_param).bIgnoreOverlap = FALSE;
        }
        i += 1;
    }

    if get_roi(
        std::ptr::addr_of_mut!((*p_sc_enc).WMII),
        std::ptr::addr_of_mut!((*p_sc_enc).m_param),
        std::ptr::addr_of_mut!((*p_sc_enc).WMISCP),
        p_param,
    ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    let mb_left = (*p_param).cLeftX >> 4;
    let mb_right = ((*p_param).cLeftX + (*p_param).cWidth + 15) >> 4;
    let mb_top = (*p_param).cTopY >> 4;
    let mb_bottom = ((*p_param).cTopY + (*p_param).cHeight + 15) >> 4;

    if (*p_sc_dec).WMISCP.uiTileX[(*p_sc_dec).WMISCP.cNumOfSliceMinus1V as usize] as usize
        >= mb_left
        && (*p_sc_dec).WMISCP.uiTileX[(*p_sc_dec).WMISCP.cNumOfSliceMinus1V as usize] as usize
            <= mb_right
        && (*p_sc_dec).WMISCP.uiTileY[(*p_sc_dec).WMISCP.cNumOfSliceMinus1H as usize] as usize
            >= mb_top
        && (*p_sc_dec).WMISCP.uiTileY[(*p_sc_dec).WMISCP.cNumOfSliceMinus1H as usize] as usize
            <= mb_bottom
    {
        (*p_param).bIgnoreOverlap = FALSE;
    }

    (*p_sc_enc).bTileExtraction = (*p_param).bIgnoreOverlap;
    let mb_width = mb_right - mb_left;
    let mb_height = mb_bottom - mb_top;
    (*p_sc_enc).cmbWidth = mb_width;
    (*p_sc_enc).cmbHeight = mb_height;
    if o_o >= O_RCW {
        std::mem::swap(&mut (*p_sc_enc).WMII.cWidth, &mut (*p_sc_enc).WMII.cHeight);
        std::mem::swap(&mut (*p_sc_enc).cmbWidth, &mut (*p_sc_enc).cmbHeight);
    }

    if o_o != O_NONE {
        let frame_count = (*p_sc_enc).cmbWidth * (*p_sc_enc).cmbHeight;
        p_frame_buf =
            libc::malloc(frame_count * c_unit * std::mem::size_of::<PixelI>()).cast::<PixelI>();
        if p_frame_buf.is_null()
            || frame_count * c_unit * std::mem::size_of::<PixelI>() < frame_count * c_unit
        {
            return ICERR_ERROR;
        }
        p_mb_info = libc::malloc(frame_count * std::mem::size_of::<tagCWMIMBInfo>())
            .cast::<tagCWMIMBInfo>();
        if p_mb_info.is_null() || frame_count * std::mem::size_of::<tagCWMIMBInfo>() < frame_count {
            return ICERR_ERROR;
        }
        if (*p_param).uAlphaMode > 0 {
            p_frame_buf_alpha =
                libc::malloc(frame_count * 256 * std::mem::size_of::<PixelI>()).cast::<PixelI>();
            if p_frame_buf_alpha.is_null()
                || frame_count * 256 * std::mem::size_of::<PixelI>() < frame_count * 256
            {
                return ICERR_ERROR;
            }
            p_mb_info_alpha = libc::malloc(frame_count * std::mem::size_of::<tagCWMIMBInfo>())
                .cast::<tagCWMIMBInfo>();
            if p_mb_info_alpha.is_null()
                || frame_count * std::mem::size_of::<tagCWMIMBInfo>() < frame_count
            {
                return ICERR_ERROR;
            }
        }
    }

    if o_o < O_RCW && (*p_sc_enc).WMII.oOrientation < O_RCW {
        (*p_sc_enc).WMII.oOrientation ^= o_o;
    } else if o_o >= O_RCW && (*p_sc_enc).WMII.oOrientation >= O_RCW {
        (*p_sc_enc).WMII.oOrientation ^= o_o;
        (*p_sc_enc).WMII.oOrientation =
            ((*p_sc_enc).WMII.oOrientation & 1) * 2 + ((*p_sc_enc).WMII.oOrientation >> 1);
    } else if o_o >= O_RCW && (*p_sc_enc).WMII.oOrientation < O_RCW {
        (*p_sc_enc).WMII.oOrientation =
            o_o ^ (((*p_sc_enc).WMII.oOrientation & 1) * 2 + ((*p_sc_enc).WMII.oOrientation >> 1));
    } else {
        (*p_sc_enc).WMII.oOrientation ^= (o_o & 1) * 2 + (o_o >> 1);
    }

    if (*p_param).bIgnoreOverlap == TRUE {
        attach_is_write((*p_sc_enc).pIOHeader, (*p_sc_enc).WMISCP.pWStream);
        (*p_sc_enc).pTile = (*p_sc_dec).pTile;
        if (*p_sc_enc)
            .WMISCP
            .cNumOfSliceMinus1H
            .wrapping_add((*p_sc_enc).WMISCP.cNumOfSliceMinus1V)
            == 0
            && (*p_sc_enc).WMISCP.bfBitstreamFormat == SPATIAL
        {
            (*p_sc_enc).m_param.bIndexTable = FALSE;
        }
        write_wmi_header(p_sc_enc);
    } else {
        let tile_qp_count = if o_o == O_NONE {
            1
        } else {
            ((*p_sc_enc).WMISCP.cNumOfSliceMinus1H as usize + 1)
                * ((*p_sc_enc).WMISCP.cNumOfSliceMinus1V as usize + 1)
        };
        p_tile_qp_info =
            libc::calloc(tile_qp_count, std::mem::size_of::<CTileQPInfo>()).cast::<CTileQPInfo>();
        if p_tile_qp_info.is_null()
            || tile_qp_count * std::mem::size_of::<CTileQPInfo>() < tile_qp_count
        {
            return ICERR_ERROR;
        }
        if str_enc_init(p_sc_enc) != ICERR_OK {
            return ICERR_ERROR;
        }
    }

    if (*p_param).uAlphaMode > 0 {
        (*p_sc_enc).m_pNextSC =
            libc::malloc(std::mem::size_of::<CWMImageStrCodec>()).cast::<CWMImageStrCodec>();
        if (*p_sc_enc).m_pNextSC.is_null() {
            return ICERR_ERROR;
        }
        *(*p_sc_enc).m_pNextSC = (*p_sc_enc).clone();
        (*(*p_sc_enc).m_pNextSC).pPlane[0] = (*(*p_sc_dec).m_pNextSC).p1MBbuffer[0];
        (*(*p_sc_enc).m_pNextSC).WMISCP.cfColorFormat = Y_ONLY;
        (*(*p_sc_enc).m_pNextSC).WMII.cfColorFormat = Y_ONLY;
        (*(*p_sc_enc).m_pNextSC).m_param.cfColorFormat = Y_ONLY;
        (*(*p_sc_enc).m_pNextSC).WMISCP.cChannel = 1;
        (*(*p_sc_enc).m_pNextSC).m_param.cNumChannels = 1;
        (*(*p_sc_enc).m_pNextSC).m_bSecondary = TRUE;
        (*(*p_sc_enc).m_pNextSC).m_pNextSC = p_sc_enc;
        (*(*p_sc_enc).m_pNextSC).m_param = (*(*p_sc_dec).m_pNextSC).m_param.clone();
        (*p_sc_enc).m_param.bAlphaChannel = TRUE;

        if (*p_param).bIgnoreOverlap == TRUE {
            (*(*p_sc_enc).m_pNextSC).pTile = (*(*p_sc_dec).m_pNextSC).pTile;
        } else if str_enc_init((*p_sc_enc).m_pNextSC) != ICERR_OK {
            return ICERR_ERROR;
        }
        write_image_plane_header((*p_sc_enc).m_pNextSC);
    }

    if (*p_param).bIgnoreOverlap == TRUE {
        let sb_enc = (*p_sc_enc).WMISCP.sbSubband;
        let sb_dec = (*p_sc_dec).WMISCP.sbSubband;
        let cf_enc = if (*p_sc_enc).WMISCP.bfBitstreamFormat == SPATIAL || sb_enc == SB_DC_ONLY {
            1
        } else if sb_enc == SB_NO_HIGHPASS {
            2
        } else if sb_enc == SB_NO_FLEXBITS {
            3
        } else {
            4
        };
        let cf_dec = if (*p_sc_dec).WMISCP.bfBitstreamFormat == SPATIAL || sb_dec == SB_DC_ONLY {
            1
        } else if sb_dec == SB_NO_HIGHPASS {
            2
        } else if sb_dec == SB_NO_FLEXBITS {
            3
        } else {
            4
        };
        let index_count = ((*p_sc_enc).WMISCP.cNumOfSliceMinus1H as usize + 1)
            * ((*p_sc_enc).WMISCP.cNumOfSliceMinus1V as usize + 1)
            * cf_enc;
        (*p_sc_enc).pIndexTable =
            libc::malloc(std::mem::size_of::<usize>() * index_count).cast::<usize>();
        if (*p_sc_enc).pIndexTable.is_null() || cf_enc > cf_dec {
            return ICERR_ERROR;
        }
        (*p_sc_enc).cNumBitIO = cf_enc * ((*p_sc_enc).WMISCP.cNumOfSliceMinus1V as usize + 1);

        let mut l = 0usize;
        let mut j = 0usize;
        while j <= (*p_sc_dec).WMISCP.cNumOfSliceMinus1H as usize {
            i = 0;
            while i <= (*p_sc_dec).WMISCP.cNumOfSliceMinus1V as usize {
                if (*p_sc_dec).WMISCP.uiTileX[i] as usize >= mb_left
                    && ((*p_sc_dec).WMISCP.uiTileX[i] as usize) < mb_right
                    && (*p_sc_dec).WMISCP.uiTileY[j] as usize >= mb_top
                    && ((*p_sc_dec).WMISCP.uiTileY[j] as usize) < mb_bottom
                {
                    let mut k = 0usize;
                    while k < cf_enc {
                        let src = (j * ((*p_sc_dec).WMISCP.cNumOfSliceMinus1V as usize + 1) + i)
                            * cf_dec
                            + k;
                        *(*p_sc_enc).pIndexTable.add(l) = *(*p_sc_dec).pIndexTable.add(src + 1)
                            - *(*p_sc_dec).pIndexTable.add(src);
                        l += 1;
                        k += 1;
                    }
                }
                i += 1;
            }
            j += 1;
        }

        if (*p_sc_enc)
            .WMISCP
            .cNumOfSliceMinus1H
            .wrapping_add((*p_sc_enc).WMISCP.cNumOfSliceMinus1V)
            == 0
            && (*p_sc_enc).WMISCP.bfBitstreamFormat == SPATIAL
        {
            (*p_sc_enc).m_param.bIndexTable = FALSE;
            (*p_sc_enc).cNumBitIO = 0;
            write_index_table_null(p_sc_enc);
        } else {
            write_index_table(p_sc_enc);
        }

        detach_is_write(p_sc_enc, (*p_sc_enc).pIOHeader);

        j = 0;
        l = 0;
        while j <= (*p_sc_dec).WMISCP.cNumOfSliceMinus1H as usize {
            i = 0;
            while i <= (*p_sc_dec).WMISCP.cNumOfSliceMinus1V as usize {
                if (*p_sc_dec).WMISCP.uiTileX[i] as usize >= mb_left
                    && ((*p_sc_dec).WMISCP.uiTileX[i] as usize) < mb_right
                    && (*p_sc_dec).WMISCP.uiTileY[j] as usize >= mb_top
                    && ((*p_sc_dec).WMISCP.uiTileY[j] as usize) < mb_bottom
                {
                    let mut k = 0usize;
                    while k < cf_enc {
                        let src = (j * ((*p_sc_dec).WMISCP.cNumOfSliceMinus1V as usize + 1) + i)
                            * cf_dec
                            + k;
                        ((*(*p_sc_dec).WMISCP.pWStream).SetPos.unwrap_unchecked())(
                            (*p_sc_dec).WMISCP.pWStream,
                            *(*p_sc_dec).pIndexTable.add(src) + (*p_sc_dec).cHeaderSize,
                        );
                        copy_to(
                            (*p_sc_dec).WMISCP.pWStream,
                            (*p_sc_enc).WMISCP.pWStream,
                            *(*p_sc_enc).pIndexTable.add(l),
                        );
                        l += 1;
                        k += 1;
                    }
                }
                i += 1;
            }
            j += 1;
        }
        libc::free((*p_sc_enc).pIndexTable.cast::<libc::c_void>());
    } else {
        write_index_table_null(p_sc_enc);
    }

    (*p_sc_dec).cRow = 0;
    while (*p_sc_dec).cRow < mb_bottom && (*p_param).bIgnoreOverlap == FALSE {
        (*p_sc_dec).cColumn = 0;
        while (*p_sc_dec).cColumn < (*p_sc_dec).cmbWidth {
            let mut c_row = (*p_sc_dec).cRow as Int;
            let mut c_column = (*p_sc_dec).cColumn as Int;
            std::ptr::write_bytes(p_mb_buf, 0, c_unit);
            if (*p_sc_dec).m_param.bAlphaChannel != 0 {
                std::ptr::write_bytes((*(*p_sc_dec).m_pNextSC).p1MBbuffer[0], 0, 256);
                (*(*p_sc_dec).m_pNextSC).cRow = (*p_sc_dec).cRow;
                (*(*p_sc_dec).m_pNextSC).cColumn = (*p_sc_dec).cColumn;
            }

            let mut p_sc_work = p_sc_dec;
            let mut pass = if (*p_sc_dec).m_param.bAlphaChannel != 0 {
                2
            } else {
                1
            };
            while pass > 0 {
                get_tile_pos(p_sc_work, c_column as usize, c_row as usize);
                if pass == 2 {
                    (*(*p_sc_work).m_pNextSC).cTileColumn = (*p_sc_work).cTileColumn;
                    (*(*p_sc_work).m_pNextSC).cTileRow = (*p_sc_work).cTileRow;
                }
                if read_packets(p_sc_work) != ICERR_OK {
                    return ICERR_ERROR;
                }
                let p_context: *mut CCodingContext =
                    (*p_sc_work).m_pCodingContext.add((*p_sc_work).cTileColumn);
                if decode_macroblock_dc(p_sc_work, p_context, c_column, c_row) != ICERR_OK {
                    return ICERR_ERROR;
                }
                if (*p_sc_work).cSB > 1
                    && decode_macroblock_lowpass(p_sc_work, p_context, c_column, c_row) != ICERR_OK
                {
                    return ICERR_ERROR;
                }
                pred_dcac_dec(p_sc_work);
                if (*p_sc_work).cSB > 2
                    && decode_macroblock_highpass(p_sc_work, p_context, c_column, c_row) != ICERR_OK
                {
                    return ICERR_ERROR;
                }
                pred_ac_dec(p_sc_work);
                update_pred_info(
                    p_sc_work,
                    std::ptr::addr_of_mut!((*p_sc_work).MBInfo),
                    c_column as usize,
                    (*p_sc_work).WMISCP.cfColorFormat,
                );
                p_sc_work = (*p_sc_work).m_pNextSC;
                pass -= 1;
            }

            if (*p_sc_dec).cRow >= mb_top
                && (*p_sc_dec).cColumn >= mb_left
                && (*p_sc_dec).cColumn < mb_right
            {
                c_row = ((*p_sc_dec).cRow - mb_top) as Int;
                if B_FLIP_V[o_o as usize] != 0 {
                    c_row = mb_height as Int - c_row - 1;
                }
                c_column = ((*p_sc_dec).cColumn - mb_left) as Int;
                if B_FLIP_H[o_o as usize] != 0 {
                    c_column = mb_width as Int - c_column - 1;
                }

                (*p_sc_enc).m_bCtxLeft = FALSE;
                (*p_sc_enc).m_bCtxTop = FALSE;
                i = 0;
                while i <= (*p_sc_enc).WMISCP.cNumOfSliceMinus1H as usize {
                    if (*p_sc_enc).WMISCP.uiTileY[i]
                        == if o_o < O_RCW {
                            c_row as U32
                        } else {
                            c_column as U32
                        }
                    {
                        (*p_sc_enc).cTileRow = i;
                        (*p_sc_enc).m_bCtxTop = TRUE;
                        break;
                    }
                    i += 1;
                }
                i = 0;
                while i <= (*p_sc_enc).WMISCP.cNumOfSliceMinus1V as usize {
                    if (*p_sc_enc).WMISCP.uiTileX[i]
                        == if o_o < O_RCW {
                            c_column as U32
                        } else {
                            c_row as U32
                        }
                    {
                        (*p_sc_enc).cTileColumn = i;
                        (*p_sc_enc).m_bCtxLeft = TRUE;
                        break;
                    }
                    i += 1;
                }

                if (*p_sc_enc).m_bCtxLeft != 0 && (*p_sc_enc).m_bCtxTop != 0 {
                    let mut p_tmp = p_tile_qp_info;
                    let mut p_tile: *mut CWMITile = (*p_sc_dec).pTile.add((*p_sc_dec).cTileColumn);
                    if o_o != O_NONE {
                        p_tmp = p_tmp.add(
                            (*p_sc_enc).cTileRow
                                * ((*p_sc_enc).WMISCP.cNumOfSliceMinus1V as usize + 1)
                                + (*p_sc_enc).cTileColumn,
                        );
                    }
                    (*p_tmp).dcMode = (*p_tile).cChModeDC;
                    i = 0;
                    while i < (*p_sc_enc).WMISCP.cChannel {
                        (*p_tmp).dcIndex[i] = (*(*p_tile).pQuantizerDC[i]).iIndex;
                        i += 1;
                    }
                    if (*p_sc_enc).WMISCP.sbSubband != SB_DC_ONLY {
                        (*p_tmp).bUseDC = (*p_tile).bUseDC;
                        (*p_tmp).lpNum = (*p_tile).cNumQPLP;
                        if (*p_tmp).bUseDC == FALSE {
                            let mut j = 0usize;
                            while j < (*p_tmp).lpNum as usize {
                                (*p_tmp).lpMode[j] = (*p_tile).cChModeLP[j];
                                i = 0;
                                while i < (*p_sc_enc).WMISCP.cChannel {
                                    (*p_tmp).lpIndex[j][i] =
                                        (*(*p_tile).pQuantizerLP[i].add(j)).iIndex;
                                    i += 1;
                                }
                                j += 1;
                            }
                        }
                        if (*p_sc_enc).WMISCP.sbSubband != SB_NO_HIGHPASS {
                            (*p_tmp).bUseLP = (*p_tile).bUseLP;
                            (*p_tmp).hpNum = (*p_tile).cNumQPHP;
                            if (*p_tmp).bUseLP == FALSE {
                                let mut j = 0usize;
                                while j < (*p_tmp).hpNum as usize {
                                    (*p_tmp).hpMode[j] = (*p_tile).cChModeHP[j];
                                    i = 0;
                                    while i < (*p_sc_enc).WMISCP.cChannel {
                                        (*p_tmp).hpIndex[j][i] =
                                            (*(*p_tile).pQuantizerHP[i].add(j)).iIndex;
                                        i += 1;
                                    }
                                    j += 1;
                                }
                            }
                        }
                    }
                    if (*p_param).uAlphaMode > 0 {
                        p_tile = (*(*p_sc_dec).m_pNextSC).pTile.add((*p_sc_dec).cTileColumn);
                        (*p_tmp).dcIndex[i_alpha_pos] = (*(*p_tile).pQuantizerDC[0]).iIndex;
                        if (*p_sc_enc).WMISCP.sbSubband != SB_DC_ONLY {
                            (*p_tmp).bUseDCAlpha = (*p_tile).bUseDC;
                            (*p_tmp).lpNumAlpha = (*p_tile).cNumQPLP;
                            if (*p_tmp).bUseDCAlpha == FALSE {
                                let mut j = 0usize;
                                while j < (*p_tmp).lpNumAlpha as usize {
                                    (*p_tmp).lpIndex[j][i_alpha_pos] =
                                        (*(*p_tile).pQuantizerLP[0].add(j)).iIndex;
                                    j += 1;
                                }
                            }
                            if (*p_sc_enc).WMISCP.sbSubband != SB_NO_HIGHPASS {
                                (*p_tmp).bUseLPAlpha = (*p_tile).bUseLP;
                                (*p_tmp).hpNumAlpha = (*p_tile).cNumQPHP;
                                if (*p_tmp).bUseLPAlpha == FALSE {
                                    let mut j = 0usize;
                                    while j < (*p_tmp).hpNumAlpha as usize {
                                        (*p_tmp).hpIndex[j][i_alpha_pos] =
                                            (*(*p_tile).pQuantizerHP[0].add(j)).iIndex;
                                        j += 1;
                                    }
                                }
                            }
                        }
                    }
                }

                if o_o == O_NONE {
                    (*p_sc_enc).cColumn = (*p_sc_dec).cColumn - mb_left + 1;
                    (*p_sc_enc).cRow = (*p_sc_dec).cRow + 1 - mb_top;
                    (*p_sc_enc).MBInfo = (*p_sc_dec).MBInfo.clone();
                    get_tile_pos(p_sc_enc, c_column as usize, c_row as usize);
                    if (*p_sc_enc).m_bCtxLeft != 0 && (*p_sc_enc).m_bCtxTop != 0 {
                        transcode_tile_header(p_sc_enc, p_tile_qp_info);
                    }
                    if encode_mb(p_sc_enc, c_column, c_row) != ICERR_OK {
                        return ICERR_ERROR;
                    }
                    if (*p_param).uAlphaMode > 0 {
                        (*(*p_sc_enc).m_pNextSC).cColumn = (*p_sc_dec).cColumn - mb_left + 1;
                        (*(*p_sc_enc).m_pNextSC).cRow = (*p_sc_dec).cRow + 1 - mb_top;
                        get_tile_pos((*p_sc_enc).m_pNextSC, c_column as usize, c_row as usize);
                        (*(*p_sc_enc).m_pNextSC).MBInfo = (*(*p_sc_dec).m_pNextSC).MBInfo.clone();
                        if encode_mb((*p_sc_enc).m_pNextSC, c_column, c_row) != ICERR_OK {
                            return ICERR_ERROR;
                        }
                    }
                } else {
                    let c_off = if o_o < O_RCW {
                        c_row as usize * mb_width + c_column as usize
                    } else {
                        c_row as usize + mb_height * c_column as usize
                    };
                    *p_mb_info.add(c_off) = (*p_sc_dec).MBInfo.clone();
                    std::ptr::copy_nonoverlapping(
                        p_mb_buf,
                        p_frame_buf.add(c_off * c_unit),
                        c_unit,
                    );
                    if (*p_param).uAlphaMode > 0 {
                        *p_mb_info_alpha.add(c_off) = (*(*p_sc_dec).m_pNextSC).MBInfo.clone();
                        std::ptr::copy_nonoverlapping(
                            mb_buf_alpha.as_ptr(),
                            p_frame_buf_alpha.add(c_off * 256),
                            256,
                        );
                    }
                }
            }
            (*p_sc_dec).cColumn += 1;
        }
        advance_one_mb_row(p_sc_dec);
        if o_o == O_NONE {
            advance_one_mb_row(p_sc_enc);
        }
        (*p_sc_dec).cRow += 1;
    }

    if o_o != O_NONE {
        (*p_sc_enc).cRow = 1;
        while (*p_sc_enc).cRow <= (*p_sc_enc).cmbHeight {
            (*p_sc_enc).cColumn = 1;
            while (*p_sc_enc).cColumn <= (*p_sc_enc).cmbWidth {
                let c_off = ((*p_sc_enc).cRow - 1) * (*p_sc_enc).cmbWidth + (*p_sc_enc).cColumn - 1;
                i = 0;
                while i < if (*p_sc_enc).m_param.cfColorFormat == YUV_420
                    || (*p_sc_enc).m_param.cfColorFormat == YUV_422
                {
                    1
                } else {
                    (*p_sc_enc).m_param.cNumChannels
                } {
                    transform_dc_block(
                        (*p_mb_info.add(c_off)).iBlockDC[i].as_mut_ptr(),
                        (*p_sc_enc).MBInfo.iBlockDC[i].as_mut_ptr(),
                        o_o,
                    );
                    transform_ac_blocks(
                        p_frame_buf.add(c_off * c_unit + i * 256),
                        p_mb_buf.add(256 * i),
                        o_o,
                    );
                    i += 1;
                }
                if (*p_sc_enc).WMISCP.cfColorFormat == YUV_420 {
                    i = 0;
                    while i < 2 {
                        transform_dc_block420(
                            (*p_mb_info.add(c_off)).iBlockDC[i + 1].as_mut_ptr(),
                            (*p_sc_enc).MBInfo.iBlockDC[i + 1].as_mut_ptr(),
                            o_o,
                        );
                        transform_ac_blocks420(
                            p_frame_buf.add(c_off * c_unit + 256 + i * 64),
                            p_mb_buf.add(256 + i * 64),
                            o_o,
                        );
                        i += 1;
                    }
                } else if (*p_sc_enc).WMISCP.cfColorFormat == YUV_422 {
                    i = 0;
                    while i < 2 {
                        transform_dc_block422(
                            (*p_mb_info.add(c_off)).iBlockDC[i + 1].as_mut_ptr(),
                            (*p_sc_enc).MBInfo.iBlockDC[i + 1].as_mut_ptr(),
                            o_o,
                        );
                        transform_ac_blocks422(
                            p_frame_buf.add(c_off * c_unit + 256 + i * 128),
                            p_mb_buf.add(256 + i * 128),
                            o_o,
                        );
                        i += 1;
                    }
                }
                (*p_sc_enc).MBInfo.iQIndexLP = (*p_mb_info.add(c_off)).iQIndexLP;
                (*p_sc_enc).MBInfo.iQIndexHP = (*p_mb_info.add(c_off)).iQIndexHP;

                let c_row = (*p_sc_enc).cRow as Int - 1;
                let c_column = (*p_sc_enc).cColumn as Int - 1;
                get_tile_pos(p_sc_enc, c_column as usize, c_row as usize);
                if (*p_sc_enc).m_bCtxLeft != 0 && (*p_sc_enc).m_bCtxTop != 0 {
                    transcode_tile_header(
                        p_sc_enc,
                        p_tile_qp_info.add(
                            (*p_sc_enc).cTileRow
                                * ((*p_sc_enc).WMISCP.cNumOfSliceMinus1V as usize + 1)
                                + (*p_sc_enc).cTileColumn,
                        ),
                    );
                }
                if encode_mb(p_sc_enc, c_column, c_row) != ICERR_OK {
                    return ICERR_ERROR;
                }

                if (*p_param).uAlphaMode > 0 {
                    (*(*p_sc_enc).m_pNextSC).cColumn = (*p_sc_enc).cColumn;
                    (*(*p_sc_enc).m_pNextSC).cRow = (*p_sc_enc).cRow;
                    get_tile_pos((*p_sc_enc).m_pNextSC, c_column as usize, c_row as usize);
                    (*(*p_sc_enc).m_pNextSC).MBInfo = (*(*p_sc_dec).m_pNextSC).MBInfo.clone();
                    transform_dc_block(
                        (*p_mb_info_alpha.add(c_off)).iBlockDC[0].as_mut_ptr(),
                        (*(*p_sc_enc).m_pNextSC).MBInfo.iBlockDC[0].as_mut_ptr(),
                        o_o,
                    );
                    transform_ac_blocks(
                        p_frame_buf_alpha.add(c_off * 256),
                        mb_buf_alpha.as_mut_ptr(),
                        o_o,
                    );
                    (*(*p_sc_enc).m_pNextSC).MBInfo.iQIndexLP =
                        (*p_mb_info_alpha.add(c_off)).iQIndexLP;
                    (*(*p_sc_enc).m_pNextSC).MBInfo.iQIndexHP =
                        (*p_mb_info_alpha.add(c_off)).iQIndexHP;
                    if encode_mb((*p_sc_enc).m_pNextSC, c_column, c_row) != ICERR_OK {
                        return ICERR_ERROR;
                    }
                }
                (*p_sc_enc).cColumn += 1;
            }
            advance_one_mb_row(p_sc_enc);
            (*p_sc_enc).cRow += 1;
        }
    }

    libc::free(p_mb_buf.cast::<libc::c_void>());
    if o_o != O_NONE {
        libc::free(p_frame_buf.cast::<libc::c_void>());
        libc::free(p_mb_info.cast::<libc::c_void>());
        if (*p_param).uAlphaMode > 0 {
            libc::free(p_frame_buf_alpha.cast::<libc::c_void>());
            libc::free(p_mb_info_alpha.cast::<libc::c_void>());
        }
    }

    free_pred_info(p_sc_dec);
    free_tile_info(p_sc_dec);
    str_io_dec_term(p_sc_dec);
    free_coding_context_dec(p_sc_dec);
    if (*p_sc_dec).m_param.bAlphaChannel != 0 {
        libc::free((*p_sc_dec).m_pNextSC.cast::<libc::c_void>());
    }
    libc::free(p_sc_dec.cast::<libc::c_void>());
    libc::free(p_io_header_dec.cast::<libc::c_void>());

    if (*p_param).bIgnoreOverlap == FALSE {
        free_pred_info(p_sc_enc);
        free_tile_info(p_sc_enc);
        str_io_enc_term(p_sc_enc);
        libc::free(p_tile_qp_info.cast::<libc::c_void>());
        free_coding_context_enc(p_sc_enc);
    }
    libc::free(p_sc_enc.cast::<libc::c_void>());
    libc::free(p_io_header_enc.cast::<libc::c_void>());

    ICERR_OK
}
