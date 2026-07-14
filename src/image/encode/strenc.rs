// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::encode::encode::{
    allocate_coding_context_enc, free_coding_context_enc, reset_coding_context_enc,
};
use crate::image::encode::segenc::{
    encode_macroblock_dc, encode_macroblock_highpass, encode_macroblock_lowpass,
};
use crate::image::encode::str_fwd_transform::transform_macroblock;
use crate::image::encode::str_pred_quant_enc::quantize_macroblock;
use crate::image::encode::strenc_x86::str_enc_opt;
use crate::image::sys::common::CBLK_CHROMAS;
use crate::image::sys::perf_timer_ansi::{
    perf_timer_copy_start_time, perf_timer_delete, perf_timer_new, perf_timer_start,
    perf_timer_stop,
};
use crate::image::sys::str_pred_quant::{
    allocate_pred_info, free_pred_info, QPFRACBITS, SHIFTZERO,
};
use crate::image::sys::strcodec::PACKETLENGTH;
use crate::image::sys::strcodec::{
    advance_mr_ptr, advance_one_mb_row, allocate_bit_io_info, allocate_quantizer,
    allocate_tile_info, attach_is_write, check_image_buffer, create_ws_file, create_ws_list,
    detach_is_write, dquant_bits, fill_to_byte, format_quantizer, free_quantizer, free_tile_info,
    get_size_write, get_tile_pos, idx_cc, idx_cc_420, init_mr_ptr, output_perf_timer_report,
    put_bit16, put_bit32, set_bit_io_pointers, set_uniform_quantizer, swap_mr_ptr, tagBitIOInfo,
    tagCWMIQuantizer, use_dc_quantizer, use_lp_quantizer, write_is, CWMImageStrCodec,
    ImageDataProc, MAX_CHANNELS,
};
use crate::image::sys::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMImageBufferInfo, tagCWMImageInfo, WMPStream, BD_LONG, BD_MAX,
    FREQUENCY, OL_TWO, SB_ALL, SB_DC_ONLY, SB_ISOLATED, SB_MAX, SB_NO_HIGHPASS, SPATIAL,
};
use crate::jxrgluelib::jxrglue::{
    BD_1alt, BD_1, BD_10, BD_16, BD_16F, BD_16S, BD_32, BD_32F, BD_32S, BD_5, BD_565, BD_8, CF_RGB,
    CF_RGBE, CMYK, NCOMPONENT, YUV_420, YUV_422, YUV_444, Y_ONLY,
};
use crate::{
    Bool, CccOpaque, CccTodo, Int, PixelI, FALSE, I16, I32, ICERR_ERROR, ICERR_OK, TRUE, U16, U32,
    U8,
};

pub const LOG_MAX_TILES: U32 = 12;
pub const MAX_TILES: U32 = 1 << LOG_MAX_TILES;
pub const MINIMUM_PACKET_LENGTH: usize = 4;
pub const MAX_MEMORY_SIZE_IN_WORDS: usize = 64 << 20;
pub const CODEC_VERSION: U32 = 1;
pub const CODEC_SUBVERSION_NEWSCALING_SOFT_TILES: U32 = 1;
pub const CODEC_SUBVERSION_NEWSCALING_HARD_TILES: U32 = 9;
pub const G_GDI_SIGNATURE: [U8; 8] = *b"WMPHOTO\0";

/// Original union: `uif` at `original/jxrlib/image/encode/strenc.c:352`.
#[derive(Debug, Clone, Default)]
pub struct uif {
    pub i: CccOpaque,
    pub f: CccOpaque,
}

/// Original function: `writeQuantizer` at `original/jxrlib/image/encode/strenc.c:59`.
pub unsafe fn write_quantizer(
    pQuantizer: *mut *mut tagCWMIQuantizer,
    pIO: *mut tagBitIOInfo,
    mut cChMode: U8,
    cChannel: usize,
    iPos: usize,
) {
    if cChMode > 2 {
        cChMode = 2;
    }

    if cChannel > 1 {
        put_bit16(pIO, cChMode as U32, 2);
    } else {
        cChMode = 0;
    }

    put_bit16(pIO, (*(*pQuantizer.add(0)).add(iPos)).iIndex as U32, 8);

    if cChMode == 1 {
        put_bit16(pIO, (*(*pQuantizer.add(1)).add(iPos)).iIndex as U32, 8);
    } else if cChMode > 0 {
        let mut i = 1usize;
        while i < cChannel {
            put_bit16(pIO, (*(*pQuantizer.add(i)).add(iPos)).iIndex as U32, 8);
            i += 1;
        }
    }
}

/// Original function: `writePacketHeader` at `original/jxrlib/image/encode/strenc.c:84`.
pub unsafe fn write_packet_header(p_io: *mut tagBitIOInfo, pt_packet_type: U8, p_id: U8) {
    put_bit16(p_io, 0, 8);
    put_bit16(p_io, 0, 8);
    put_bit16(p_io, 1, 8);
    put_bit16(p_io, ((p_id << 3) + (pt_packet_type & 7)) as U32, 8);
}

/// Original function: `writeTileHeaderDC` at `original/jxrlib/image/encode/strenc.c:92`.
pub unsafe fn write_tile_header_dc(
    mut p_sc: *mut CWMImageStrCodec,
    p_io: *mut tagBitIOInfo,
) -> Int {
    let mut j = if (*p_sc).m_pNextSC.is_null() { 1 } else { 2 };

    while j > 0 {
        if ((*p_sc).m_param.uQPMode & 1) != 0 {
            let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);

            (*p_tile).cChModeDC = (libc::rand() & 3) as U8;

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

            let mut i = 0;
            while i < (*p_sc).m_param.cNumChannels {
                (*(*p_tile).pQuantizerDC[i]).iIndex = ((libc::rand() & 0x2f) + 1) as U8;
                i += 1;
            }

            format_quantizer(
                (*p_tile).pQuantizerDC.as_mut_ptr(),
                (*p_tile).cChModeDC,
                (*p_sc).m_param.cNumChannels,
                0,
                TRUE,
                (*p_sc).m_param.bScaledArith,
            );

            let mut i = 0;
            while i < (*p_sc).m_param.cNumChannels {
                (*(*p_tile).pQuantizerDC[i]).iOffset = (*(*p_tile).pQuantizerDC[i]).iQP >> 1;
                i += 1;
            }

            write_quantizer(
                (*p_tile).pQuantizerDC.as_mut_ptr(),
                p_io,
                (*p_tile).cChModeDC,
                (*p_sc).m_param.cNumChannels,
                0,
            );
        }

        p_sc = (*p_sc).m_pNextSC;
        j -= 1;
    }

    ICERR_OK
}

/// Original function: `writeTileHeaderLP` at `original/jxrlib/image/encode/strenc.c:125`.
pub unsafe fn write_tile_header_lp(
    mut p_sc: *mut CWMImageStrCodec,
    p_io: *mut tagBitIOInfo,
) -> Int {
    let mut k = if (*p_sc).m_pNextSC.is_null() { 1 } else { 2 };

    while k > 0 {
        if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY && ((*p_sc).m_param.uQPMode & 2) != 0 {
            let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);

            (*p_tile).bUseDC = if (libc::rand() & 1) == 0 { TRUE } else { FALSE };
            put_bit16(p_io, if (*p_tile).bUseDC == TRUE { 1 } else { 0 }, 1);
            (*p_tile).cBitsLP = 0;
            (*p_tile).cNumQPLP = if (*p_tile).bUseDC == TRUE {
                1
            } else {
                ((libc::rand() & 0xf) + 1) as U8
            };

            if (*p_sc).cTileRow > 0 {
                free_quantizer((*p_tile).pQuantizerLP.as_mut_ptr());
            }

            if allocate_quantizer(
                (*p_tile).pQuantizerLP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                (*p_tile).cNumQPLP as usize,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }

            if (*p_tile).bUseDC == TRUE {
                use_dc_quantizer(p_sc, (*p_sc).cTileColumn);
            } else {
                put_bit16(p_io, ((*p_tile).cNumQPLP - 1) as U32, 4);

                (*p_tile).cBitsLP = dquant_bits((*p_tile).cNumQPLP);

                let mut i = 0;
                while i < (*p_tile).cNumQPLP {
                    (*p_tile).cChModeLP[i as usize] = (libc::rand() & 3) as U8;

                    let mut j = 0;
                    while j < (*p_sc).m_param.cNumChannels {
                        (*(*p_tile).pQuantizerLP[j].add(i as usize)).iIndex =
                            ((libc::rand() & 0xfe) + 1) as U8;
                        j += 1;
                    }
                    format_quantizer(
                        (*p_tile).pQuantizerLP.as_mut_ptr(),
                        (*p_tile).cChModeLP[i as usize],
                        (*p_sc).m_param.cNumChannels,
                        i as usize,
                        TRUE,
                        (*p_sc).m_param.bScaledArith,
                    );
                    write_quantizer(
                        (*p_tile).pQuantizerLP.as_mut_ptr(),
                        p_io,
                        (*p_tile).cChModeLP[i as usize],
                        (*p_sc).m_param.cNumChannels,
                        i as usize,
                    );
                    i += 1;
                }
            }
        }
        p_sc = (*p_sc).m_pNextSC;
        k -= 1;
    }

    ICERR_OK
}

/// Original function: `writeTileHeaderHP` at `original/jxrlib/image/encode/strenc.c:169`.
pub unsafe fn write_tile_header_hp(
    mut p_sc: *mut CWMImageStrCodec,
    p_io: *mut tagBitIOInfo,
) -> Int {
    let mut k = if (*p_sc).m_pNextSC.is_null() { 1 } else { 2 };

    while k > 0 {
        if (*p_sc).WMISCP.sbSubband != SB_DC_ONLY
            && (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS
            && ((*p_sc).m_param.uQPMode & 4) != 0
        {
            let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);

            (*p_tile).bUseLP = if (libc::rand() & 1) == 0 { TRUE } else { FALSE };
            put_bit16(p_io, if (*p_tile).bUseLP == TRUE { 1 } else { 0 }, 1);
            (*p_tile).cBitsHP = 0;

            (*p_tile).cNumQPHP = if (*p_tile).bUseLP == TRUE {
                (*p_tile).cNumQPLP
            } else {
                ((libc::rand() & 0xf) + 1) as U8
            };

            if (*p_sc).cTileRow > 0 {
                free_quantizer((*p_tile).pQuantizerHP.as_mut_ptr());
            }

            if allocate_quantizer(
                (*p_tile).pQuantizerHP.as_mut_ptr(),
                (*p_sc).m_param.cNumChannels,
                (*p_tile).cNumQPHP as usize,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }

            if (*p_tile).bUseLP == TRUE {
                use_lp_quantizer(p_sc, (*p_tile).cNumQPHP as usize, (*p_sc).cTileColumn);
            } else {
                put_bit16(p_io, ((*p_tile).cNumQPHP - 1) as U32, 4);
                (*p_tile).cBitsHP = dquant_bits((*p_tile).cNumQPHP);

                let mut i = 0;
                while i < (*p_tile).cNumQPHP {
                    (*p_tile).cChModeHP[i as usize] = (libc::rand() & 3) as U8;

                    let mut j = 0;
                    while j < (*p_sc).m_param.cNumChannels {
                        (*(*p_tile).pQuantizerHP[j].add(i as usize)).iIndex =
                            ((libc::rand() & 0xfe) + 1) as U8;
                        j += 1;
                    }
                    format_quantizer(
                        (*p_tile).pQuantizerHP.as_mut_ptr(),
                        (*p_tile).cChModeHP[i as usize],
                        (*p_sc).m_param.cNumChannels,
                        i as usize,
                        FALSE,
                        (*p_sc).m_param.bScaledArith,
                    );
                    write_quantizer(
                        (*p_tile).pQuantizerHP.as_mut_ptr(),
                        p_io,
                        (*p_tile).cChModeHP[i as usize],
                        (*p_sc).m_param.cNumChannels,
                        i as usize,
                    );
                    i += 1;
                }
            }
        }
        p_sc = (*p_sc).m_pNextSC;
        k -= 1;
    }

    ICERR_OK
}

/// Original function: `encodeMB` at `original/jxrlib/image/encode/strenc.c:212`.
pub unsafe fn encode_mb(pSC: *mut CWMImageStrCodec, iMBX: Int, iMBY: Int) -> Int {
    let p_context = (*pSC).m_pCodingContext.add((*pSC).cTileColumn);

    if (*pSC).m_bCtxLeft != 0
        && (*pSC).m_bCtxTop != 0
        && (*pSC).m_bSecondary == FALSE
        && (*pSC).m_param.bTranscode == FALSE
    {
        let p_id = (((*pSC)
            .cTileRow
            .wrapping_mul((*pSC).WMISCP.cNumOfSliceMinus1V as usize + 1)
            .wrapping_add((*pSC).cTileColumn))
            & 0x1f) as U8;

        if (*pSC).WMISCP.bfBitstreamFormat == SPATIAL {
            write_packet_header((*p_context).m_pIODC, 0, p_id);
            if (*pSC).m_param.bTrimFlexbitsFlag != 0 {
                put_bit16((*p_context).m_pIODC, (*p_context).m_iTrimFlexBits as U32, 4);
            }
            write_tile_header_dc(pSC, (*p_context).m_pIODC);
            write_tile_header_lp(pSC, (*p_context).m_pIODC);
            write_tile_header_hp(pSC, (*p_context).m_pIODC);
        } else {
            write_packet_header((*p_context).m_pIODC, 1, p_id);
            write_tile_header_dc(pSC, (*p_context).m_pIODC);
            if (*pSC).cSB > 1 {
                write_packet_header((*p_context).m_pIOLP, 2, p_id);
                write_tile_header_lp(pSC, (*p_context).m_pIOLP);
            }
            if (*pSC).cSB > 2 {
                write_packet_header((*p_context).m_pIOAC, 3, p_id);
                write_tile_header_hp(pSC, (*p_context).m_pIOAC);
            }
            if (*pSC).cSB > 3 {
                write_packet_header((*p_context).m_pIOFL, 4, p_id);
                if (*pSC).m_param.bTrimFlexbitsFlag != 0 {
                    put_bit16((*p_context).m_pIOFL, (*p_context).m_iTrimFlexBits as U32, 4);
                }
            }
        }
    }

    if encode_macroblock_dc(pSC, p_context, iMBX, iMBY) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*pSC).WMISCP.sbSubband != SB_DC_ONLY {
        if encode_macroblock_lowpass(pSC, p_context, iMBX, iMBY) != ICERR_OK {
            return ICERR_ERROR;
        }
    }

    if (*pSC).WMISCP.sbSubband != SB_DC_ONLY && (*pSC).WMISCP.sbSubband != SB_NO_HIGHPASS {
        if encode_macroblock_highpass(pSC, p_context, iMBX, iMBY) != ICERR_OK {
            return ICERR_ERROR;
        }
    }

    if iMBX + 1 == (*pSC).cmbWidth as Int
        && (iMBY + 1 == (*pSC).cmbHeight as Int
            || ((*pSC).cTileRow < (*pSC).WMISCP.cNumOfSliceMinus1H as usize
                && iMBY == (*pSC).WMISCP.uiTileY[(*pSC).cTileRow + 1] as Int - 1))
    {
        if (*pSC).m_pNextSC.is_null() || (*pSC).m_bSecondary != 0 {
            let mut k: usize = 0;
            while k < (*pSC).cNumBitIO {
                let p_io = *(*pSC).m_ppBitIO.add(k);
                fill_to_byte(p_io);
                let mut l: usize = 0;
                let p_ws = *(*pSC).ppWStream.add(k);
                ((*p_ws).GetPos.unwrap_unchecked())(p_ws, std::ptr::addr_of_mut!(l));
                *(*pSC).pIndexTable.add(
                    (*pSC)
                        .cNumBitIO
                        .wrapping_mul((*pSC).cTileRow)
                        .wrapping_add(k),
                ) = l.wrapping_add(get_size_write(p_io) as usize);
                k += 1;
            }
        }

        if iMBY + 1 != (*pSC).cmbHeight as Int {
            let mut k: U32 = 0;
            while k <= (*pSC).WMISCP.cNumOfSliceMinus1V {
                reset_coding_context_enc((*pSC).m_pCodingContext.add(k as usize));
                k = k.wrapping_add(1);
            }
        }
    }

    ICERR_OK
}

/// Original function: `processMacroblock` at `original/jxrlib/image/encode/strenc.c:284`.
pub unsafe fn process_macroblock(mut pSC: *mut CWMImageStrCodec) -> Int {
    let top_or_left = (*pSC).cColumn == 0 || (*pSC).cRow == 0;
    let mut result = ICERR_OK;
    let jend = (!(*pSC).m_pNextSC.is_null()) as usize;

    let mut j = 0;
    while j <= jend {
        transform_macroblock(pSC);
        if !top_or_left {
            get_tile_pos(pSC, (*pSC).cColumn - 1, (*pSC).cRow - 1);
            if jend != 0 {
                (*(*pSC).m_pNextSC).cTileRow = (*pSC).cTileRow;
                (*(*pSC).m_pNextSC).cTileColumn = (*pSC).cTileColumn;
            }
            result = encode_mb(pSC, ((*pSC).cColumn - 1) as Int, ((*pSC).cRow - 1) as Int);
            if result != ICERR_OK {
                return result;
            }
        }

        if jend != 0 {
            (*(*pSC).m_pNextSC).cRow = (*pSC).cRow;
            (*(*pSC).m_pNextSC).cColumn = (*pSC).cColumn;
            pSC = (*pSC).m_pNextSC;
        }
        j += 1;
    }

    ICERR_OK
}

/// Original function: `forwardRGBE` at `original/jxrlib/image/encode/strenc.c:315`.
pub unsafe fn forward_rgbe(mut rgb: PixelI, mut e: PixelI) -> PixelI {
    let i_result;
    let mut i_append = 1;

    if e == 0 {
        return 0;
    }

    e -= 1;
    while (rgb & 0x80) == 0 && e > 0 {
        rgb = (rgb << 1) + i_append;
        i_append = 0;
        e -= 1;
    }

    if e == 0 {
        i_result = rgb;
    } else {
        e += 1;
        i_result = (rgb & 0x7f) + (e << 7);
    }

    i_result
}

/// Original function: `float2pixel` at `original/jxrlib/image/encode/strenc.c:350`.
pub unsafe fn float2pixel(f: libc::c_float, c: libc::c_char, lm: libc::c_uchar) -> PixelI {
    let h;

    if f == 0.0 {
        h = 0;
    } else {
        let x_i = f.to_bits() as I32;

        let e = (x_i >> 23) & 0x000000ff;
        let mut m = (x_i & 0x007fffff) | 0x800000;
        let mut e = e;
        if e == 0 {
            m ^= 0x800000;
            e += 1;
        }

        let mut e1 = e - 127 + c as PixelI;
        if e1 <= 1 {
            if e1 < 1 {
                m >>= (1 - e1) as u32;
            }
            e1 = 1;
            if (m & 0x800000) == 0 {
                e1 = 0;
            }
        }
        m &= 0x007fffff;

        let mut h_local = (e1 << lm) + ((m + (1 << (23 - lm - 1))) >> (23 - lm));
        let s = x_i >> 31;
        h_local = (h_local ^ s).wrapping_sub(s);
        h = h_local;
    }

    h
}

/// Original function: `forwardHalf` at `original/jxrlib/image/encode/strenc.c:400`.
pub unsafe fn forward_half(mut h_half: PixelI) -> PixelI {
    let s = h_half >> 31;
    h_half = ((h_half & 0x7fff) ^ s).wrapping_sub(s);
    h_half
}

/// Original function: `StrIOEncInit` at `original/jxrlib/image/encode/strenc.c:421`.
pub unsafe fn str_io_enc_init(pSC: *mut CWMImageStrCodec) -> Int {
    (*pSC).m_param.bIndexTable = !((*pSC).WMISCP.bfBitstreamFormat == SPATIAL
        && (*pSC)
            .WMISCP
            .cNumOfSliceMinus1H
            .wrapping_add((*pSC).WMISCP.cNumOfSliceMinus1V)
            == 0) as i32;
    if allocate_bit_io_info(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }

    attach_is_write((*pSC).pIOHeader, (*pSC).WMISCP.pWStream);

    if (*pSC).cNumBitIO > 0 {
        (*pSC).ppWStream = libc::malloc(
            (*pSC)
                .cNumBitIO
                .wrapping_mul(std::mem::size_of::<*mut WMPStream>()),
        )
        .cast::<*mut WMPStream>();
        if (*pSC).ppWStream.is_null() {
            return ICERR_ERROR;
        }
        std::ptr::write_bytes((*pSC).ppWStream, 0, (*pSC).cNumBitIO);

        let use_temp_files = (*pSC)
            .cmbHeight
            .wrapping_mul((*pSC).cmbWidth)
            .wrapping_mul((*pSC).WMISCP.cChannel)
            >= MAX_MEMORY_SIZE_IN_WORDS;
        if use_temp_files {
            (*pSC).ppTempFile = libc::malloc(
                (*pSC)
                    .cNumBitIO
                    .wrapping_mul(std::mem::size_of::<*mut libc::c_char>()),
            )
            .cast::<*mut libc::c_char>();
            if (*pSC).ppTempFile.is_null() {
                return ICERR_ERROR;
            }
            std::ptr::write_bytes((*pSC).ppTempFile, 0, (*pSC).cNumBitIO);
        }

        let mut i = 0usize;
        while i < (*pSC).cNumBitIO {
            if use_temp_files {
                *(*pSC).ppTempFile.add(i) =
                    libc::malloc(libc::FILENAME_MAX as usize).cast::<libc::c_char>();
                if (*(*pSC).ppTempFile.add(i)).is_null() {
                    return ICERR_ERROR;
                }

                let p_filename = libc::tmpnam(std::ptr::null_mut());
                if p_filename.is_null() {
                    return ICERR_ERROR;
                }
                libc::strcpy(*(*pSC).ppTempFile.add(i), p_filename);

                if create_ws_file(
                    (*pSC).ppWStream.add(i),
                    p_filename,
                    c"w+b".as_ptr().cast::<libc::c_char>(),
                ) != ICERR_OK
                {
                    return ICERR_ERROR;
                }
            } else if create_ws_list((*pSC).ppWStream.add(i)) != ICERR_OK {
                return ICERR_ERROR;
            }
            attach_is_write(*(*pSC).m_ppBitIO.add(i), *(*pSC).ppWStream.add(i));
            i += 1;
        }
    }

    ICERR_OK
}

/// Original function: `PutVLWordEsc` at `original/jxrlib/image/encode/strenc.c:506`.
pub unsafe fn put_vlword_esc(pIO: *mut tagBitIOInfo, iEscape: Int, s: usize) {
    if iEscape != 0 {
        debug_assert!(iEscape <= 0xff && iEscape > 0xfc);
        put_bit16(pIO, iEscape as _, 8);
    } else if s < 0xfb00 {
        put_bit16(pIO, s as U32, 16);
    } else {
        let mut t = s >> 16;
        if (t >> 16) == 0 {
            put_bit16(pIO, 0xfb, 8);
        } else {
            t >>= 16;
            put_bit16(pIO, 0xfc, 8);
            put_bit16(pIO, ((t >> 16) & 0xffff) as U32, 16);
            put_bit16(pIO, (t & 0xffff) as U32, 16);
        }
        put_bit16(pIO, (t & 0xffff) as U32, 16);
        put_bit16(pIO, (s & 0xffff) as U32, 16);
    }
}

/// Original function: `writeIndexTableNull` at `original/jxrlib/image/encode/strenc.c:534`.
pub unsafe fn write_index_table_null(p_sc: *mut CWMImageStrCodec) -> Int {
    if (*p_sc).cNumBitIO == 0 {
        let p_io = (*p_sc).pIOHeader;
        fill_to_byte(p_io);

        put_vlword_esc(p_io, 0, 4);
        put_bit16(p_io, 111, 8);
        put_bit16(p_io, 255, 8);
        put_bit16(p_io, 1, 16);
    }

    ICERR_OK
}

/// Original function: `writeIndexTable` at `original/jxrlib/image/encode/strenc.c:553`.
pub unsafe fn write_index_table(p_sc: *mut CWMImageStrCodec) -> Int {
    if (*p_sc).cNumBitIO > 0 {
        let p_io = (*p_sc).pIOHeader;
        let p_table = (*p_sc).pIndexTable;
        let mut i_size = [0usize; 4];
        let i_entry =
            ((*p_sc).cNumBitIO).wrapping_mul((*p_sc).WMISCP.cNumOfSliceMinus1H as usize + 1);

        put_bit16(p_io, 1, 16);

        let mut i = (*p_sc).WMISCP.cNumOfSliceMinus1H as i32;
        while i >= 0 && (*p_sc).bTileExtraction == FALSE {
            let mut k = 0usize;
            while k < (*p_sc).cNumBitIO {
                let loop_count = if (*p_sc).WMISCP.bfBitstreamFormat == FREQUENCY
                    && (*p_sc).WMISCP.bProgressiveMode != 0
                {
                    (*p_sc).cSB as usize
                } else {
                    1
                };
                let mut l = 0usize;
                while l < loop_count {
                    if i > 0 {
                        *p_table.add((*p_sc).cNumBitIO * i as usize + k) = (*p_table
                            .add((*p_sc).cNumBitIO * i as usize + k))
                        .wrapping_sub(*p_table.add((*p_sc).cNumBitIO * (i as usize - 1) + k));
                    }
                    i_size[l] =
                        i_size[l].wrapping_add(*p_table.add((*p_sc).cNumBitIO * i as usize + k));
                    l += 1;
                    k += 1;
                }
            }
            i -= 1;
        }

        i_size[3] = i_size[2].wrapping_add(i_size[1]).wrapping_add(i_size[0]);
        i_size[2] = i_size[1].wrapping_add(i_size[0]);
        i_size[1] = i_size[0];
        i_size[0] = 0;

        let mut i = 0usize;
        while i < i_entry {
            let loop_count = if (*p_sc).WMISCP.bfBitstreamFormat == FREQUENCY
                && (*p_sc).WMISCP.bProgressiveMode != 0
            {
                (*p_sc).cSB as usize
            } else {
                1
            };
            let mut l = 0usize;
            while l < loop_count {
                let _ = write_is(p_sc, p_io);
                let packet_len = *p_table.add(i);
                put_vlword_esc(
                    p_io,
                    if packet_len <= MINIMUM_PACKET_LENGTH {
                        0xff
                    } else {
                        0
                    },
                    i_size[l],
                );
                i_size[l] = i_size[l].wrapping_add(if packet_len <= MINIMUM_PACKET_LENGTH {
                    0
                } else {
                    packet_len
                });
                l += 1;
                i += 1;
            }
        }

        let _ = write_is(p_sc, p_io);
        put_vlword_esc(p_io, 0xff, 0);
        fill_to_byte(p_io);
    }

    ICERR_OK
}

/// Original function: `copyTo` at `original/jxrlib/image/encode/strenc.c:596`.
pub unsafe fn copy_to(pSrc: *mut WMPStream, pDst: *mut WMPStream, mut iBytes: usize) -> Int {
    let mut pData = [0i8; PACKETLENGTH];

    if iBytes <= MINIMUM_PACKET_LENGTH {
        ((*pSrc).Read.unwrap_unchecked())(pSrc, pData.as_mut_ptr().cast::<libc::c_void>(), iBytes);
        return ICERR_OK;
    }

    while iBytes > PACKETLENGTH {
        ((*pSrc).Read.unwrap_unchecked())(
            pSrc,
            pData.as_mut_ptr().cast::<libc::c_void>(),
            PACKETLENGTH,
        );
        ((*pDst).Write.unwrap_unchecked())(
            pDst,
            pData.as_ptr().cast::<libc::c_void>(),
            PACKETLENGTH,
        );
        iBytes -= PACKETLENGTH;
    }
    ((*pSrc).Read.unwrap_unchecked())(pSrc, pData.as_mut_ptr().cast::<libc::c_void>(), iBytes);
    ((*pDst).Write.unwrap_unchecked())(pDst, pData.as_ptr().cast::<libc::c_void>(), iBytes);

    ICERR_OK
}

/// Original function: `StrIOEncTerm` at `original/jxrlib/image/encode/strenc.c:616`.
pub unsafe fn str_io_enc_term(pSC: *mut CWMImageStrCodec) -> Int {
    let pIO = (*pSC).pIOHeader;

    fill_to_byte(pIO);

    if (*pSC).WMISCP.bVerbose != 0 {
        let mut i: U32;
        let mut j: U32;

        libc::printf(
            c"\n%d horizontal tiles:\n".as_ptr(),
            (*pSC).WMISCP.cNumOfSliceMinus1H + 1,
        );
        i = 0;
        while i <= (*pSC).WMISCP.cNumOfSliceMinus1H {
            libc::printf(
                c"    offset of tile %d in MBs: %d\n".as_ptr(),
                i,
                (*pSC).WMISCP.uiTileY[i as usize],
            );
            i += 1;
        }

        libc::printf(
            c"\n%d vertical tiles:\n".as_ptr(),
            (*pSC).WMISCP.cNumOfSliceMinus1V + 1,
        );
        i = 0;
        while i <= (*pSC).WMISCP.cNumOfSliceMinus1V {
            libc::printf(
                c"    offset of tile %d in MBs: %d\n".as_ptr(),
                i,
                (*pSC).WMISCP.uiTileX[i as usize],
            );
            i += 1;
        }

        if (*pSC).WMISCP.bfBitstreamFormat == SPATIAL {
            libc::printf(c"\nSpatial order bitstream\n".as_ptr());
        } else {
            libc::printf(c"\nFrequency order bitstream\n".as_ptr());
        }

        if (*pSC).m_param.bIndexTable == 0 {
            libc::printf(c"\nstreaming mode, no index table.\n".as_ptr());
        } else if (*pSC).WMISCP.bfBitstreamFormat == SPATIAL {
            j = 0;
            while j <= (*pSC).WMISCP.cNumOfSliceMinus1H {
                i = 0;
                while i <= (*pSC).WMISCP.cNumOfSliceMinus1V {
                    libc::printf(
                        c"bitstream size for tile (%d, %d): %d.\n".as_ptr(),
                        j,
                        i,
                        *(*pSC).pIndexTable.add(
                            j as usize * ((*pSC).WMISCP.cNumOfSliceMinus1V as usize + 1)
                                + i as usize,
                        ) as Int,
                    );
                    i += 1;
                }
                j += 1;
            }
        } else {
            j = 0;
            while j <= (*pSC).WMISCP.cNumOfSliceMinus1H {
                i = 0;
                while i <= (*pSC).WMISCP.cNumOfSliceMinus1V {
                    let p = (*pSC).pIndexTable.add(
                        (j as usize * ((*pSC).WMISCP.cNumOfSliceMinus1V as usize + 1) + i as usize)
                            * 4,
                    );
                    libc::printf(
                        c"bitstream size of (DC, LP, AC, FL) for tile (%d, %d): %d %d %d %d.\n"
                            .as_ptr(),
                        j,
                        i,
                        *p.add(0) as Int,
                        *p.add(1) as Int,
                        *p.add(2) as Int,
                        *p.add(3) as Int,
                    );
                    i += 1;
                }
                j += 1;
            }
        }
    }

    write_index_table(pSC);

    detach_is_write(pSC, pIO);

    if (*pSC).cNumBitIO > 0 {
        let mut i: usize;
        let mut j: usize;
        let mut k: usize;
        let mut l: usize;
        let pDst = (*pSC).WMISCP.pWStream;
        let pTable = (*pSC).pIndexTable;

        i = 0;
        while i < (*pSC).cNumBitIO {
            detach_is_write(pSC, *(*pSC).m_ppBitIO.add(i));
            i += 1;
        }

        i = 0;
        while i < (*pSC).cNumBitIO {
            ((*(*(*pSC).ppWStream.add(i))).SetPos.unwrap_unchecked())(*(*pSC).ppWStream.add(i), 0);
            i += 1;
        }

        l = 0;
        while l < if (*pSC).WMISCP.bfBitstreamFormat == FREQUENCY
            && (*pSC).WMISCP.bProgressiveMode != 0
        {
            (*pSC).cSB as usize
        } else {
            1
        } {
            i = 0;
            k = l;
            while i <= (*pSC).WMISCP.cNumOfSliceMinus1H as usize {
                j = 0;
                while j <= (*pSC).WMISCP.cNumOfSliceMinus1V as usize {
                    if (*pSC).WMISCP.bfBitstreamFormat == SPATIAL {
                        copy_to(*(*pSC).ppWStream.add(j), pDst, *pTable.add(k));
                        k += 1;
                    } else if (*pSC).WMISCP.bProgressiveMode == 0 {
                        copy_to(
                            *(*pSC).ppWStream.add(j * (*pSC).cSB as usize + 0),
                            pDst,
                            *pTable.add(k),
                        );
                        k += 1;
                        if (*pSC).cSB > 1 {
                            copy_to(
                                *(*pSC).ppWStream.add(j * (*pSC).cSB as usize + 1),
                                pDst,
                                *pTable.add(k),
                            );
                            k += 1;
                        }
                        if (*pSC).cSB > 2 {
                            copy_to(
                                *(*pSC).ppWStream.add(j * (*pSC).cSB as usize + 2),
                                pDst,
                                *pTable.add(k),
                            );
                            k += 1;
                        }
                        if (*pSC).cSB > 3 {
                            copy_to(
                                *(*pSC).ppWStream.add(j * (*pSC).cSB as usize + 3),
                                pDst,
                                *pTable.add(k),
                            );
                            k += 1;
                        }
                    } else {
                        copy_to(
                            *(*pSC).ppWStream.add(j * (*pSC).cSB as usize + l),
                            pDst,
                            *pTable.add(k),
                        );
                        k += (*pSC).cSB as usize;
                    }
                    j += 1;
                }
                i += 1;
            }
            l += 1;
        }

        if (*pSC)
            .cmbHeight
            .wrapping_mul((*pSC).cmbWidth)
            .wrapping_mul((*pSC).WMISCP.cChannel)
            >= MAX_MEMORY_SIZE_IN_WORDS
        {
            i = 0;
            while i < (*pSC).cNumBitIO {
                if !(*pSC).ppWStream.is_null() && !(*(*pSC).ppWStream.add(i)).is_null() {
                    if !(*(*(*pSC).ppWStream.add(i))).state.file.pFile.is_null() {
                        libc::fclose((*(*(*pSC).ppWStream.add(i))).state.file.pFile);
                        if libc::remove(*(*pSC).ppTempFile.add(i)) == -1 {
                            return ICERR_ERROR;
                        }
                    }

                    if !(*(*pSC).ppWStream.add(i)).is_null() {
                        libc::free((*(*pSC).ppWStream.add(i)).cast::<libc::c_void>());
                    }
                }
                if !(*pSC).ppTempFile.is_null() && !(*(*pSC).ppTempFile.add(i)).is_null() {
                    libc::free((*(*pSC).ppTempFile.add(i)).cast::<libc::c_void>());
                }
                i += 1;
            }

            if !(*pSC).ppTempFile.is_null() {
                libc::free((*pSC).ppTempFile.cast::<libc::c_void>());
            }
        } else {
            i = 0;
            while i < (*pSC).cNumBitIO {
                if !(*pSC).ppWStream.is_null() && !(*(*pSC).ppWStream.add(i)).is_null() {
                    ((*(*(*pSC).ppWStream.add(i))).Close.unwrap_unchecked())(
                        (*pSC).ppWStream.add(i),
                    );
                }
                i += 1;
            }
        }

        libc::free((*pSC).ppWStream.cast::<libc::c_void>());

        libc::free((*pSC).m_ppBitIO.cast::<libc::c_void>());
        libc::free((*pSC).pIndexTable.cast::<libc::c_void>());
    }

    0
}

/// Original function: `WriteImagePlaneHeader` at `original/jxrlib/image/encode/strenc.c:748`.
pub unsafe fn write_image_plane_header(pSC: *mut CWMImageStrCodec) -> Int {
    let p_ii = std::ptr::addr_of_mut!((*pSC).WMII);
    let p_scp = std::ptr::addr_of_mut!((*pSC).WMISCP);
    let p_io = (*pSC).pIOHeader;

    put_bit16(p_io, (*pSC).m_param.cfColorFormat as U32, 3);
    put_bit16(p_io, (*pSC).m_param.bScaledArith as U32, 1);

    put_bit16(p_io, (*p_scp).sbSubband as U32, 4);

    match (*pSC).m_param.cfColorFormat {
        YUV_420 | YUV_422 | YUV_444 => {
            put_bit16(p_io, 0, 4);
            put_bit16(p_io, 0, 4);
        }
        NCOMPONENT => {
            put_bit16(p_io, ((*pSC).m_param.cNumChannels as Int - 1) as U32, 4);
            put_bit16(p_io, 0, 4);
        }
        _ => {}
    }

    match (*p_ii).bdBitDepth {
        BD_16 | BD_16S => {
            put_bit16(p_io, (*p_scp).nLenMantissaOrShift as U32, 8);
        }
        BD_32 | BD_32S => {
            if (*p_scp).nLenMantissaOrShift == 0 {
                (*p_scp).nLenMantissaOrShift = 10;
            }
            put_bit16(p_io, (*p_scp).nLenMantissaOrShift as U32, 8);
        }
        BD_32F => {
            if (*p_scp).nLenMantissaOrShift == 0 {
                (*p_scp).nLenMantissaOrShift = 13;
            }
            put_bit16(p_io, (*p_scp).nLenMantissaOrShift as U32, 8);
            put_bit16(p_io, (*p_scp).nExpBias as U32, 8);
        }
        _ => {}
    }

    put_bit16(
        p_io,
        if ((*pSC).m_param.uQPMode & 1) == 1 {
            0
        } else {
            1
        },
        1,
    );
    if ((*pSC).m_param.uQPMode & 1) == 0 {
        write_quantizer(
            (*(*pSC).pTile.add(0)).pQuantizerDC.as_mut_ptr(),
            p_io,
            ((*pSC).m_param.uQPMode >> 3) as U8 & 3,
            (*pSC).m_param.cNumChannels,
            0,
        );
    }

    if (*pSC).WMISCP.sbSubband != SB_DC_ONLY {
        put_bit16(
            p_io,
            if ((*pSC).m_param.uQPMode & 0x200) == 0 {
                1
            } else {
                0
            },
            1,
        );
        if ((*pSC).m_param.uQPMode & 0x200) != 0 {
            put_bit16(
                p_io,
                if ((*pSC).m_param.uQPMode & 2) == 2 {
                    0
                } else {
                    1
                },
                1,
            );
            if ((*pSC).m_param.uQPMode & 2) == 0 {
                write_quantizer(
                    (*(*pSC).pTile.add(0)).pQuantizerLP.as_mut_ptr(),
                    p_io,
                    ((*pSC).m_param.uQPMode >> 5) as U8 & 3,
                    (*pSC).m_param.cNumChannels,
                    0,
                );
            }
        }

        if (*pSC).WMISCP.sbSubband != SB_NO_HIGHPASS {
            put_bit16(
                p_io,
                if ((*pSC).m_param.uQPMode & 0x400) == 0 {
                    1
                } else {
                    0
                },
                1,
            );
            if ((*pSC).m_param.uQPMode & 0x400) != 0 {
                put_bit16(
                    p_io,
                    if ((*pSC).m_param.uQPMode & 4) == 4 {
                        0
                    } else {
                        1
                    },
                    1,
                );
                if ((*pSC).m_param.uQPMode & 4) == 0 {
                    write_quantizer(
                        (*(*pSC).pTile.add(0)).pQuantizerHP.as_mut_ptr(),
                        p_io,
                        ((*pSC).m_param.uQPMode >> 7) as U8 & 3,
                        (*pSC).m_param.cNumChannels,
                        0,
                    );
                }
            }
        }
    }

    fill_to_byte(p_io);
    ICERR_OK
}

/// Original function: `WriteWMIHeader` at `original/jxrlib/image/encode/strenc.c:827`.
pub unsafe fn write_wmi_header(pSC: *mut CWMImageStrCodec) -> Int {
    let p_ii = std::ptr::addr_of_mut!((*pSC).WMII);
    let p_scp = std::ptr::addr_of_mut!((*pSC).WMISCP);
    let p_core_param = std::ptr::addr_of_mut!((*pSC).m_param);
    let p_io = (*pSC).pIOHeader;
    let mut i: U32;
    let b_abbreviated_header: Bool =
        !((((*p_ii).cWidth + 15) / 16 > 255) || (((*p_ii).cHeight + 15) / 16 > 255)) as Bool;

    if (*p_core_param).bTranscode == FALSE {
        (*p_core_param).cExtraPixelsTop = 0;
        (*p_core_param).cExtraPixelsLeft = 0;
        (*p_core_param).cExtraPixelsRight = 0;
        (*p_core_param).cExtraPixelsBottom = 0;
    }

    let b_inscribed = ((*p_core_param).cExtraPixelsTop != 0
        || (*p_core_param).cExtraPixelsLeft != 0
        || (*p_core_param).cExtraPixelsBottom != 0
        || (*p_core_param).cExtraPixelsRight != 0) as Bool;

    i = 0;
    while i < 8 {
        put_bit16((*pSC).pIOHeader, G_GDI_SIGNATURE[i as usize] as U32, 8);
        i = i.wrapping_add(1);
    }

    put_bit16(p_io, CODEC_VERSION, 4);
    if (*pSC).WMISCP.bUseHardTileBoundaries != 0 {
        put_bit16(p_io, CODEC_SUBVERSION_NEWSCALING_HARD_TILES, 4);
    } else {
        put_bit16(p_io, CODEC_SUBVERSION_NEWSCALING_SOFT_TILES, 4);
    }

    put_bit16(
        p_io,
        if (*p_scp).cNumOfSliceMinus1V != 0 || (*p_scp).cNumOfSliceMinus1H != 0 {
            1
        } else {
            0
        },
        1,
    );
    put_bit16(p_io, (*p_scp).bfBitstreamFormat as U32, 1);
    put_bit16(p_io, (*p_ii).oOrientation as U32, 3);
    put_bit16(p_io, (*pSC).m_param.bIndexTable as U32, 1);
    put_bit16(p_io, (*p_scp).olOverlap as U32, 2);

    put_bit16(p_io, b_abbreviated_header as U32, 1);
    put_bit16(p_io, 1, 1);
    put_bit16(p_io, b_inscribed as U32, 1);
    put_bit16(p_io, (*pSC).m_param.bTrimFlexbitsFlag as U32, 1);
    put_bit16(p_io, 0, 1);
    put_bit16(p_io, 0, 2);
    put_bit16(p_io, (*pSC).m_param.bAlphaChannel as U32, 1);

    put_bit16(p_io, (*p_ii).cfColorFormat as U32, 4);
    if BD_1 == (*p_ii).bdBitDepth && (*p_scp).bBlackWhite != 0 {
        put_bit16(p_io, BD_1alt as U32, 4);
    } else {
        put_bit16(p_io, (*p_ii).bdBitDepth as U32, 4);
    }

    put_bit32(
        p_io,
        ((*p_ii).cWidth - 1) as U32,
        if b_abbreviated_header != 0 { 16 } else { 32 },
    );
    put_bit32(
        p_io,
        ((*p_ii).cHeight - 1) as U32,
        if b_abbreviated_header != 0 { 16 } else { 32 },
    );

    if (*p_scp).cNumOfSliceMinus1V != 0 || (*p_scp).cNumOfSliceMinus1H != 0 {
        put_bit16(p_io, (*p_scp).cNumOfSliceMinus1V, LOG_MAX_TILES);
        put_bit16(p_io, (*p_scp).cNumOfSliceMinus1H, LOG_MAX_TILES);
    }

    i = 0;
    while i < (*p_scp).cNumOfSliceMinus1V {
        put_bit16(
            p_io,
            (*p_scp).uiTileX[i as usize + 1].wrapping_sub((*p_scp).uiTileX[i as usize]),
            if b_abbreviated_header != 0 { 8 } else { 16 },
        );
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < (*p_scp).cNumOfSliceMinus1H {
        put_bit16(
            p_io,
            (*p_scp).uiTileY[i as usize + 1].wrapping_sub((*p_scp).uiTileY[i as usize]),
            if b_abbreviated_header != 0 { 8 } else { 16 },
        );
        i = i.wrapping_add(1);
    }

    if b_inscribed != 0 {
        put_bit16(p_io, (*p_core_param).cExtraPixelsTop as U32, 6);
        put_bit16(p_io, (*p_core_param).cExtraPixelsLeft as U32, 6);
        put_bit16(p_io, (*p_core_param).cExtraPixelsBottom as U32, 6);
        put_bit16(p_io, (*p_core_param).cExtraPixelsRight as U32, 6);
    }
    fill_to_byte(p_io);

    write_image_plane_header(pSC);

    ICERR_OK
}

/// Original function: `StrEncInit` at `original/jxrlib/image/encode/strenc.c:915`.
pub unsafe fn str_enc_init(pSC: *mut CWMImageStrCodec) -> Int {
    let cf = (*pSC).m_param.cfColorFormat;
    let cf_e = (*pSC).WMII.cfColorFormat;
    let mut i_qp_index_y: U16 = 0;
    let mut i_qp_index_ylp: U16 = 0;
    let mut i_qp_index_yhp: U16 = 0;
    let mut i_qp_index_u: U16 = 0;
    let mut i_qp_index_ulp: U16 = 0;
    let mut i_qp_index_uhp: U16 = 0;
    let mut i_qp_index_v: U16 = 0;
    let mut i_qp_index_vlp: U16 = 0;
    let mut i_qp_index_vhp: U16 = 0;
    let b32bit = std::mem::size_of::<usize>() == 4;

    (*pSC).m_bUVResolutionChange =
        ((((cf_e == CF_RGB || cf_e == YUV_444 || cf_e == CMYK || cf_e == CF_RGBE)
            && (cf == YUV_422 || cf == YUV_420))
            || (cf_e == YUV_422 && cf == YUV_420))
            && (*pSC).WMISCP.bYUVData == 0) as Bool;

    if (*pSC).m_bUVResolutionChange != 0 {
        let c_size = ((if cf_e == YUV_422 { 128 } else { 256 })
            + (if cf == YUV_420 { 32 } else { 0 }))
            * (*pSC).cmbWidth
            + 256;

        if b32bit {
            if (((*pSC).cmbWidth >> 16)
                * ((if cf_e == YUV_422 { 128 } else { 256 })
                    + (if cf == YUV_420 { 32 } else { 0 })))
                & 0xffff0000
                != 0
            {
                return ICERR_ERROR;
            }
            if c_size >= 0x3fffffff {
                return ICERR_ERROR;
            }
        }
        (*pSC).pResU = libc::malloc(c_size * std::mem::size_of::<PixelI>()).cast::<PixelI>();
        (*pSC).pResV = libc::malloc(c_size * std::mem::size_of::<PixelI>()).cast::<PixelI>();
        if (*pSC).pResU.is_null() || (*pSC).pResV.is_null() {
            return ICERR_ERROR;
        }
    }

    (*pSC).cTileColumn = 0;
    (*pSC).cTileRow = 0;

    if allocate_tile_info(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*pSC).m_param.bTranscode == FALSE {
        (*pSC).m_param.uQPMode = 0x150;

        (*pSC).m_param.bScaledArith = (!(((*pSC).m_param.uQPMode & 7) == 0
            && ((1 == (*pSC).WMISCP.uiDefaultQPIndex as Int) as Int) <= 1
            && (*pSC).WMISCP.sbSubband == SB_ALL
            && (*pSC).m_bUVResolutionChange == FALSE)
            && (*pSC).WMISCP.bUnscaledArith == 0) as Bool;
        if BD_32 == (*pSC).WMII.bdBitDepth
            || BD_32S == (*pSC).WMII.bdBitDepth
            || BD_32F == (*pSC).WMII.bdBitDepth
        {
            (*pSC).m_param.bScaledArith = FALSE;
        }
        (*pSC).m_param.uQPMode |= 0x600;

        i_qp_index_y = if (*pSC).m_param.bAlphaChannel != 0 && (*pSC).m_param.cNumChannels == 1 {
            (*pSC).WMISCP.uiDefaultQPIndexAlpha as U16
        } else {
            (*pSC).WMISCP.uiDefaultQPIndex as U16
        };
        i_qp_index_u = if (*pSC).WMISCP.uiDefaultQPIndexU != 0 {
            (*pSC).WMISCP.uiDefaultQPIndexU as U16
        } else {
            i_qp_index_y
        };
        i_qp_index_v = if (*pSC).WMISCP.uiDefaultQPIndexV != 0 {
            (*pSC).WMISCP.uiDefaultQPIndexV as U16
        } else {
            i_qp_index_y
        };
        i_qp_index_ylp = if (*pSC).m_param.bAlphaChannel != 0 && (*pSC).m_param.cNumChannels == 1 {
            (*pSC).WMISCP.uiDefaultQPIndexAlpha as U16
        } else if (*pSC).WMISCP.uiDefaultQPIndexYLP == 0 {
            (*pSC).WMISCP.uiDefaultQPIndex as U16
        } else {
            (*pSC).WMISCP.uiDefaultQPIndexYLP as U16
        };
        i_qp_index_yhp = if (*pSC).m_param.bAlphaChannel != 0 && (*pSC).m_param.cNumChannels == 1 {
            (*pSC).WMISCP.uiDefaultQPIndexAlpha as U16
        } else if (*pSC).WMISCP.uiDefaultQPIndexYHP == 0 {
            (*pSC).WMISCP.uiDefaultQPIndex as U16
        } else {
            (*pSC).WMISCP.uiDefaultQPIndexYHP as U16
        };
        i_qp_index_ulp = if (*pSC).WMISCP.uiDefaultQPIndexULP != 0 {
            (*pSC).WMISCP.uiDefaultQPIndexULP as U16
        } else {
            i_qp_index_u
        };
        i_qp_index_vlp = if (*pSC).WMISCP.uiDefaultQPIndexVLP != 0 {
            (*pSC).WMISCP.uiDefaultQPIndexVLP as U16
        } else {
            i_qp_index_v
        };
        i_qp_index_uhp = if (*pSC).WMISCP.uiDefaultQPIndexUHP != 0 {
            (*pSC).WMISCP.uiDefaultQPIndexUHP as U16
        } else {
            i_qp_index_u
        };
        i_qp_index_vhp = if (*pSC).WMISCP.uiDefaultQPIndexVHP != 0 {
            (*pSC).WMISCP.uiDefaultQPIndexVHP as U16
        } else {
            i_qp_index_v
        };

        if i_qp_index_y < 2 {
            i_qp_index_y = 0;
        }
        if i_qp_index_ylp < 2 {
            i_qp_index_ylp = 0;
        }
        if i_qp_index_yhp < 2 {
            i_qp_index_yhp = 0;
        }
        if i_qp_index_u < 2 {
            i_qp_index_u = 0;
        }
        if i_qp_index_ulp < 2 {
            i_qp_index_ulp = 0;
        }
        if i_qp_index_uhp < 2 {
            i_qp_index_uhp = 0;
        }
        if i_qp_index_v < 2 {
            i_qp_index_v = 0;
        }
        if i_qp_index_vlp < 2 {
            i_qp_index_vlp = 0;
        }
        if i_qp_index_vhp < 2 {
            i_qp_index_vhp = 0;
        }
    }

    if ((*pSC).m_param.uQPMode & 1) == 0 {
        if allocate_quantizer(
            (*(*pSC).pTile.add(0)).pQuantizerDC.as_mut_ptr(),
            (*pSC).m_param.cNumChannels,
            1,
        ) != ICERR_OK
        {
            return ICERR_ERROR;
        }
        set_uniform_quantizer(pSC, 0);
        let mut i = 0usize;
        while i < (*pSC).m_param.cNumChannels {
            if (*pSC).m_param.bTranscode != 0 {
                (*(*(*pSC).pTile.add(0)).pQuantizerDC[i]).iIndex = (*pSC).m_param.uiQPIndexDC[i];
            } else {
                let index = (if i == 0 {
                    i_qp_index_y
                } else if i == 1 {
                    i_qp_index_u
                } else {
                    i_qp_index_v
                } & 0xff) as U8;
                (*pSC).m_param.uiQPIndexDC[i] = index;
                (*(*(*pSC).pTile.add(0)).pQuantizerDC[i]).iIndex = index;
            }
            i += 1;
        }
        format_quantizer(
            (*(*pSC).pTile.add(0)).pQuantizerDC.as_mut_ptr(),
            ((*pSC).m_param.uQPMode >> 3) as U8 & 3,
            (*pSC).m_param.cNumChannels,
            0,
            TRUE,
            (*pSC).m_param.bScaledArith,
        );

        i = 0;
        while i < (*pSC).m_param.cNumChannels {
            (*(*(*pSC).pTile.add(0)).pQuantizerDC[i]).iOffset =
                (*(*(*pSC).pTile.add(0)).pQuantizerDC[i]).iQP >> 1;
            i += 1;
        }
    }

    if (*pSC).WMISCP.sbSubband != SB_DC_ONLY {
        if ((*pSC).m_param.uQPMode & 2) == 0 {
            if allocate_quantizer(
                (*(*pSC).pTile.add(0)).pQuantizerLP.as_mut_ptr(),
                (*pSC).m_param.cNumChannels,
                1,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }
            set_uniform_quantizer(pSC, 1);
            let mut i = 0usize;
            while i < (*pSC).m_param.cNumChannels {
                if (*pSC).m_param.bTranscode != 0 {
                    (*(*(*pSC).pTile.add(0)).pQuantizerLP[i]).iIndex =
                        (*pSC).m_param.uiQPIndexLP[i];
                } else {
                    let index = (if i == 0 {
                        i_qp_index_ylp
                    } else if i == 1 {
                        i_qp_index_ulp
                    } else {
                        i_qp_index_vlp
                    } & 0xff) as U8;
                    (*pSC).m_param.uiQPIndexLP[i] = index;
                    (*(*(*pSC).pTile.add(0)).pQuantizerLP[i]).iIndex = index;
                }
                i += 1;
            }
            format_quantizer(
                (*(*pSC).pTile.add(0)).pQuantizerLP.as_mut_ptr(),
                ((*pSC).m_param.uQPMode >> 5) as U8 & 3,
                (*pSC).m_param.cNumChannels,
                0,
                TRUE,
                (*pSC).m_param.bScaledArith,
            );
        }

        if (*pSC).WMISCP.sbSubband != SB_NO_HIGHPASS {
            if ((*pSC).m_param.uQPMode & 4) == 0 {
                if allocate_quantizer(
                    (*(*pSC).pTile.add(0)).pQuantizerHP.as_mut_ptr(),
                    (*pSC).m_param.cNumChannels,
                    1,
                ) != ICERR_OK
                {
                    return ICERR_ERROR;
                }
                set_uniform_quantizer(pSC, 2);
                let mut i = 0usize;
                while i < (*pSC).m_param.cNumChannels {
                    if (*pSC).m_param.bTranscode != 0 {
                        (*(*(*pSC).pTile.add(0)).pQuantizerHP[i]).iIndex =
                            (*pSC).m_param.uiQPIndexHP[i];
                    } else {
                        let index = (if i == 0 {
                            i_qp_index_yhp
                        } else if i == 1 {
                            i_qp_index_uhp
                        } else {
                            i_qp_index_vhp
                        } & 0xff) as U8;
                        (*pSC).m_param.uiQPIndexHP[i] = index;
                        (*(*(*pSC).pTile.add(0)).pQuantizerHP[i]).iIndex = index;
                    }
                    i += 1;
                }
                format_quantizer(
                    (*(*pSC).pTile.add(0)).pQuantizerHP.as_mut_ptr(),
                    ((*pSC).m_param.uQPMode >> 7) as U8 & 3,
                    (*pSC).m_param.cNumChannels,
                    0,
                    FALSE,
                    (*pSC).m_param.bScaledArith,
                );
            }
        }
    }

    if allocate_pred_info(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*pSC).WMISCP.cNumOfSliceMinus1V >= MAX_TILES
        || allocate_coding_context_enc(
            pSC,
            (*pSC).WMISCP.cNumOfSliceMinus1V as Int + 1,
            (*pSC).WMISCP.uiTrimFlexBits as Int,
        ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    if (*pSC).m_bSecondary != 0 {
        (*pSC).pIOHeader = (*(*pSC).m_pNextSC).pIOHeader;
        (*pSC).m_ppBitIO = (*(*pSC).m_pNextSC).m_ppBitIO;
        (*pSC).cNumBitIO = (*(*pSC).m_pNextSC).cNumBitIO;
        (*pSC).cSB = (*(*pSC).m_pNextSC).cSB;
        (*pSC).ppWStream = (*(*pSC).m_pNextSC).ppWStream;
        (*pSC).pIndexTable = (*(*pSC).m_pNextSC).pIndexTable;
        set_bit_io_pointers(pSC);
    } else {
        str_io_enc_init(pSC);
        set_bit_io_pointers(pSC);
        write_wmi_header(pSC);
    }

    ICERR_OK
}

/// Original function: `StrEncTerm` at `original/jxrlib/image/encode/strenc.c:1091`.
pub unsafe fn str_enc_term(ctxSC: *mut libc::c_void) -> Int {
    let mut pSC = ctxSC.cast::<CWMImageStrCodec>();
    let mut j: usize;
    let jend = (!(*pSC).m_pNextSC.is_null()) as usize;

    j = 0;
    while j <= jend {
        if std::mem::size_of::<CWMImageStrCodec>() != (*pSC).cbStruct {
            return ICERR_ERROR;
        }

        if (*pSC).m_bUVResolutionChange != 0 {
            if !(*pSC).pResU.is_null() {
                libc::free((*pSC).pResU.cast::<libc::c_void>());
            }
            if !(*pSC).pResV.is_null() {
                libc::free((*pSC).pResV.cast::<libc::c_void>());
            }
        }

        free_pred_info(pSC);

        if j == 0 {
            str_io_enc_term(pSC);
        }

        free_coding_context_enc(pSC);

        free_tile_info(pSC);

        (*pSC).WMISCP.nExpBias = (*pSC).WMISCP.nExpBias.wrapping_sub(128u8 as i8);

        pSC = (*pSC).m_pNextSC;
        j += 1;
    }

    0
}

/// Original function: `setUniformTiling` at `original/jxrlib/image/encode/strenc.c:1125`.
pub unsafe fn set_uniform_tiling(pTile: *mut U32, mut cNumTile: U32, cNumMB: U32) -> U32 {
    let mut i;
    let mut j;

    while cNumMB.wrapping_add(cNumTile).wrapping_sub(1) / cNumTile > 65535 {
        cNumTile = cNumTile.wrapping_add(1);
    }

    i = cNumTile;
    j = cNumMB;
    while i > 1 {
        *pTile.add(cNumTile.wrapping_sub(i) as usize) = j.wrapping_add(i).wrapping_sub(1) / i;
        j = j.wrapping_sub(*pTile.add(cNumTile.wrapping_sub(i) as usize));
        i = i.wrapping_sub(1);
    }

    cNumTile
}

/// Original function: `validateTiling` at `original/jxrlib/image/encode/strenc.c:1140`.
pub unsafe fn validate_tiling(pTile: *mut U32, mut cNumTile: U32, cNumMB: U32) -> U32 {
    let mut i: U32;
    let mut cMBs: U32;

    if cNumTile == 0 {
        cNumTile = 1;
    }
    if cNumTile > cNumMB {
        cNumTile = 1;
    }
    if cNumTile > MAX_TILES {
        cNumTile = MAX_TILES;
    }

    i = 0;
    cMBs = 0;
    while i + 1 < cNumTile {
        if *pTile.add(i as usize) == 0 || *pTile.add(i as usize) > 65535 {
            cNumTile = set_uniform_tiling(pTile, cNumTile, cNumMB);
            break;
        }

        cMBs = cMBs.wrapping_add(*pTile.add(i as usize));

        if cMBs >= cNumMB {
            cNumTile = i + 1;
            break;
        }
        i += 1;
    }

    if cNumMB.wrapping_sub(cMBs) > 65536 {
        cNumTile = set_uniform_tiling(pTile, cNumTile, cNumMB);
    }

    i = 1;
    while i < cNumTile {
        *pTile.add(i as usize) =
            (*pTile.add(i as usize)).wrapping_add(*pTile.add((i - 1) as usize));
        i += 1;
    }
    i = cNumTile - 1;
    while i > 0 {
        *pTile.add(i as usize) = *pTile.add((i - 1) as usize);
        i -= 1;
    }
    *pTile = 0;

    cNumTile
}

/// Original function: `ValidateArgs` at `original/jxrlib/image/encode/strenc.c:1181`.
pub unsafe fn validate_args(pII: *mut tagCWMImageInfo, pSCP: *mut tagCWMIStrCodecParam) -> Int {
    let mut b_too_narrow_tile: Bool = FALSE;

    if (*pII).cWidth > (1 << 28)
        || (*pII).cHeight > (1 << 28)
        || (*pII).cWidth == 0
        || (*pII).cHeight == 0
    {
        libc::printf(c"Unsurpported image size!\n".as_ptr());
        return ICERR_ERROR;
    }

    if ((*pSCP).cfColorFormat == YUV_420 || (*pSCP).cfColorFormat == YUV_422)
        && (*pSCP).olOverlap == OL_TWO
        && ((((*pII).cWidth as U32 + 15) >> 4) as Int) < 2
    {
        libc::printf(
            c"Image width must be at least 2 MB wide for subsampled chroma and two levels of overlap!\n"
                .as_ptr(),
        );
        return ICERR_ERROR;
    }

    if (*pSCP).sbSubband == SB_ISOLATED || (*pSCP).sbSubband >= SB_MAX {
        (*pSCP).sbSubband = SB_ALL;
    }

    if (*pII).bdBitDepth == BD_5
        && ((*pII).cfColorFormat != CF_RGB
            || (*pII).cBitsPerUnit != 16
            || (*pII).cLeadingPadding != 0)
    {
        libc::printf(c"Unsupported BD_5 image format!\n".as_ptr());
        return ICERR_ERROR;
    }
    if (*pII).bdBitDepth == BD_565
        && ((*pII).cfColorFormat != CF_RGB
            || (*pII).cBitsPerUnit != 16
            || (*pII).cLeadingPadding != 0)
    {
        libc::printf(c"Unsupported BD_565 image format!\n".as_ptr());
        return ICERR_ERROR;
    }
    if (*pII).bdBitDepth == BD_10
        && ((*pII).cfColorFormat != CF_RGB
            || (*pII).cBitsPerUnit != 32
            || (*pII).cLeadingPadding != 0)
    {
        libc::printf(c"Unsupported BD_10 image format!\n".as_ptr());
        return ICERR_ERROR;
    }

    if ((*pII).bdBitDepth == BD_5 || (*pII).bdBitDepth == BD_565 || (*pII).bdBitDepth == BD_10)
        && ((*pSCP).cfColorFormat != YUV_420
            && (*pSCP).cfColorFormat != YUV_422
            && (*pSCP).cfColorFormat != Y_ONLY)
    {
        (*pSCP).cfColorFormat = YUV_444;
    }

    if BD_1 == (*pII).bdBitDepth {
        if (*pII).cfColorFormat != Y_ONLY {
            libc::printf(c"BD_1 image must be black-and white!\n".as_ptr());
            return ICERR_ERROR;
        }
        (*pSCP).cfColorFormat = Y_ONLY;
    }

    if (*pSCP).bdBitDepth != BD_LONG {
        (*pSCP).bdBitDepth = BD_LONG;
    }

    if (*pSCP).uAlphaMode > 1
        && ((*pII).cfColorFormat == YUV_420
            || (*pII).cfColorFormat == YUV_422
            || (*pII).bdBitDepth == BD_5
            || (*pII).bdBitDepth == BD_10
            || (*pII).bdBitDepth == BD_1)
    {
        libc::printf(c"Alpha is not supported for this pixel format!\n".as_ptr());
        return ICERR_ERROR;
    }

    if ((*pSCP).cfColorFormat == YUV_420 || (*pSCP).cfColorFormat == YUV_422)
        && ((*pII).bdBitDepth == BD_16F
            || (*pII).bdBitDepth == BD_32F
            || (*pII).cfColorFormat == CF_RGBE)
    {
        libc::printf(c"Float or RGBE images must be encoded with YUV 444!\n".as_ptr());
        return ICERR_ERROR;
    }

    (*pSCP).cNumOfSliceMinus1V = validate_tiling(
        (*pSCP).uiTileX.as_mut_ptr(),
        (*pSCP).cNumOfSliceMinus1V + 1,
        ((*pII).cWidth as U32 + 15) >> 4,
    ) - 1;
    (*pSCP).cNumOfSliceMinus1H = validate_tiling(
        (*pSCP).uiTileY.as_mut_ptr(),
        (*pSCP).cNumOfSliceMinus1H + 1,
        ((*pII).cHeight as U32 + 15) >> 4,
    ) - 1;

    if (*pSCP).bUseHardTileBoundaries != 0
        && ((*pSCP).cfColorFormat == YUV_420 || (*pSCP).cfColorFormat == YUV_422)
        && (*pSCP).olOverlap == OL_TWO
    {
        let mut i: Int = 1;
        while i < ((*pSCP).cNumOfSliceMinus1H + 1) as Int {
            if ((*pSCP).uiTileY[i as usize].wrapping_sub((*pSCP).uiTileY[i as usize - 1]) as Int)
                < 2
            {
                b_too_narrow_tile = TRUE;
                break;
            }
            i += 1;
        }
        if (((((*pII).cWidth as U32 + 15) >> 4)
            .wrapping_sub((*pSCP).uiTileY[(*pSCP).cNumOfSliceMinus1H as usize])) as Int)
            < 2
        {
            b_too_narrow_tile = TRUE;
        }
    }
    if b_too_narrow_tile != 0 {
        libc::printf(
            c"Tile width must be at least 2 MB wide for hard tiles, subsampled chroma, and two levels of overlap!\n"
                .as_ptr(),
        );
        return ICERR_ERROR;
    }

    if (*pSCP).cChannel > MAX_CHANNELS {
        return ICERR_ERROR;
    }

    if ((*pII).cfColorFormat == Y_ONLY && (*pSCP).cfColorFormat != Y_ONLY)
        || ((*pSCP).cfColorFormat == YUV_422
            && ((*pII).cfColorFormat == YUV_420 || (*pII).cfColorFormat == Y_ONLY))
        || ((*pSCP).cfColorFormat == YUV_444
            && ((*pII).cfColorFormat == YUV_422
                || (*pII).cfColorFormat == YUV_420
                || (*pII).cfColorFormat == Y_ONLY))
    {
        (*pSCP).cfColorFormat = (*pII).cfColorFormat;
    } else if (*pII).cfColorFormat == NCOMPONENT {
        (*pSCP).cfColorFormat = NCOMPONENT;
    }
    if CMYK == (*pII).cfColorFormat && (*pSCP).cfColorFormat == NCOMPONENT {
        (*pSCP).cfColorFormat = CMYK;
    }

    if (*pSCP).cfColorFormat != NCOMPONENT {
        if (*pSCP).cfColorFormat == Y_ONLY {
            (*pSCP).cChannel = 1;
        } else if (*pSCP).cfColorFormat == CMYK {
            (*pSCP).cChannel = 4;
        } else {
            (*pSCP).cChannel = 3;
        }
    }

    if (*pSCP).sbSubband >= SB_MAX {
        (*pSCP).sbSubband = SB_ALL;
    }

    (*pII).cChromaCenteringX = 0;
    (*pII).cChromaCenteringY = 0;

    ICERR_OK
}

/// Original function: `InitializeStrEnc` at `original/jxrlib/image/encode/strenc.c:1308`.
pub unsafe fn initialize_str_enc(
    pSC: *mut CWMImageStrCodec,
    pII: *const tagCWMImageInfo,
    pSCP: *const tagCWMIStrCodecParam,
) {
    (*pSC).cbStruct = std::mem::size_of::<CWMImageStrCodec>();
    (*pSC).WMII = *pII;
    (*pSC).WMISCP = (*pSCP).clone();

    if (*pSC).WMISCP.nExpBias == 0 {
        (*pSC).WMISCP.nExpBias = (4u8.wrapping_add(128)) as i8;
    }
    (*pSC).WMISCP.nExpBias = (*pSC).WMISCP.nExpBias.wrapping_add(128u8 as i8);

    (*pSC).cRow = 0;
    (*pSC).cColumn = 0;

    (*pSC).cmbWidth = ((*pSC).WMII.cWidth + 15) / 16;
    (*pSC).cmbHeight = ((*pSC).WMII.cHeight + 15) / 16;

    (*pSC).Load = Some(input_mb_row);
    (*pSC).Quantize = Some(quantize_macroblock);
    (*pSC).ProcessTopLeft = Some(process_macroblock);
    (*pSC).ProcessTop = Some(process_macroblock);
    (*pSC).ProcessTopRight = Some(process_macroblock);
    (*pSC).ProcessLeft = Some(process_macroblock);
    (*pSC).ProcessCenter = Some(process_macroblock);
    (*pSC).ProcessRight = Some(process_macroblock);
    (*pSC).ProcessBottomLeft = Some(process_macroblock);
    (*pSC).ProcessBottom = Some(process_macroblock);
    (*pSC).ProcessBottomRight = Some(process_macroblock);

    (*pSC).m_pNextSC = std::ptr::null_mut();
    (*pSC).m_bSecondary = FALSE;
}

/// Original function: `ImageStrEncInit` at `original/jxrlib/image/encode/strenc.c:1345`.
pub unsafe fn image_str_enc_init(
    pII: *mut tagCWMImageInfo,
    pSCP: *mut tagCWMIStrCodecParam,
    pctxSC: *mut *mut libc::c_void,
) -> Int {
    static CB_CHANNELS: [usize; BD_MAX as usize] = [2, 4];

    let cbChannel: usize;
    let cblkChroma: usize;
    let mut i: usize;
    let mut cbMacBlockStride: usize;
    let cbMacBlockChroma: usize;
    let cMacBlock: usize;

    let pSC: *mut CWMImageStrCodec;
    let mut pNextSC: *mut CWMImageStrCodec = std::ptr::null_mut();
    let mut pb: *mut libc::c_char;
    let mut cb: usize;
    let b32bit = std::mem::size_of::<usize>() == 4;

    let err: Int;

    if validate_args(pII, pSCP) != ICERR_OK {
        return ICERR_ERROR;
    }

    *pctxSC = std::ptr::null_mut();

    cbChannel = CB_CHANNELS[(*pSCP).bdBitDepth as usize];
    cblkChroma = CBLK_CHROMAS[(*pSCP).cfColorFormat as usize] as usize;
    cbMacBlockStride = cbChannel * 16 * 16;
    cbMacBlockChroma = cbChannel * 16 * cblkChroma;
    cMacBlock = ((*pII).cWidth + 15) / 16;

    cb = std::mem::size_of::<CWMImageStrCodec>()
        + (128 - 1)
        + (PACKETLENGTH * 4 - 1)
        + (PACKETLENGTH * 2)
        + std::mem::size_of::<tagBitIOInfo>();
    i = cbMacBlockStride + cbMacBlockChroma * ((*pSCP).cChannel - 1);
    if b32bit {
        if (((cMacBlock >> 15) * i) & 0xffff0000) != 0 {
            return ICERR_ERROR;
        }
    }
    i *= cMacBlock * 2;
    cb += i;

    pb = libc::malloc(cb) as *mut libc::c_char;
    if pb.is_null() {
        return ICERR_ERROR;
    }
    std::ptr::write_bytes(pb.cast::<u8>(), 0, cb);

    pSC = pb.cast::<CWMImageStrCodec>();
    pb = pb.add(std::mem::size_of::<CWMImageStrCodec>());

    (*pSC).m_fMeasurePerf = (*pSCP).fMeasurePerf;
    if (*pSC).m_fMeasurePerf != 0 {
        perf_timer_new(std::ptr::addr_of_mut!((*pSC).m_ptEndToEndPerf));
        perf_timer_new(std::ptr::addr_of_mut!((*pSC).m_ptEncDecPerf));
        perf_timer_start((*pSC).m_ptEndToEndPerf);
        perf_timer_start((*pSC).m_ptEncDecPerf);
        perf_timer_copy_start_time((*pSC).m_ptEncDecPerf, (*pSC).m_ptEndToEndPerf);
    }

    (*pSC).m_param.cfColorFormat = (*pSCP).cfColorFormat;
    (*pSC).m_param.bAlphaChannel = ((*pSCP).uAlphaMode == 3) as Bool;
    (*pSC).m_param.cNumChannels = (*pSCP).cChannel;
    (*pSC).m_param.cExtraPixelsBottom = 0;
    (*pSC).m_param.cExtraPixelsTop = (*pSC).m_param.cExtraPixelsBottom;
    (*pSC).m_param.cExtraPixelsLeft = (*pSC).m_param.cExtraPixelsTop;
    (*pSC).m_param.cExtraPixelsRight = (*pSC).m_param.cExtraPixelsLeft;

    (*pSC).cbChannel = cbChannel;

    (*pSC).bTileExtraction = FALSE;
    (*pSC).m_param.bTranscode = (*pSC).bTileExtraction;

    initialize_str_enc(pSC, pII, pSCP);

    pb = ((pb as usize + 128 - 1) & !(128 - 1)) as *mut libc::c_char;
    i = 0;
    while i < (*pSC).m_param.cNumChannels {
        (*pSC).a0MBbuffer[i] = pb.cast::<PixelI>();
        pb = pb.add(cbMacBlockStride * (*pSC).cmbWidth);
        (*pSC).a1MBbuffer[i] = pb.cast::<PixelI>();
        pb = pb.add(cbMacBlockStride * (*pSC).cmbWidth);
        cbMacBlockStride = cbMacBlockChroma;
        i += 1;
    }

    pb = (((pb as usize + PACKETLENGTH * 4 - 1) & !(PACKETLENGTH * 4 - 1)) as *mut libc::c_char)
        .add(PACKETLENGTH * 2);
    (*pSC).pIOHeader = pb.cast::<tagBitIOInfo>();

    err = str_enc_init(pSC);
    if ICERR_OK != err {
        return ICERR_ERROR;
    }

    if (*pSC).m_param.bAlphaChannel != 0 {
        cbMacBlockStride = cbChannel * 16 * 16;

        cb = std::mem::size_of::<CWMImageStrCodec>() + (128 - 1) + cbMacBlockStride * cMacBlock * 2;
        pb = libc::malloc(cb) as *mut libc::c_char;
        if pb.is_null() {
            return ICERR_ERROR;
        }
        std::ptr::write_bytes(pb.cast::<u8>(), 0, cb);

        pNextSC = pb.cast::<CWMImageStrCodec>();
        pb = pb.add(std::mem::size_of::<CWMImageStrCodec>());

        (*pNextSC).m_param.cfColorFormat = Y_ONLY;
        (*pNextSC).m_param.cNumChannels = 1;
        (*pNextSC).m_param.bAlphaChannel = TRUE;
        (*pNextSC).cbChannel = cbChannel;

        initialize_str_enc(pNextSC, pII, pSCP);

        pb = ((pb as usize + 128 - 1) & !(128 - 1)) as *mut libc::c_char;
        (*pNextSC).a0MBbuffer[0] = pb.cast::<PixelI>();
        pb = pb.add(cbMacBlockStride * (*pNextSC).cmbWidth);
        (*pNextSC).a1MBbuffer[0] = pb.cast::<PixelI>();
        pb = pb.add(cbMacBlockStride * (*pNextSC).cmbWidth);

        (*pNextSC).pIOHeader = (*pSC).pIOHeader;

        (*pNextSC).m_pNextSC = pSC;
        (*pNextSC).m_bSecondary = TRUE;

        str_enc_init(pNextSC);

        write_image_plane_header(pNextSC);
    }

    (*pSC).m_pNextSC = pNextSC;
    *pctxSC = pSC.cast::<libc::c_void>();

    write_index_table_null(pSC);
    str_enc_opt(pSC);

    if (*pSC).m_fMeasurePerf != 0 {
        perf_timer_stop((*pSC).m_ptEncDecPerf);
    }
    ICERR_OK
}

/// Original function: `ImageStrEncEncode` at `original/jxrlib/image/encode/strenc.c:1499`.
pub unsafe fn image_str_enc_encode(
    ctxSC: *mut libc::c_void,
    pBI: *const tagCWMImageBufferInfo,
) -> Int {
    let pSC = ctxSC.cast::<CWMImageStrCodec>();
    let pNextSC = (*pSC).m_pNextSC;
    let ProcessLeft: ImageDataProc;
    let ProcessCenter: ImageDataProc;
    let ProcessRight: ImageDataProc;

    if std::mem::size_of::<CWMImageStrCodec>() != (*pSC).cbStruct {
        return ICERR_ERROR;
    }

    if (*pSC).m_fMeasurePerf != 0 {
        perf_timer_start((*pSC).m_ptEncDecPerf);
    }

    (*pSC).WMIBI = *pBI;
    (*pSC).cColumn = 0;
    init_mr_ptr(pSC);
    if !pNextSC.is_null() {
        (*pNextSC).WMIBI = *pBI;
    }

    if 0 == (*pSC).cRow {
        ProcessLeft = (*pSC).ProcessTopLeft.unwrap_unchecked();
        ProcessCenter = (*pSC).ProcessTop.unwrap_unchecked();
        ProcessRight = (*pSC).ProcessTopRight.unwrap_unchecked();
    } else {
        ProcessLeft = (*pSC).ProcessLeft.unwrap_unchecked();
        ProcessCenter = (*pSC).ProcessCenter.unwrap_unchecked();
        ProcessRight = (*pSC).ProcessRight.unwrap_unchecked();
    }

    if ((*pSC).Load.unwrap_unchecked())(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }
    if ProcessLeft(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }
    advance_mr_ptr(pSC);

    (*pSC).cColumn = 1;
    while (*pSC).cColumn < (*pSC).cmbWidth {
        if ProcessCenter(pSC) != ICERR_OK {
            return ICERR_ERROR;
        }
        advance_mr_ptr(pSC);
        (*pSC).cColumn += 1;
    }

    if ProcessRight(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }
    if (*pSC).cRow != 0 {
        advance_one_mb_row(pSC);
    }

    (*pSC).cRow += 1;
    swap_mr_ptr(pSC);

    if (*pSC).m_fMeasurePerf != 0 {
        perf_timer_stop((*pSC).m_ptEncDecPerf);
    }
    ICERR_OK
}

/// Original function: `ImageStrEncTerm` at `original/jxrlib/image/encode/strenc.c:1561`.
pub unsafe fn image_str_enc_term(ctxSC: *mut libc::c_void) -> Int {
    let pSC = ctxSC.cast::<CWMImageStrCodec>();

    if std::mem::size_of::<CWMImageStrCodec>() != (*pSC).cbStruct {
        return ICERR_ERROR;
    }

    if (*pSC).m_fMeasurePerf != 0 {
        perf_timer_start((*pSC).m_ptEncDecPerf);
    }
    (*pSC).cColumn = 0;
    init_mr_ptr(pSC);

    ((*pSC).ProcessBottomLeft.unwrap_unchecked())(pSC);
    advance_mr_ptr(pSC);

    (*pSC).cColumn = 1;
    while (*pSC).cColumn < (*pSC).cmbWidth {
        ((*pSC).ProcessBottom.unwrap_unchecked())(pSC);
        advance_mr_ptr(pSC);
        (*pSC).cColumn += 1;
    }

    ((*pSC).ProcessBottomRight.unwrap_unchecked())(pSC);

    str_enc_term(pSC.cast::<libc::c_void>());

    if (*pSC).m_fMeasurePerf != 0 {
        perf_timer_stop((*pSC).m_ptEncDecPerf);
        perf_timer_stop((*pSC).m_ptEndToEndPerf);
        output_perf_timer_report(pSC);
        perf_timer_delete((*pSC).m_ptEncDecPerf);
        perf_timer_delete((*pSC).m_ptEndToEndPerf);
    }

    libc::free(pSC.cast::<libc::c_void>());
    ICERR_OK
}

/// Original function: `downsampleUV` at `original/jxrlib/image/encode/strenc.c:1604`.
pub unsafe fn downsample_uv(pSC: *mut CWMImageStrCodec) {
    let cfInt = (*pSC).m_param.cfColorFormat;
    let cfExt = (*pSC).WMII.cfColorFormat;
    let mut pSrc: *mut PixelI;
    let mut pDst: *mut PixelI;
    let mut d0: PixelI;
    let mut d1: PixelI;
    let mut d2: PixelI;
    let mut d3: PixelI;
    let mut d4: PixelI;
    let mut iChannel: usize;
    let mut iRow: usize;
    let mut iColumn: usize;

    iChannel = 1;
    while iChannel < 3 {
        if cfExt != YUV_422 {
            let cShift = if cfInt == YUV_422 { 1 } else { 0 };

            pSrc = if iChannel == 1 {
                (*pSC).pResU
            } else {
                (*pSC).pResV
            };
            pDst = if cfInt == YUV_422 {
                (*pSC).p1MBbuffer[iChannel]
            } else {
                pSrc
            };

            iRow = 0;
            while iRow < 16 {
                d0 = *pSrc.add(idx_cc[iRow][2] as usize);
                d4 = d0;
                d1 = *pSrc.add(idx_cc[iRow][1] as usize);
                d3 = d1;
                d2 = *pSrc.add(idx_cc[iRow][0] as usize);

                iColumn = 0;
                while iColumn + 2 < (*pSC).cmbWidth * 16 {
                    *pDst.add(
                        ((iColumn >> 4) << (8 - cShift))
                            + idx_cc[iRow][(iColumn & 15) >> cShift] as usize,
                    ) = (((d1 + d2 + d3) << 2) + (d2 << 1) + d0 + d4 + 8) >> 4;
                    d0 = d2;
                    d1 = d3;
                    d2 = d4;
                    d3 = *pSrc.add(
                        (((iColumn + 3) >> 4) << 8) + idx_cc[iRow][(iColumn + 3) & 0xf] as usize,
                    );
                    d4 = *pSrc.add(
                        (((iColumn + 4) >> 4) << 8) + idx_cc[iRow][(iColumn + 4) & 0xf] as usize,
                    );
                    iColumn += 2;
                }

                d4 = d2;
                *pDst.add(
                    ((iColumn >> 4) << (8 - cShift))
                        + idx_cc[iRow][(iColumn & 15) >> cShift] as usize,
                ) = (((d1 + d2 + d3) << 2) + (d2 << 1) + d0 + d4 + 8) >> 4;
                iRow += 1;
            }
        }

        if cfInt == YUV_420 {
            let cShift = if cfExt == YUV_422 { 0 } else { 1 };
            let mut pBuf = [std::ptr::null_mut::<PixelI>(); 4];
            let mut mbOff: usize;
            let mut pxOff: usize;

            pDst = (*pSC).p1MBbuffer[iChannel];
            pSrc = if iChannel == 1 {
                (*pSC).pResU
            } else {
                (*pSC).pResV
            };
            pBuf[0] = pSrc.add((*pSC).cmbWidth << if cfExt == YUV_422 { 7 } else { 8 });
            pBuf[1] = pBuf[0].add((*pSC).cmbWidth * 8);
            pBuf[2] = pBuf[1].add((*pSC).cmbWidth * 8);
            pBuf[3] = pBuf[2].add((*pSC).cmbWidth * 8);

            iColumn = 0;
            while iColumn < (*pSC).cmbWidth * 8 {
                mbOff = (iColumn >> 3) << (7 + cShift);
                pxOff = (iColumn & 7) << cShift;

                if (*pSC).cRow == 0 {
                    d0 = *pSrc.add(mbOff + idx_cc[2][pxOff] as usize);
                    d4 = d0;
                    d1 = *pSrc.add(mbOff + idx_cc[1][pxOff] as usize);
                    d3 = d1;
                    d2 = *pSrc.add(mbOff + idx_cc[0][pxOff] as usize);
                } else {
                    d0 = *pBuf[0].add(iColumn);
                    d1 = *pBuf[1].add(iColumn);
                    d2 = *pBuf[2].add(iColumn);
                    d3 = *pBuf[3].add(iColumn);
                    d4 = *pSrc.add(mbOff + idx_cc[0][pxOff] as usize);
                    *(*pSC).p0MBbuffer[iChannel]
                        .add(((iColumn >> 3) << 6) + idx_cc_420[7][iColumn & 7] as usize) =
                        (((d1 + d2 + d3) << 2) + (d2 << 1) + d0 + d4 + 8) >> 4;

                    d0 = *pBuf[2].add(iColumn);
                    d1 = *pBuf[3].add(iColumn);
                    d2 = *pSrc.add(mbOff + idx_cc[0][pxOff] as usize);
                    d3 = *pSrc.add(mbOff + idx_cc[1][pxOff] as usize);
                    d4 = *pSrc.add(mbOff + idx_cc[2][pxOff] as usize);
                }

                iRow = 0;
                while iRow < 12 {
                    *pDst
                        .add(((iColumn >> 3) << 6) + idx_cc_420[iRow >> 1][iColumn & 7] as usize) =
                        (((d1 + d2 + d3) << 2) + (d2 << 1) + d0 + d4 + 8) >> 4;
                    d0 = d2;
                    d1 = d3;
                    d2 = d4;
                    d3 = *pSrc.add(mbOff + idx_cc[iRow + 3][pxOff] as usize);
                    d4 = *pSrc.add(mbOff + idx_cc[iRow + 4][pxOff] as usize);
                    iRow += 2;
                }

                *pDst.add(((iColumn >> 3) << 6) + idx_cc_420[6][iColumn & 7] as usize) =
                    (((d1 + d2 + d3) << 2) + (d2 << 1) + d0 + d4 + 8) >> 4;
                d0 = d2;
                d1 = d3;
                d2 = d4;
                d3 = *pSrc.add(mbOff + idx_cc[iRow + 3][pxOff] as usize);

                if (*pSC).cRow + 1 == (*pSC).cmbHeight {
                    d4 = d2;
                    *pDst.add(((iColumn >> 3) << 6) + idx_cc_420[7][iColumn & 7] as usize) =
                        (((d1 + d2 + d3) << 2) + (d2 << 1) + d0 + d4 + 8) >> 4;
                } else {
                    iRow = 0;
                    while iRow < 4 {
                        *pBuf[iRow].add(iColumn) =
                            *pSrc.add(mbOff + idx_cc[iRow + 12][pxOff] as usize);
                        iRow += 1;
                    }
                }

                iColumn += 1;
            }
        }

        iChannel += 1;
    }
}

/// Original function: `padHorizontally` at `original/jxrlib/image/encode/strenc.c:1686`.
pub unsafe fn pad_horizontally(pSC: *mut CWMImageStrCodec) {
    if (*pSC).WMII.cWidth != (*pSC).cmbWidth * 16 {
        let cfExt = if (*pSC).WMISCP.bYUVData != 0 {
            (*pSC).m_param.cfColorFormat
        } else {
            (*pSC).WMII.cfColorFormat
        };
        let mut cFullChannel = (*pSC).WMISCP.cChannel;
        let mut iLast = (*pSC).WMII.cWidth - 1;
        let mut pCh = [std::ptr::null_mut::<PixelI>(); 16];
        let mut iChannel: usize;
        let mut iColumn: usize;
        let mut iRow: usize;

        if cfExt == YUV_420 || cfExt == YUV_422 || cfExt == Y_ONLY {
            cFullChannel = 1;
        }

        debug_assert!(cFullChannel <= 16);

        debug_assert!((*pSC).WMISCP.cChannel <= 16);
        iChannel = 0;
        while iChannel < (*pSC).WMISCP.cChannel {
            pCh[iChannel & 15] = (*pSC).p1MBbuffer[iChannel & 15];
            iChannel += 1;
        }

        if (*pSC).m_bUVResolutionChange != 0 {
            pCh[1] = (*pSC).pResU;
            pCh[2] = (*pSC).pResV;
        }

        iRow = 0;
        while iRow < 16 {
            let iPosLast = ((iLast >> 4) << 8) + idx_cc[iRow][iLast & 0xf] as usize;
            iColumn = iLast + 1;
            while iColumn < (*pSC).cmbWidth * 16 {
                let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                iChannel = 0;
                while iChannel < cFullChannel {
                    *pCh[iChannel & 15].add(iPos) = *pCh[iChannel & 15].add(iPosLast);
                    iChannel += 1;
                }
                iColumn += 1;
            }
            iRow += 1;
        }

        if cfExt == YUV_422 {
            iLast >>= 1;
            iRow = 0;
            while iRow < 16 {
                let iPosLast = ((iLast >> 3) << 7) + idx_cc[iRow][iLast & 7] as usize;
                iColumn = iLast + 1;
                while iColumn < (*pSC).cmbWidth * 8 {
                    let iPos = ((iColumn >> 3) << 7) + idx_cc[iRow][iColumn & 7] as usize;
                    iChannel = 1;
                    while iChannel < 3 {
                        *pCh[iChannel].add(iPos) = *pCh[iChannel].add(iPosLast);
                        iChannel += 1;
                    }
                    iColumn += 1;
                }
                iRow += 1;
            }
        } else if cfExt == YUV_420 {
            iLast >>= 1;
            iRow = 0;
            while iRow < 8 {
                let iPosLast = ((iLast >> 3) << 6) + idx_cc_420[iRow][iLast & 7] as usize;
                iColumn = iLast + 1;
                while iColumn < (*pSC).cmbWidth * 8 {
                    let iPos = ((iColumn >> 3) << 6) + idx_cc_420[iRow][iColumn & 7] as usize;
                    iChannel = 1;
                    while iChannel < 3 {
                        *pCh[iChannel].add(iPos) = *pCh[iChannel].add(iPosLast);
                        iChannel += 1;
                    }
                    iColumn += 1;
                }
                iRow += 1;
            }
        }
    }
}

/// Original function: `inputMBRowAlpha` at `original/jxrlib/image/encode/strenc.c:1740`.
pub unsafe fn input_mb_row_alpha(pSC: *mut CWMImageStrCodec) -> Int {
    if (*pSC).m_bSecondary == FALSE && !(*pSC).m_pNextSC.is_null() {
        let cShift = if (*(*pSC).m_pNextSC).m_param.bScaledArith != 0 {
            (SHIFTZERO + QPFRACBITS) as usize
        } else {
            0
        };
        let bdExt = (*pSC).WMII.bdBitDepth;
        let iAlphaPos = (*pSC).WMII.cLeadingPadding
            + if (*pSC).WMII.cfColorFormat == CMYK {
                4
            } else {
                3
            };
        let cRow = (*pSC).WMIBI.cLine;
        let cColumn = (*pSC).WMII.cWidth;
        let mut pSrc0 = (*pSC).WMIBI.pv.cast::<U8>();
        let pA = (*(*pSC).m_pNextSC).p1MBbuffer[0];
        let mut iRow: usize;
        let mut iColumn: usize;

        iRow = 0;
        while iRow < 16 {
            if bdExt == BD_8 {
                let cStride = (*pSC).WMII.cBitsPerUnit >> 3;
                let mut pSrc = pSrc0;

                iColumn = 0;
                while iColumn < cColumn {
                    *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                        ((*pSrc.add(iAlphaPos) as PixelI) - (1 << 7)) << cShift;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if bdExt == BD_16 {
                let cStride = ((*pSC).WMII.cBitsPerUnit >> 3) / std::mem::size_of::<U16>();
                let nLenMantissaOrShift = (*(*pSC).m_pNextSC).WMISCP.nLenMantissaOrShift;
                let mut pSrc = pSrc0.cast::<U16>();

                iColumn = 0;
                while iColumn < cColumn {
                    *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                        ((*pSrc.add(iAlphaPos) as PixelI - (1 << 15)) >> nLenMantissaOrShift)
                            << cShift;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if bdExt == BD_16S {
                let cStride = ((*pSC).WMII.cBitsPerUnit >> 3) / std::mem::size_of::<I16>();
                let nLenMantissaOrShift = (*(*pSC).m_pNextSC).WMISCP.nLenMantissaOrShift;
                let mut pSrc = pSrc0.cast::<I16>();

                iColumn = 0;
                while iColumn < cColumn {
                    *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                        (*pSrc.add(iAlphaPos) as PixelI >> nLenMantissaOrShift) << cShift;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if bdExt == BD_16F {
                let cStride = ((*pSC).WMII.cBitsPerUnit >> 3) / std::mem::size_of::<U16>();
                let mut pSrc = pSrc0.cast::<I16>();

                iColumn = 0;
                while iColumn < cColumn {
                    *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                        forward_half(*pSrc.add(iAlphaPos) as PixelI) << cShift;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if bdExt == BD_32S {
                let cStride = ((*pSC).WMII.cBitsPerUnit >> 3) / std::mem::size_of::<I32>();
                let nLenMantissaOrShift = (*(*pSC).m_pNextSC).WMISCP.nLenMantissaOrShift;
                let mut pSrc = pSrc0.cast::<I32>();

                iColumn = 0;
                while iColumn < cColumn {
                    *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                        (*pSrc.add(iAlphaPos) as PixelI >> nLenMantissaOrShift) << cShift;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if bdExt == BD_32F {
                let cStride =
                    ((*pSC).WMII.cBitsPerUnit >> 3) / std::mem::size_of::<libc::c_float>();
                let nLen = (*(*pSC).m_pNextSC).WMISCP.nLenMantissaOrShift;
                let nExpBias = (*(*pSC).m_pNextSC).WMISCP.nExpBias;
                let mut pSrc = pSrc0.cast::<libc::c_float>();

                iColumn = 0;
                while iColumn < cColumn {
                    *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                        float2pixel(*pSrc.add(iAlphaPos), nExpBias, nLen) << cShift;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else {
                return ICERR_ERROR;
            }

            if iRow + 1 < cRow {
                pSrc0 = pSrc0.add((*pSC).WMIBI.cbStride);
            }

            iColumn = cColumn;
            while iColumn < (*pSC).cmbWidth * 16 {
                *pA.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) = *pA
                    .add((((cColumn - 1) >> 4) << 8) + idx_cc[iRow][(cColumn - 1) & 0xf] as usize);
                iColumn += 1;
            }

            iRow += 1;
        }
    }

    ICERR_OK
}

/// Original function: `inputMBRow` at `original/jxrlib/image/encode/strenc.c:1815`.
pub unsafe fn input_mb_row(pSC: *mut CWMImageStrCodec) -> Int {
    let cShift = if (*pSC).m_param.bScaledArith != 0 {
        (SHIFTZERO + QPFRACBITS) as usize
    } else {
        0
    };
    let bdExt = (*pSC).WMII.bdBitDepth;
    let cfExt = (*pSC).WMII.cfColorFormat;
    let cfInt = (*pSC).m_param.cfColorFormat;
    let cPixelStride = ((*pSC).WMII.cBitsPerUnit >> 3) as usize;
    let iRowStride = if cfExt == YUV_420
        || ((*pSC).WMISCP.bYUVData != 0 && (*pSC).m_param.cfColorFormat == YUV_420)
    {
        2
    } else {
        1
    };
    let cRow = (*pSC).WMIBI.cLine;
    let cColumn = (*pSC).WMII.cWidth;
    let iB = if (*pSC).WMII.bRGB != 0 { 2 } else { 0 };
    let iR = 2 - iB;
    let mut pSrc0 = (*pSC).WMIBI.pv.cast::<U8>();
    let nLen = (*pSC).WMISCP.nLenMantissaOrShift;
    let nExpBias = (*pSC).WMISCP.nExpBias;

    let pY = (*pSC).p1MBbuffer[0];
    let mut pU = (*pSC).p1MBbuffer[1];
    let mut pV = (*pSC).p1MBbuffer[2];

    if check_image_buffer(pSC, cColumn, cRow) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*pSC).m_bUVResolutionChange != 0 {
        pU = (*pSC).pResU;
        pV = (*pSC).pResV;
    } else if cfInt == Y_ONLY {
        pU = pY;
        pV = pY;
    }

    let mut iRow = 0usize;
    while iRow < 16 {
        if (*pSC).WMISCP.bYUVData != 0 {
            let mut pSrc = pSrc0.cast::<I32>().add((*pSC).WMII.cLeadingPadding);
            if (*pSC).m_param.cfColorFormat == Y_ONLY
                || (*pSC).m_param.cfColorFormat == YUV_444
                || (*pSC).m_param.cfColorFormat == NCOMPONENT
            {
                let cChannel = (*pSC).m_param.cNumChannels;
                let mut pChannel = [std::ptr::null_mut::<PixelI>(); 16];
                debug_assert!(cChannel <= 16);
                let mut iChannel = 0usize;
                while iChannel < cChannel {
                    pChannel[iChannel & 15] = (*pSC).p1MBbuffer[iChannel & 15];
                    iChannel += 1;
                }
                if (*pSC).m_bUVResolutionChange != 0 {
                    pChannel[1] = (*pSC).pResU;
                    pChannel[2] = (*pSC).pResV;
                }

                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    iChannel = 0;
                    while iChannel < cChannel {
                        *pChannel[iChannel & 15].add(iPos) = *pSrc.add(iChannel & 15) as PixelI;
                        iChannel += 1;
                    }
                    pSrc = pSrc.add(cChannel);
                    iColumn += 1;
                }
            } else if (*pSC).m_param.cfColorFormat == YUV_422 {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    if cfInt != Y_ONLY {
                        let iPos =
                            ((iColumn >> 4) << 7) + idx_cc[iRow][(iColumn >> 1) & 7] as usize;
                        *pU.add(iPos) = *pSrc.add(0) as PixelI;
                        *pV.add(iPos) = *pSrc.add(2) as PixelI;
                    }
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 15] as usize) =
                        *pSrc.add(1) as PixelI;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow][(iColumn + 1) & 15] as usize,
                    ) = *pSrc.add(3) as PixelI;
                    pSrc = pSrc.add(4);
                    iColumn += 2;
                }
            } else if (*pSC).m_param.cfColorFormat == YUV_420 {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    if cfInt != Y_ONLY {
                        let iPos = ((iColumn >> 4) << 6)
                            + idx_cc_420[iRow >> 1][(iColumn >> 1) & 7] as usize;
                        *pU.add(iPos) = *pSrc.add(4) as PixelI;
                        *pV.add(iPos) = *pSrc.add(5) as PixelI;
                    }
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 15] as usize) =
                        *pSrc.add(0) as PixelI;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow][(iColumn + 1) & 15] as usize,
                    ) = *pSrc.add(1) as PixelI;
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow + 1][iColumn & 15] as usize) =
                        *pSrc.add(2) as PixelI;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow + 1][(iColumn + 1) & 15] as usize,
                    ) = *pSrc.add(3) as PixelI;
                    pSrc = pSrc.add(6);
                    iColumn += 2;
                }
            } else {
                debug_assert!(false);
            }
        } else if bdExt == BD_8 {
            let mut pSrc = pSrc0.add((*pSC).WMII.cLeadingPadding);
            let iOffset: PixelI = 128 << cShift;
            if cfExt == CF_RGB {
                debug_assert!((*pSC).m_bSecondary == FALSE);
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let mut r = (*pSrc.add(iR) as PixelI) << cShift;
                    let mut g = (*pSrc.add(1) as PixelI) << cShift;
                    let mut b = (*pSrc.add(iB) as PixelI) << cShift;
                    b -= r;
                    r += ((b + 1) >> 1) - g;
                    g += r >> 1;
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    *pU.add(iPos) = -r;
                    *pV.add(iPos) = b;
                    *pY.add(iPos) = g - iOffset;
                    pSrc = pSrc.add(cPixelStride);
                    iColumn += 1;
                }
            } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                let cChannel = (*pSC).m_param.cNumChannels;
                let mut pChannel = [std::ptr::null_mut::<PixelI>(); 16];
                debug_assert!(cChannel <= 16);
                let mut iChannel = 0usize;
                while iChannel < cChannel {
                    pChannel[iChannel & 15] = (*pSC).p1MBbuffer[iChannel & 15];
                    iChannel += 1;
                }
                if (*pSC).m_bUVResolutionChange != 0 {
                    pChannel[1] = (*pSC).pResU;
                    pChannel[2] = (*pSC).pResV;
                }
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    iChannel = 0;
                    while iChannel < cChannel {
                        *pChannel[iChannel & 15].add(iPos) =
                            ((*pSrc.add(iChannel & 15) as PixelI) << cShift) - iOffset;
                        iChannel += 1;
                    }
                    pSrc = pSrc.add(cPixelStride);
                    iColumn += 1;
                }
            } else if cfExt == CF_RGBE {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let iExp = *pSrc.add(3) as PixelI;
                    let mut r = forward_rgbe(*pSrc.add(0) as PixelI, iExp) << cShift;
                    let mut g = forward_rgbe(*pSrc.add(1) as PixelI, iExp) << cShift;
                    let mut b = forward_rgbe(*pSrc.add(2) as PixelI, iExp) << cShift;
                    b -= r;
                    r += ((b + 1) >> 1) - g;
                    g += r >> 1;
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    *pU.add(iPos) = -r;
                    *pV.add(iPos) = b;
                    *pY.add(iPos) = g;
                    pSrc = pSrc.add(cPixelStride);
                    iColumn += 1;
                }
            } else if cfExt == CMYK {
                let pK = if cfInt == CMYK {
                    (*pSC).p1MBbuffer[3]
                } else {
                    pY
                };
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let mut c = (*pSrc.add(0) as PixelI) << cShift;
                    let mut m = (*pSrc.add(1) as PixelI) << cShift;
                    let mut y = (*pSrc.add(2) as PixelI) << cShift;
                    let mut k = (*pSrc.add(3) as PixelI) << cShift;
                    y -= c;
                    c += ((y + 1) >> 1) - m;
                    m += (c >> 1) - k;
                    k += (m + 1) >> 1;
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    *pU.add(iPos) = c;
                    *pV.add(iPos) = -y;
                    *pK.add(iPos) = k;
                    *pY.add(iPos) = iOffset - m;
                    pSrc = pSrc.add(cPixelStride);
                    iColumn += 1;
                }
            } else if cfExt == YUV_422 {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    if cfInt != Y_ONLY {
                        let iPos =
                            ((iColumn >> 4) << 7) + idx_cc[iRow][(iColumn >> 1) & 7] as usize;
                        *pU.add(iPos) = ((*pSrc.add(0) as PixelI) << cShift) - iOffset;
                        *pV.add(iPos) = ((*pSrc.add(2) as PixelI) << cShift) - iOffset;
                    }
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 15] as usize) =
                        ((*pSrc.add(1) as PixelI) << cShift) - iOffset;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow][(iColumn + 1) & 15] as usize,
                    ) = ((*pSrc.add(3) as PixelI) << cShift) - iOffset;
                    pSrc = pSrc.add(cPixelStride);
                    iColumn += 2;
                }
            } else if cfExt == YUV_420 {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    if cfInt != Y_ONLY {
                        let iPos = ((iColumn >> 4) << 6)
                            + idx_cc_420[iRow >> 1][(iColumn >> 1) & 7] as usize;
                        *pU.add(iPos) = ((*pSrc.add(4) as PixelI) << cShift) - iOffset;
                        *pV.add(iPos) = ((*pSrc.add(5) as PixelI) << cShift) - iOffset;
                    }
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 15] as usize) =
                        ((*pSrc.add(0) as PixelI) << cShift) - iOffset;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow][(iColumn + 1) & 15] as usize,
                    ) = ((*pSrc.add(1) as PixelI) << cShift) - iOffset;
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow + 1][iColumn & 15] as usize) =
                        ((*pSrc.add(2) as PixelI) << cShift) - iOffset;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow + 1][(iColumn + 1) & 15] as usize,
                    ) = ((*pSrc.add(3) as PixelI) << cShift) - iOffset;
                    pSrc = pSrc.add(cPixelStride);
                    iColumn += 2;
                }
            } else {
                debug_assert!(false);
            }
        } else if bdExt == BD_16 {
            let mut pSrc = pSrc0.cast::<U16>().add((*pSC).WMII.cLeadingPadding);
            let cStride = cPixelStride / std::mem::size_of::<U16>();
            let iOffset: PixelI = ((1 << 15) >> nLen) << cShift;
            if cfExt == CF_RGB {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let mut r = ((*pSrc.add(0) as PixelI) >> nLen) << cShift;
                    let mut g = ((*pSrc.add(1) as PixelI) >> nLen) << cShift;
                    let mut b = ((*pSrc.add(2) as PixelI) >> nLen) << cShift;
                    b -= r;
                    r += ((b + 1) >> 1) - g;
                    g += r >> 1;
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    *pU.add(iPos) = -r;
                    *pV.add(iPos) = b;
                    *pY.add(iPos) = g - iOffset;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                let cChannel = (*pSC).WMISCP.cChannel as usize;
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    let mut iChannel = 0usize;
                    while iChannel < cChannel {
                        *(*pSC).p1MBbuffer[iChannel].add(iPos) =
                            (((*pSrc.add(iChannel) as PixelI) >> nLen) << cShift) - iOffset;
                        iChannel += 1;
                    }
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if cfExt == CMYK {
                let pK = if cfInt == CMYK {
                    (*pSC).p1MBbuffer[3]
                } else {
                    pY
                };
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    let mut c = ((*pSrc.add(0) as PixelI) >> nLen) << cShift;
                    let mut m = ((*pSrc.add(1) as PixelI) >> nLen) << cShift;
                    let mut y = ((*pSrc.add(2) as PixelI) >> nLen) << cShift;
                    let mut k = ((*pSrc.add(3) as PixelI) >> nLen) << cShift;
                    y -= c;
                    c += ((y + 1) >> 1) - m;
                    m += (c >> 1) - k;
                    k += (m + 1) >> 1;
                    let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                    *pU.add(iPos) = c;
                    *pV.add(iPos) = -y;
                    *pK.add(iPos) = k;
                    *pY.add(iPos) = iOffset - m;
                    pSrc = pSrc.add(cStride);
                    iColumn += 1;
                }
            } else if cfExt == YUV_422 {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    if cfInt != Y_ONLY {
                        let iPos =
                            ((iColumn >> 4) << 7) + idx_cc[iRow][(iColumn >> 1) & 7] as usize;
                        *pU.add(iPos) = ((*pSrc.add(0) as PixelI) << cShift) - iOffset;
                        *pV.add(iPos) = ((*pSrc.add(2) as PixelI) << cShift) - iOffset;
                    }
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 15] as usize) =
                        ((*pSrc.add(1) as PixelI) << cShift) - iOffset;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow][(iColumn + 1) & 15] as usize,
                    ) = ((*pSrc.add(3) as PixelI) << cShift) - iOffset;
                    pSrc = pSrc.add(cStride);
                    iColumn += 2;
                }
            } else if cfExt == YUV_420 {
                let mut iColumn = 0usize;
                while iColumn < cColumn {
                    if cfInt != Y_ONLY {
                        let iPos = ((iColumn >> 4) << 6)
                            + idx_cc_420[iRow >> 1][(iColumn >> 1) & 7] as usize;
                        *pU.add(iPos) = ((*pSrc.add(4) as PixelI) << cShift) - iOffset;
                        *pV.add(iPos) = ((*pSrc.add(5) as PixelI) << cShift) - iOffset;
                    }
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 15] as usize) =
                        ((*pSrc.add(0) as PixelI) << cShift) - iOffset;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow][(iColumn + 1) & 15] as usize,
                    ) = ((*pSrc.add(1) as PixelI) << cShift) - iOffset;
                    *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow + 1][iColumn & 15] as usize) =
                        ((*pSrc.add(2) as PixelI) << cShift) - iOffset;
                    *pY.add(
                        (((iColumn + 1) >> 4) << 8) + idx_cc[iRow + 1][(iColumn + 1) & 15] as usize,
                    ) = ((*pSrc.add(3) as PixelI) << cShift) - iOffset;
                    pSrc = pSrc.add(cStride);
                    iColumn += 2;
                }
            } else {
                debug_assert!(false);
            }
        } else if bdExt == BD_16S
            || bdExt == BD_16F
            || bdExt == BD_32
            || bdExt == BD_32S
            || bdExt == BD_32F
        {
            if bdExt == BD_16S {
                let mut pSrc = pSrc0.cast::<I16>().add((*pSC).WMII.cLeadingPadding);
                let cStride = cPixelStride / std::mem::size_of::<I16>();
                if cfExt == CF_RGB {
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let mut r = ((*pSrc.add(0) as PixelI) >> nLen) << cShift;
                        let mut g = ((*pSrc.add(1) as PixelI) >> nLen) << cShift;
                        let mut b = ((*pSrc.add(2) as PixelI) >> nLen) << cShift;
                        b -= r;
                        r += ((b + 1) >> 1) - g;
                        g += r >> 1;
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        *pU.add(iPos) = -r;
                        *pV.add(iPos) = b;
                        *pY.add(iPos) = g;
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                    let cChannel = (*pSC).WMISCP.cChannel as usize;
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        let mut iChannel = 0usize;
                        while iChannel < cChannel {
                            *(*pSC).p1MBbuffer[iChannel].add(iPos) =
                                ((*pSrc.add(iChannel) as PixelI) >> nLen) << cShift;
                            iChannel += 1;
                        }
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else if cfExt == CMYK {
                    let pK = if cfInt == CMYK {
                        (*pSC).p1MBbuffer[3]
                    } else {
                        pY
                    };
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let mut c = ((*pSrc.add(0) as PixelI) >> nLen) << cShift;
                        let mut m = ((*pSrc.add(1) as PixelI) >> nLen) << cShift;
                        let mut y = ((*pSrc.add(2) as PixelI) >> nLen) << cShift;
                        let mut k = ((*pSrc.add(3) as PixelI) >> nLen) << cShift;
                        y -= c;
                        c += ((y + 1) >> 1) - m;
                        m += (c >> 1) - k;
                        k += (m + 1) >> 1;
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        *pU.add(iPos) = c;
                        *pV.add(iPos) = -y;
                        *pK.add(iPos) = k;
                        *pY.add(iPos) = -m;
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else {
                    debug_assert!(false);
                }
            } else if bdExt == BD_16F {
                let mut pSrc = pSrc0.cast::<I16>().add((*pSC).WMII.cLeadingPadding);
                let cStride = cPixelStride / std::mem::size_of::<U16>();
                if cfExt == CF_RGB {
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let mut r = forward_half(*pSrc.add(0) as PixelI) << cShift;
                        let mut g = forward_half(*pSrc.add(1) as PixelI) << cShift;
                        let mut b = forward_half(*pSrc.add(2) as PixelI) << cShift;
                        b -= r;
                        r += ((b + 1) >> 1) - g;
                        g += r >> 1;
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        *pU.add(iPos) = -r;
                        *pV.add(iPos) = b;
                        *pY.add(iPos) = g;
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                    let cChannel = (*pSC).WMISCP.cChannel as usize;
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        let mut iChannel = 0usize;
                        while iChannel < cChannel {
                            *(*pSC).p1MBbuffer[iChannel].add(iPos) =
                                forward_half(*pSrc.add(iChannel) as PixelI) << cShift;
                            iChannel += 1;
                        }
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else {
                    debug_assert!(false);
                }
            } else if bdExt == BD_32 {
                let mut pSrc = pSrc0.cast::<U32>().add((*pSC).WMII.cLeadingPadding);
                let cStride = cPixelStride / std::mem::size_of::<U32>();
                let iOffset: PixelI = (((1_i64 << 31) >> nLen) as PixelI) << cShift;
                if cfExt == CF_RGB {
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let mut r = ((*pSrc.add(0) as PixelI) >> nLen) << cShift;
                        let mut g = ((*pSrc.add(1) as PixelI) >> nLen) << cShift;
                        let mut b = ((*pSrc.add(2) as PixelI) >> nLen) << cShift;
                        b -= r;
                        r += ((b + 1) >> 1) - g;
                        g += r >> 1;
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        *pU.add(iPos) = -r;
                        *pV.add(iPos) = b;
                        *pY.add(iPos) = g - iOffset;
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                    let cChannel = (*pSC).WMISCP.cChannel as usize;
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        let mut iChannel = 0usize;
                        while iChannel < cChannel {
                            *(*pSC).p1MBbuffer[iChannel].add(iPos) =
                                ((*pSrc.add(iChannel) as PixelI) >> nLen) << cShift;
                            iChannel += 1;
                        }
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else {
                    debug_assert!(false);
                }
            } else if bdExt == BD_32S {
                let mut pSrc = pSrc0.cast::<I32>().add((*pSC).WMII.cLeadingPadding);
                let cStride = cPixelStride / std::mem::size_of::<I32>();
                if cfExt == CF_RGB {
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let mut r = ((*pSrc.add(0) as PixelI) >> nLen) << cShift;
                        let mut g = ((*pSrc.add(1) as PixelI) >> nLen) << cShift;
                        let mut b = ((*pSrc.add(2) as PixelI) >> nLen) << cShift;
                        b -= r;
                        r += ((b + 1) >> 1) - g;
                        g += r >> 1;
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        *pU.add(iPos) = -r;
                        *pV.add(iPos) = b;
                        *pY.add(iPos) = g;
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                    let cChannel = (*pSC).WMISCP.cChannel as usize;
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        let mut iChannel = 0usize;
                        while iChannel < cChannel {
                            *(*pSC).p1MBbuffer[iChannel].add(iPos) =
                                ((*pSrc.add(iChannel) as PixelI) >> nLen) << cShift;
                            iChannel += 1;
                        }
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else {
                    debug_assert!(false);
                }
            } else {
                let mut pSrc = pSrc0
                    .cast::<libc::c_float>()
                    .add((*pSC).WMII.cLeadingPadding);
                let cStride = cPixelStride / std::mem::size_of::<libc::c_float>();
                if cfExt == CF_RGB {
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let mut r = float2pixel(*pSrc.add(0), nExpBias, nLen) << cShift;
                        let mut g = float2pixel(*pSrc.add(1), nExpBias, nLen) << cShift;
                        let mut b = float2pixel(*pSrc.add(2), nExpBias, nLen) << cShift;
                        b -= r;
                        r += ((b + 1) >> 1) - g;
                        g += r >> 1;
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        *pU.add(iPos) = -r;
                        *pV.add(iPos) = b;
                        *pY.add(iPos) = g;
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else if cfExt == Y_ONLY || cfExt == YUV_444 || cfExt == NCOMPONENT {
                    let cChannel = (*pSC).WMISCP.cChannel as usize;
                    let mut iColumn = 0usize;
                    while iColumn < cColumn {
                        let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                        let mut iChannel = 0usize;
                        while iChannel < cChannel {
                            *(*pSC).p1MBbuffer[iChannel].add(iPos) =
                                float2pixel(*pSrc.add(iChannel), nExpBias, nLen) << cShift;
                            iChannel += 1;
                        }
                        pSrc = pSrc.add(cStride);
                        iColumn += 1;
                    }
                } else {
                    debug_assert!(false);
                }
            }
        } else if bdExt == BD_5 {
            let mut pSrc = pSrc0;
            let iOffset: PixelI = 16 << cShift;
            debug_assert!(cfExt == CF_RGB);
            let mut iColumn = 0usize;
            while iColumn < cColumn {
                let mut r = *pSrc.add(0) as PixelI;
                let mut g = *pSrc.add(1) as PixelI;
                let mut b = ((g >> 2) & 0x1f) << cShift;
                g = ((r >> 5) + ((g & 3) << 3)) << cShift;
                r = (r & 0x1f) << cShift;
                b -= r;
                r += ((b + 1) >> 1) - g;
                g += r >> 1;
                let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                *pU.add(iPos) = -r;
                *pV.add(iPos) = b;
                *pY.add(iPos) = g - iOffset;
                pSrc = pSrc.add(cPixelStride);
                iColumn += 1;
            }
        } else if bdExt == BD_565 {
            let mut pSrc = pSrc0;
            let iOffset: PixelI = 32 << cShift;
            debug_assert!(cfExt == CF_RGB);
            let mut iColumn = 0usize;
            while iColumn < cColumn {
                let mut r = *pSrc.add(0) as PixelI;
                let mut g = *pSrc.add(1) as PixelI;
                let mut b = (g >> 3) << (cShift + 1);
                g = ((r >> 5) + ((g & 7) << 3)) << cShift;
                r = (r & 0x1f) << (cShift + 1);
                b -= r;
                r += ((b + 1) >> 1) - g;
                g += r >> 1;
                let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                *pU.add(iPos) = -r;
                *pV.add(iPos) = b;
                *pY.add(iPos) = g - iOffset;
                pSrc = pSrc.add(cPixelStride);
                iColumn += 1;
            }
        } else if bdExt == BD_10 {
            let mut pSrc = pSrc0;
            let iOffset: PixelI = 512 << cShift;
            debug_assert!(cfExt == CF_RGB);
            let mut iColumn = 0usize;
            while iColumn < cColumn {
                let mut r = *pSrc.add(0) as PixelI;
                let mut g = *pSrc.add(1) as PixelI;
                let mut b = *pSrc.add(2) as PixelI;
                r = (r + ((g & 3) << 8)) << cShift;
                g = ((g >> 2) + ((b & 0xf) << 6)) << cShift;
                b = ((b >> 4) + ((*pSrc.add(3) as PixelI & 0x3f) << 4)) << cShift;
                b -= r;
                r += ((b + 1) >> 1) - g;
                g += r >> 1;
                let iPos = ((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize;
                *pU.add(iPos) = -r;
                *pV.add(iPos) = b;
                *pY.add(iPos) = g - iOffset;
                pSrc = pSrc.add(cPixelStride);
                iColumn += 1;
            }
        } else if bdExt == BD_1 {
            debug_assert!(cfExt == Y_ONLY);
            let mut iColumn = 0usize;
            while iColumn < cColumn {
                *pY.add(((iColumn >> 4) << 8) + idx_cc[iRow][iColumn & 0xf] as usize) =
                    (((*pSC).WMISCP.bBlackWhite
                        + ((*pSrc0.add(iColumn >> 3) as Int) >> (7 - (iColumn & 7))))
                        & 1)
                        << cShift;
                iColumn += 1;
            }
        }

        if iRow + iRowStride < cRow {
            pSrc0 = pSrc0.add((*pSC).WMIBI.cbStride);
        }
        iRow += iRowStride;
    }

    pad_horizontally(pSC);

    if (*pSC).m_bUVResolutionChange != 0 {
        downsample_uv(pSC);
    }

    if (*pSC).WMISCP.uAlphaMode == 3 && input_mb_row_alpha(pSC) != ICERR_OK {
        return ICERR_ERROR;
    }

    ICERR_OK
}
