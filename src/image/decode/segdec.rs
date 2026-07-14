// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::adapthuff::adapt_discriminant;
use crate::image::sys::common::{CAdaptiveHuffman, CONTEXTX, CTDC, MAXTOTAL};
use crate::image::sys::image::{gSignificantRunBin, gSignificantRunFixedLength, update_model_mb};
use crate::image::sys::strcodec::{
    blk_offset, blk_offset_uv, blk_offset_uv_422, byteswap_ulong, dct_index,
    peek_bit16 as sys_peek_bit16, read_is, tagBitIOInfo, CAdaptiveScan, CCodingContext,
    CWMImageStrCodec, MAX_CHANNELS,
};
use crate::image::sys::windowsmediaphoto::{
    FREQUENCY, SB_DC_ONLY, SB_NO_FLEXBITS, SB_NO_HIGHPASS, SPATIAL,
};
use crate::jxrgluelib::jxrglue::{CMYK, NCOMPONENT, YUV_420, YUV_422, YUV_444, Y_ONLY};
use crate::{Bool, CccOpaque, CccTodo, Int, PixelI, I16, I32, ICERR_ERROR, ICERR_OK, U32, U8};

use super::str_pred_quant_dec::pred_cbp_dec;

pub const HUFFMAN_DECODE_ROOT_BITS_LOG: Int = 3;
pub const HUFFMAN_DECODE_ROOT_BITS: U32 = 5;

/// Original function: `_load4` at `original/jxrlib/image/decode/segdec.c:55`.
/// Rust identifier adjusted from original name `_load4`.
pub unsafe fn load4(pv: *const libc::c_void) -> U32 {
    #[cfg(target_endian = "big")]
    {
        std::ptr::read_unaligned(pv.cast::<U32>())
    }
    #[cfg(not(target_endian = "big"))]
    {
        byteswap_ulong(std::ptr::read_unaligned(pv.cast::<U32>()))
    }
}

/// Original function: `_peekBit16` at `original/jxrlib/image/decode/segdec.c:71`.
/// Rust identifier adjusted from original name `_peekBit16`.
pub unsafe fn peek_bit16(pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    debug_assert!(cBits <= 16);
    (*pIO)
        .uiAccumulator
        .wrapping_shr(32_u32.wrapping_sub(cBits))
}

/// Original function: `_flushBit16` at `original/jxrlib/image/decode/segdec.c:78`.
/// Rust identifier adjusted from original name `_flushBit16`.
pub unsafe fn flush_bit16(pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    debug_assert!(cBits <= 16);
    debug_assert_eq!((*pIO).iMask & 1, 0);
    (*pIO).cBitsUsed = (*pIO).cBitsUsed.wrapping_add(cBits);
    (*pIO).pbCurrent = (((*pIO).pbCurrent.add(((*pIO).cBitsUsed >> 3) as usize) as isize)
        & ((*pIO).iMask as isize)) as *mut U8;
    (*pIO).cBitsUsed &= 16 - 1;
    (*pIO).uiAccumulator =
        load4((*pIO).pbCurrent.cast::<libc::c_void>()).wrapping_shl((*pIO).cBitsUsed);
    0
}

/// Original function: `_getBit16` at `original/jxrlib/image/decode/segdec.c:83`.
/// Rust identifier adjusted from original name `_getBit16`.
pub unsafe fn get_bit16(pIO: *mut tagBitIOInfo, cBits: U32) -> U32 {
    let uiRet = peek_bit16(pIO, cBits);
    flush_bit16(pIO, cBits);
    uiRet
}

/// Original function: `getHuff` at `original/jxrlib/image/decode/segdec.c:95`.
pub unsafe fn get_huff(pDecodeTable: *const I16, pIO: *mut tagBitIOInfo) -> Int {
    let mut iSymbol: Int =
        *pDecodeTable.add(sys_peek_bit16(pIO, HUFFMAN_DECODE_ROOT_BITS) as usize) as Int;

    crate::image::sys::strcodec::flush_bit16(
        pIO,
        if iSymbol < 0 {
            HUFFMAN_DECODE_ROOT_BITS
        } else {
            (iSymbol & ((1 << HUFFMAN_DECODE_ROOT_BITS_LOG) - 1)) as U32
        },
    );
    let mut iSymbolHuff = iSymbol >> HUFFMAN_DECODE_ROOT_BITS_LOG;

    if iSymbolHuff < 0 {
        iSymbolHuff = iSymbol;
        loop {
            iSymbol = *pDecodeTable.add(
                (iSymbolHuff + (1 << 15) + crate::image::sys::strcodec::get_bit16(pIO, 1) as Int)
                    as usize,
            ) as Int;
            iSymbolHuff = iSymbol;
            if iSymbolHuff >= 0 {
                break;
            }
        }
    }

    iSymbolHuff
}

/// Original function: `_getBool16` at `original/jxrlib/image/decode/segdec.c:111`.
/// Rust identifier adjusted from original name `_getBool16`.
pub unsafe fn get_bool16(pIO: *mut tagBitIOInfo) -> U32 {
    let uiRet = (*pIO).uiAccumulator >> 31;
    (*pIO).cBitsUsed += 1;
    if (*pIO).cBitsUsed < 16 {
        (*pIO).uiAccumulator <<= 1;
    } else {
        (*pIO).pbCurrent = (((*pIO).pbCurrent.add(((*pIO).cBitsUsed >> 3) as usize) as isize)
            & ((*pIO).iMask as isize)) as *mut U8;
        (*pIO).cBitsUsed &= 16 - 1;
        (*pIO).uiAccumulator =
            load4((*pIO).pbCurrent.cast::<libc::c_void>()).wrapping_shl((*pIO).cBitsUsed);
    }
    uiRet
}

/// Original function: `_getSign` at `original/jxrlib/image/decode/segdec.c:128`.
/// Rust identifier adjusted from original name `_getSign`.
pub unsafe fn get_sign(pIO: *mut tagBitIOInfo) -> I32 {
    let uiRet = ((*pIO).uiAccumulator as I32) >> 31;
    (*pIO).cBitsUsed += 1;
    if (*pIO).cBitsUsed < 16 {
        (*pIO).uiAccumulator <<= 1;
    } else {
        (*pIO).pbCurrent = (((*pIO).pbCurrent.add(((*pIO).cBitsUsed >> 3) as usize) as isize)
            & ((*pIO).iMask as isize)) as *mut U8;
        (*pIO).cBitsUsed &= 16 - 1;
        (*pIO).uiAccumulator =
            load4((*pIO).pbCurrent.cast::<libc::c_void>()).wrapping_shl((*pIO).cBitsUsed);
    }
    uiRet
}

/// Original function: `_getBit16s` at `original/jxrlib/image/decode/segdec.c:150`.
/// Rust identifier adjusted from original name `_getBit16s`.
pub unsafe fn get_bit16s(pIO: *mut tagBitIOInfo, cBits: U32) -> I32 {
    let mut iRet = peek_bit16(pIO, cBits + 1) as I32;
    iRet = ((iRet >> 1) ^ (-(iRet & 1))) + (iRet & 1);
    flush_bit16(pIO, cBits + (iRet != 0) as U32);
    iRet
}

/// Original function: `_getHuffShort` at `original/jxrlib/image/decode/segdec.c:161`.
/// Rust identifier adjusted from original name `_getHuffShort`.
pub unsafe fn get_huff_short(pDecodeTable: *const I16, pIO: *mut tagBitIOInfo) -> Int {
    let iSymbol = *pDecodeTable.add(peek_bit16(pIO, HUFFMAN_DECODE_ROOT_BITS) as usize) as Int;
    debug_assert!(iSymbol >= 0);
    crate::image::sys::strcodec::flush_bit16(
        pIO,
        (iSymbol & ((1 << HUFFMAN_DECODE_ROOT_BITS_LOG) - 1)) as U32,
    );
    iSymbol >> HUFFMAN_DECODE_ROOT_BITS_LOG
}

/// Original function: `AdaptDecFixed` at `original/jxrlib/image/decode/segdec.c:172`.
pub unsafe fn adapt_dec_fixed(p_ah: *mut CAdaptiveHuffman) -> Int {
    adapt_discriminant(p_ah);
    ICERR_OK
}

/// Original function: `DecodeCBP` at `original/jxrlib/image/decode/segdec.c:181`.
pub unsafe fn decode_cbp(p_sc: *mut CWMImageStrCodec, p_context: *mut CCodingContext) {
    let p_io = (*p_context).m_pIOAC;
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channel = if cf == NCOMPONENT || cf == CMYK {
        (*p_sc).m_param.cNumChannels as Int
    } else {
        1
    };
    let p_ah_cbp = (*p_context).m_pAdaptHuffCBPCY;
    let p_ah_cbp1 = (*p_context).m_pAdaptHuffCBPCY1;
    let p_ahex1 = (*p_context).m_pAHexpt[1];

    read_is(p_sc, p_io);

    let mut i = 0;
    while i < i_channel {
        let mut i_cbpcy = 0;
        let mut i_cbpcu = 0;
        let mut i_cbpcv = 0;
        let mut i_num_cbp = get_huff_short((*p_ah_cbp1).m_hufDecTable, p_io);
        (*p_ah_cbp1).m_iDiscriminant += *(*p_ah_cbp1).m_pDelta.add(i_num_cbp as usize);

        match i_num_cbp {
            2 => {
                i_num_cbp = get_bit16(p_io, 2) as Int;
                if i_num_cbp == 0 {
                    i_num_cbp = 3;
                } else if i_num_cbp == 1 {
                    i_num_cbp = 5;
                } else {
                    let a_tab: [Int; 4] = [6, 9, 10, 12];
                    i_num_cbp = a_tab[(i_num_cbp * 2 + get_bool16(p_io) as Int - 4) as usize];
                }
            }
            1 => {
                i_num_cbp = 1 << get_bit16(p_io, 2);
            }
            3 => {
                i_num_cbp = 0xf ^ (1 << get_bit16(p_io, 2));
            }
            4 => {
                i_num_cbp = 0xf;
            }
            _ => {}
        }

        let mut i_block = 0;
        while i_block < 4 {
            if (i_num_cbp & (1 << i_block)) != 0 {
                let g_flc0: [U32; 6] = [0, 2, 1, 2, 2, 0];
                let g_off0: [U32; 6] = [0, 4, 2, 8, 12, 1];
                let g_out0: [U32; 16] = [0, 15, 3, 12, 1, 2, 4, 8, 5, 6, 9, 10, 7, 11, 13, 14];
                let mut i_num_block_cbp = get_huff((*p_ah_cbp).m_hufDecTable, p_io);
                let mut val = i_num_block_cbp as U32 + 1;

                (*p_ah_cbp).m_iDiscriminant += *(*p_ah_cbp).m_pDelta.add(i_num_block_cbp as usize);
                i_num_block_cbp = 0;

                if val >= 6 {
                    if get_bool16(p_io) != 0 {
                        i_num_block_cbp = 0x10;
                    } else if get_bool16(p_io) != 0 {
                        i_num_block_cbp = 0x20;
                    } else {
                        i_num_block_cbp = 0x30;
                    }
                    if val == 9 {
                        if get_bool16(p_io) != 0 {
                        } else if get_bool16(p_io) != 0 {
                            val = 10;
                        } else {
                            val = 11;
                        }
                    }
                    val -= 6;
                }
                let mut i_code1 = g_off0[val as usize];
                if g_flc0[val as usize] != 0 {
                    i_code1 += get_bit16(p_io, g_flc0[val as usize]);
                }
                i_num_block_cbp += g_out0[i_code1 as usize] as Int;

                if cf == YUV_444 {
                    i_cbpcy |= (i_num_block_cbp & 0xf) << (i_block * 4);
                    let mut k = 0;
                    while k < 2 {
                        let b_is_chroma = (i_num_block_cbp >> (k + 4)) & 0x01;
                        if b_is_chroma != 0 {
                            let mut i_code = get_huff_short((*p_ahex1).m_hufDecTable, p_io);
                            match i_code {
                                1 => {
                                    i_code = get_bit16(p_io, 2) as Int;
                                    if i_code == 0 {
                                        i_code = 3;
                                    } else if i_code == 1 {
                                        i_code = 5;
                                    } else {
                                        let a_tab: [Int; 4] = [6, 9, 10, 12];
                                        i_code = a_tab
                                            [(i_code * 2 + get_bool16(p_io) as Int - 4) as usize];
                                    }
                                }
                                0 => {
                                    i_code = 1 << get_bit16(p_io, 2);
                                }
                                2 => {
                                    i_code = 0xf ^ (1 << get_bit16(p_io, 2));
                                }
                                3 => {
                                    i_code = 0xf;
                                }
                                _ => {}
                            }
                            if k == 0 {
                                i_cbpcu |= i_code << (i_block * 4);
                            } else {
                                i_cbpcv |= i_code << (i_block * 4);
                            }
                        }
                        k += 1;
                    }
                } else if cf == YUV_420 {
                    i_cbpcy |= (i_num_block_cbp & 0xf) << (i_block * 4);
                    i_cbpcu |= ((i_num_block_cbp >> 4) & 0x1) << i_block;
                    i_cbpcv |= ((i_num_block_cbp >> 5) & 0x1) << i_block;
                } else if cf == YUV_422 {
                    i_cbpcy |= (i_num_block_cbp & 0xf) << (i_block * 4);
                    let mut k = 0;
                    while k < 2 {
                        let mut i_code = 5;
                        let i_shift: [Int; 4] = [0, 1, 4, 5];
                        if ((i_num_block_cbp >> (k + 4)) & 0x01) != 0 {
                            if get_bool16(p_io) != 0 {
                                i_code = 1;
                            } else if get_bool16(p_io) != 0 {
                                i_code = 4;
                            }
                            i_code <<= i_shift[i_block as usize];
                            if k == 0 {
                                i_cbpcu |= i_code;
                            } else {
                                i_cbpcv |= i_code;
                            }
                        }
                        k += 1;
                    }
                } else {
                    i_cbpcy |= i_num_block_cbp << (i_block * 4);
                }
            }
            i_block += 1;
        }

        (*p_sc).MBInfo.iDiffCBP[i as usize] = i_cbpcy;
        if cf == YUV_420 || cf == YUV_444 || cf == YUV_422 {
            (*p_sc).MBInfo.iDiffCBP[1] = i_cbpcu;
            (*p_sc).MBInfo.iDiffCBP[2] = i_cbpcv;
        }
        i += 1;
    }
}

/// Original function: `DecodeSignificantRun` at `original/jxrlib/image/decode/segdec.c:356`.
pub unsafe fn decode_significant_run(
    iMaxRun: Int,
    pAHexpt: *mut CAdaptiveHuffman,
    pIO: *mut tagBitIOInfo,
) -> Int {
    let aRemap: [Int; 15] = [1, 2, 3, 5, 7, 1, 2, 3, 5, 7, 1, 2, 3, 4, 5];
    let iBin = gSignificantRunBin[iMaxRun as usize];

    if iMaxRun < 5 {
        if iMaxRun == 1 {
            return 1;
        } else if get_bool16(pIO) != 0 {
            return 1;
        } else if iMaxRun == 2 || get_bool16(pIO) != 0 {
            return 2;
        } else if iMaxRun == 3 || get_bool16(pIO) != 0 {
            return 3;
        }
        return 4;
    }

    let mut iIndex = get_huff_short((*pAHexpt).m_hufDecTable, pIO);
    iIndex += iBin * 5;
    let mut iRun = aRemap[iIndex as usize];
    let iFLC = gSignificantRunFixedLength[iIndex as usize];
    if iFLC != 0 {
        iRun += get_bit16(pIO, iFLC as U32) as Int;
    }
    iRun
}

/// Original function: `DecodeFirstIndex` at `original/jxrlib/image/decode/segdec.c:392`.
pub unsafe fn decode_first_index(
    pIndex: *mut Int,
    pAHexpt: *mut CAdaptiveHuffman,
    pIO: *mut tagBitIOInfo,
) {
    let iIndex = get_huff((*pAHexpt).m_hufDecTable, pIO);
    (*pAHexpt).m_iDiscriminant = (*pAHexpt)
        .m_iDiscriminant
        .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
    (*pAHexpt).m_iDiscriminant1 = (*pAHexpt)
        .m_iDiscriminant1
        .wrapping_add(*(*pAHexpt).m_pDelta1.add(iIndex as usize));
    *pIndex = iIndex;
}

/// Original function: `DecodeIndex` at `original/jxrlib/image/decode/segdec.c:407`.
pub unsafe fn decode_index(
    pIndex: *mut Int,
    iLoc: Int,
    pAHexpt: *mut CAdaptiveHuffman,
    pIO: *mut tagBitIOInfo,
) {
    let iIndex: Int;
    if iLoc < 15 {
        iIndex = get_huff_short((*pAHexpt).m_hufDecTable, pIO);
        (*pAHexpt).m_iDiscriminant = (*pAHexpt)
            .m_iDiscriminant
            .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
        (*pAHexpt).m_iDiscriminant1 = (*pAHexpt)
            .m_iDiscriminant1
            .wrapping_add(*(*pAHexpt).m_pDelta1.add(iIndex as usize));
        *pIndex = iIndex;
    } else if iLoc == 15 {
        if get_bool16(pIO) == 0 {
            iIndex = 0;
        } else if get_bool16(pIO) == 0 {
            iIndex = 2;
        } else {
            iIndex = 1 + 2 * get_bool16(pIO) as Int;
        }
        *pIndex = iIndex;
    } else {
        let iSL = get_bit16(pIO, 1) as Int;
        *pIndex = iSL;
    }
}

/// Original function: `DecodeBlock` at `original/jxrlib/image/decode/segdec.c:436`.
pub unsafe fn decode_block(
    bChroma: Bool,
    aLocalCoef: *mut Int,
    pAHexpt: *mut *mut CAdaptiveHuffman,
    iContextOffset: Int,
    pIO: *mut tagBitIOInfo,
    mut iLocation: Int,
) -> Int {
    let mut iIndex: Int = 0;
    let mut iNumNonzero: Int = 1;
    let pAH1 = pAHexpt.add((iContextOffset + bChroma * 3) as usize);

    decode_first_index(std::ptr::addr_of_mut!(iIndex), *pAH1.add(0), pIO);
    let mut iSR = iIndex & 1;
    let mut iSRn = iIndex >> 2;

    let mut iCont = iSR & iSRn;
    let mut iSign = get_sign(pIO);

    if (iIndex & 2) != 0 {
        *aLocalCoef.add(1) = (decode_significant_abs_level(
            *pAHexpt.add((6 + iContextOffset + iCont) as usize),
            pIO,
        ) ^ iSign)
            - iSign;
    } else {
        *aLocalCoef.add(1) = 1 | iSign;
    }
    *aLocalCoef.add(0) = 0;
    if iSR == 0 {
        *aLocalCoef.add(0) = decode_significant_run(15 - iLocation, *pAHexpt.add(0), pIO);
    }
    iLocation += *aLocalCoef.add(0) + 1;

    while iSRn != 0 {
        iSR = iSRn & 1;
        *aLocalCoef.add((iNumNonzero * 2) as usize) = 0;
        if iSR == 0 {
            *aLocalCoef.add((iNumNonzero * 2) as usize) =
                decode_significant_run(15 - iLocation, *pAHexpt.add(0), pIO);
        }
        iLocation += *aLocalCoef.add((iNumNonzero * 2) as usize) + 1;
        decode_index(
            std::ptr::addr_of_mut!(iIndex),
            iLocation,
            *pAH1.add((iCont + 1) as usize),
            pIO,
        );
        iSRn = iIndex >> 1;

        debug_assert!(iSRn >= 0 && iSRn < 3);
        iCont &= iSRn;
        iSign = get_sign(pIO);

        if (iIndex & 1) != 0 {
            *aLocalCoef.add((iNumNonzero * 2 + 1) as usize) = (decode_significant_abs_level(
                *pAHexpt.add((6 + iContextOffset + iCont) as usize),
                pIO,
            ) ^ iSign)
                - iSign;
        } else {
            *aLocalCoef.add((iNumNonzero * 2 + 1) as usize) = 1 | iSign;
        }
        iNumNonzero += 1;
    }
    iNumNonzero
}

/// Original function: `DecodeBlockHighpass` at `original/jxrlib/image/decode/segdec.c:491`.
pub unsafe fn decode_block_highpass(
    bChroma: Bool,
    pAHexpt: *mut *mut CAdaptiveHuffman,
    pIO: *mut tagBitIOInfo,
    iQP: Int,
    pCoef: *mut Int,
    pScan: *mut CAdaptiveScan,
) -> Int {
    let iContextOffset = CTDC + CONTEXTX;
    let mut iLoc: U32 = 1;
    let mut iIndex: Int = 0;
    let mut iNumNonzero: Int = 1;
    let pAH1 = pAHexpt.add((iContextOffset + bChroma * 3) as usize);

    decode_first_index(std::ptr::addr_of_mut!(iIndex), *pAH1.add(0), pIO);
    let mut iSR = iIndex & 1;
    let mut iSRn = iIndex >> 2;

    let mut iCont = iSR & iSRn;
    let mut iSign = get_sign(pIO);

    let mut iLevel = (iQP ^ iSign) - iSign;
    if (iIndex & 2) != 0 {
        iLevel *=
            decode_significant_abs_level(*pAHexpt.add((6 + iContextOffset + iCont) as usize), pIO);
    }
    if iSR == 0 {
        iLoc += decode_significant_run(15 - iLoc as Int, *pAHexpt.add(0), pIO) as U32;
    }
    iLoc &= 0xf;
    *pCoef.add((*pScan.add(iLoc as usize)).uScan as usize) = iLevel;
    (*pScan.add(iLoc as usize)).uTotal = (*pScan.add(iLoc as usize)).uTotal.wrapping_add(1);
    if iLoc != 0 && (*pScan.add(iLoc as usize)).uTotal > (*pScan.add(iLoc as usize - 1)).uTotal {
        let cTemp = *pScan.add(iLoc as usize);
        *pScan.add(iLoc as usize) = *pScan.add(iLoc as usize - 1);
        *pScan.add(iLoc as usize - 1) = cTemp;
    }
    iLoc = (iLoc + 1) & 0xf;

    while iSRn != 0 {
        iSR = iSRn & 1;
        if iSR == 0 {
            iLoc += decode_significant_run(15 - iLoc as Int, *pAHexpt.add(0), pIO) as U32;
            if iLoc >= 16 {
                return 16;
            }
        }
        decode_index(
            std::ptr::addr_of_mut!(iIndex),
            iLoc as Int + 1,
            *pAH1.add((iCont + 1) as usize),
            pIO,
        );
        iSRn = iIndex >> 1;

        debug_assert!(iSRn >= 0 && iSRn < 3);
        iCont &= iSRn;
        iSign = get_sign(pIO);

        iLevel = (iQP ^ iSign) - iSign;
        if (iIndex & 1) != 0 {
            iLevel *= decode_significant_abs_level(
                *pAHexpt.add((6 + iContextOffset + iCont) as usize),
                pIO,
            );
        }

        *pCoef.add((*pScan.add(iLoc as usize)).uScan as usize) = iLevel;
        (*pScan.add(iLoc as usize)).uTotal = (*pScan.add(iLoc as usize)).uTotal.wrapping_add(1);
        if iLoc != 0 && (*pScan.add(iLoc as usize)).uTotal > (*pScan.add(iLoc as usize - 1)).uTotal
        {
            let cTemp = *pScan.add(iLoc as usize);
            *pScan.add(iLoc as usize) = *pScan.add(iLoc as usize - 1);
            *pScan.add(iLoc as usize - 1) = cTemp;
        }

        iLoc = (iLoc + 1) & 0xf;
        iNumNonzero += 1;
    }
    iNumNonzero
}

/// Original function: `DecodeBlockAdaptive` at `original/jxrlib/image/decode/segdec.c:569`.
pub unsafe fn decode_block_adaptive(
    bNoSkip: Bool,
    bChroma: Bool,
    pAdHuff: *mut *mut CAdaptiveHuffman,
    pIO: *mut tagBitIOInfo,
    pIOFL: *mut tagBitIOInfo,
    pCoeffs: *mut PixelI,
    pScan: *mut CAdaptiveScan,
    iModelBits: Int,
    iTrim: Int,
    iQP: Int,
    pOrder: *const Int,
    bSkipFlexbits: Bool,
) -> Int {
    let mut iNumNonzero = 0;
    let mut iFlex = iModelBits - iTrim;

    if iFlex < 0 || bSkipFlexbits != 0 {
        iFlex = 0;
    }

    if bNoSkip != 0 {
        let iQP1 = iQP << iModelBits;
        iNumNonzero = decode_block_highpass(bChroma, pAdHuff, pIO, iQP1, pCoeffs, pScan);
    }
    if iFlex != 0 {
        let mut k: U32;
        if iQP + iTrim == 1 {
            debug_assert!(iTrim == 0);
            debug_assert!(iQP == 1);

            k = 1;
            while k < 16 {
                let pk = pCoeffs.add(*pOrder.add(k as usize) as usize);
                if *pk < 0 {
                    let fine = get_bit16(pIOFL, iFlex as U32) as Int;
                    *pk -= fine;
                } else if *pk > 0 {
                    let fine = get_bit16(pIOFL, iFlex as U32) as Int;
                    *pk += fine;
                } else {
                    *pk = get_bit16s(pIOFL, iFlex as U32);
                }
                k += 1;
            }
        } else {
            let iQP1 = iQP << iTrim;
            k = 1;
            while k < 16 {
                let order = *pOrder.add(k as usize);
                let kk = *pCoeffs.add(order as usize);
                if kk < 0 {
                    let fine = get_bit16(pIOFL, iFlex as U32) as Int;
                    *pCoeffs.add(order as usize) -= iQP1 * fine;
                } else if kk > 0 {
                    let fine = get_bit16(pIOFL, iFlex as U32) as Int;
                    *pCoeffs.add(order as usize) += iQP1 * fine;
                } else {
                    *pCoeffs.add(order as usize) = iQP1 * get_bit16s(pIOFL, iFlex as U32);
                }
                k += 1;
            }
        }
    }

    iNumNonzero
}

/// Original function: `DecodeCoeffs` at `original/jxrlib/image/decode/segdec.c:633`.
pub unsafe fn decode_coeffs(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    _i_mbx: Int,
    _i_mby: Int,
    p_io: *mut tagBitIOInfo,
    p_io_fl: *mut tagBitIOInfo,
) -> Int {
    let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = (*p_sc).m_param.cNumChannels as Int;
    let i_planes = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        i_channels
    };
    let mut i_n_blocks = 4;
    let mut i_model_bits = (*p_context).m_aModelAC.m_iFlcBits[0];
    let mut a_laplacian_mean: [Int; 2] = [0, 0];
    let mut p_lm = a_laplacian_mean.as_mut_ptr();
    let p_order = dct_index[0].as_ptr();
    let i_orient = (*p_sc).MBInfo.iOrientation;
    let mut b_chroma = 0;

    let i_cbpcu = (*p_sc).MBInfo.iCBP[1];
    let i_cbpcv = (*p_sc).MBInfo.iCBP[2];
    let mut i_cbpcy = (*p_sc).MBInfo.iCBP[0];

    let p_scan = if i_orient == 1 {
        (*p_context).m_aScanVert.as_mut_ptr()
    } else {
        (*p_context).m_aScanHoriz.as_mut_ptr()
    };

    if cf == YUV_420 {
        i_n_blocks = 6;
        i_cbpcy += (i_cbpcu << 16) + (i_cbpcv << 20);
    } else if cf == YUV_422 {
        i_n_blocks = 8;
        i_cbpcy += (i_cbpcu << 16) + (i_cbpcv << 24);
    }

    let mut i = 0;
    while i < i_planes {
        let mut i_index = 0;

        if (*p_sc).WMISCP.sbSubband != SB_NO_FLEXBITS {
            read_is(p_sc, p_io_fl);
        }

        let mut i_block = 0;
        while i_block < i_n_blocks {
            read_is(p_sc, p_io);
            if p_io != p_io_fl {
                read_is(p_sc, p_io_fl);
            }

            let i_qp = if (*p_sc).m_param.bTranscode != 0 {
                1
            } else {
                let qp_channel = if i_planes > 1 {
                    i
                } else if i_block > 3 {
                    if cf == YUV_420 {
                        i_block - 3
                    } else {
                        i_block / 2 - 1
                    }
                } else {
                    0
                };
                (*(*p_tile).pQuantizerHP[qp_channel as usize]
                    .add((*p_sc).MBInfo.iQIndexHP as usize))
                .iQP
            };

            let mut i_subblock = 0;
            while i_subblock < 4 {
                let mut p_coeffs = (*p_sc).p1MBbuffer[i as usize]
                    .add(blk_offset[(i_index & 0xf) as usize] as usize);

                if i_block >= 4 {
                    if cf == YUV_420 {
                        p_coeffs = (*p_sc).p1MBbuffer[(i_block - 3) as usize]
                            .add(blk_offset_uv[i_subblock as usize] as usize);
                    } else {
                        p_coeffs = (*p_sc).p1MBbuffer[(1 + (1 & (i_block >> 1))) as usize].add(
                            ((i_block & 1) * 32 + blk_offset_uv_422[i_subblock as usize]) as usize,
                        );
                    }
                }

                debug_assert!(
                    (*(*p_sc).m_Dparam).bSkipFlexbits == 0
                        || (*p_sc).WMISCP.bfBitstreamFormat == FREQUENCY
                        || (*p_sc).WMISCP.sbSubband == SB_NO_FLEXBITS
                );
                let i_num_non_zero = decode_block_adaptive(
                    i_cbpcy & 1,
                    b_chroma,
                    (*p_context).m_pAHexpt.as_mut_ptr(),
                    p_io,
                    p_io_fl,
                    p_coeffs,
                    p_scan,
                    i_model_bits,
                    (*p_context).m_iTrimFlexBits,
                    i_qp,
                    p_order,
                    (*(*p_sc).m_Dparam).bSkipFlexbits,
                );
                if i_num_non_zero > 16 {
                    return ICERR_ERROR;
                }
                *p_lm += i_num_non_zero;

                i_subblock += 1;
                i_index += 1;
                i_cbpcy >>= 1;
            }
            if i_block == 3 {
                i_model_bits = (*p_context).m_aModelAC.m_iFlcBits[1];
                p_lm = a_laplacian_mean.as_mut_ptr().add(1);
                b_chroma = 1;
            }
            i_block += 1;
        }

        i_cbpcy = (*p_sc).MBInfo.iCBP[((i + 1) & 0xf) as usize];
        debug_assert_eq!(crate::image::sys::strcodec::MAX_CHANNELS, 16);
        i += 1;
    }

    update_model_mb(
        cf,
        i_channels,
        a_laplacian_mean.as_mut_ptr(),
        std::ptr::addr_of_mut!((*p_context).m_aModelAC),
    );
    ICERR_OK
}

/// Original function: `DecodeSignificantAbsLevel` at `original/jxrlib/image/decode/segdec.c:738`.
pub unsafe fn decode_significant_abs_level(
    pAHexpt: *mut CAdaptiveHuffman,
    pIO: *mut tagBitIOInfo,
) -> Int {
    let mut iIndex: U32;
    let iFixed: Int;
    let mut iLevel: Int;
    let aRemap: [Int; 6] = [2, 3, 4, 6, 10, 14];
    let aFixedLength: [Int; 6] = [0, 0, 1, 2, 2, 2];

    iIndex = get_huff((*pAHexpt).m_hufDecTable, pIO) as U32;
    debug_assert!(iIndex <= 6);
    (*pAHexpt).m_iDiscriminant = (*pAHexpt)
        .m_iDiscriminant
        .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
    if iIndex < 2 {
        iLevel = iIndex as Int + 2;
    } else if iIndex < 6 {
        iFixed = aFixedLength[iIndex as usize];
        iLevel = aRemap[iIndex as usize] + get_bit16(pIO, iFixed as U32) as Int;
    } else {
        let mut iFixedMut = get_bit16(pIO, 4) as Int + 4;
        if iFixedMut == 19 {
            iFixedMut += get_bit16(pIO, 2) as Int;
            if iFixedMut == 22 {
                iFixedMut += get_bit16(pIO, 3) as Int;
            }
        }
        iLevel = 2 + (1 << iFixedMut);
        iIndex = crate::image::sys::strcodec::get_bit32(pIO, iFixedMut as U32);
        iLevel += iIndex as Int;
    }
    iLevel
}

/// Original function: `decodeQPIndex` at `original/jxrlib/image/decode/segdec.c:771`.
pub unsafe fn decode_qp_index(pIO: *mut tagBitIOInfo, cBits: U8) -> U8 {
    if get_bit16(pIO, 1) == 0 {
        return 0;
    }
    get_bit16(pIO, cBits as U32).wrapping_add(1) as U8
}

/// Original function: `DecodeMacroblockLowpass` at `original/jxrlib/image/decode/segdec.c:781`.
pub unsafe fn decode_macroblock_lowpass(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    _i_mbx: Int,
    _i_mbydummy: Int,
) -> Int {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = (*p_sc).m_param.cNumChannels as Int;
    let i_full_planes = if cf == YUV_420 || cf == YUV_422 {
        2
    } else {
        i_channels
    };
    let p_scan = (*p_context).m_aScanLowpass.as_mut_ptr();
    let p_io = (*p_context).m_pIOLP;
    let mut i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[0];
    let mut a_rl_coeffs: [Int; 32] = [0; 32];
    let mut i_index: Int;
    let mut a_laplacian_mean: [Int; 2] = [0, 0];
    let mut p_lm = a_laplacian_mean.as_mut_ptr();
    let mut i_cbp = 0;
    let mut get_bits: unsafe fn(*mut tagBitIOInfo, U32) -> U32 = get_bit16;
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let mut a_dc: [*mut I32; MAX_CHANNELS] = [std::ptr::null_mut(); MAX_CHANNELS];

    read_is(p_sc, p_io);
    if (*p_sc).WMISCP.bfBitstreamFormat != SPATIAL
        && (*(*p_sc).pTile.add((*p_sc).cTileColumn)).cBitsLP > 0
    {
        (*p_mb_info).iQIndexLP =
            decode_qp_index(p_io, (*(*p_sc).pTile.add((*p_sc).cTileColumn)).cBitsLP);
    }

    let mut k = 0;
    while k < (*p_sc).m_param.cNumChannels as Int {
        a_dc[(k & 15) as usize] = (*p_mb_info).iBlockDC[k as usize].as_mut_ptr();
        k += 1;
    }

    if (*p_sc).m_bResetRGITotals != 0 {
        let i_scale = 2;
        let mut i_weight = i_scale * 16;
        (*p_scan.add(0)).uTotal = MAXTOTAL;
        k = 1;
        while k < 16 {
            (*p_scan.add(k as usize)).uTotal = i_weight as U32;
            i_weight -= i_scale;
            k += 1;
        }
    }

    if cf == YUV_420 || cf == YUV_422 || cf == YUV_444 {
        let mut i_count_m = (*p_context).m_iCBPCountMax;
        let mut i_count_z = (*p_context).m_iCBPCountZero;
        let i_max = i_full_planes * 4 - 5;
        if i_count_z <= 0 || i_count_m < 0 {
            i_cbp = 0;
            if get_bool16(p_io) != 0 {
                i_cbp = 1;
                k = get_bit16(p_io, (i_full_planes - 1) as U32) as Int;
                if k != 0 {
                    i_cbp = k * 2 + get_bit16(p_io, 1) as Int;
                }
            }
            if i_count_m < i_count_z {
                i_cbp = i_max - i_cbp;
            }
        } else {
            i_cbp = get_bit16(p_io, i_full_planes as U32) as Int;
        }

        i_count_m += 1 - 4 * (i_cbp == i_max) as Int;
        i_count_z += 1 - 4 * (i_cbp == 0) as Int;
        if i_count_m < -8 {
            i_count_m = -8;
        } else if i_count_m > 7 {
            i_count_m = 7;
        }
        (*p_context).m_iCBPCountMax = i_count_m;

        if i_count_z < -8 {
            i_count_z = -8;
        } else if i_count_z > 7 {
            i_count_z = 7;
        }
        (*p_context).m_iCBPCountZero = i_count_z;
    } else {
        let mut i_channel = 0;
        while i_channel < i_channels {
            i_cbp |= (get_bits(p_io, 1) as Int) << i_channel;
            i_channel += 1;
        }
    }

    if (*p_context).m_aModelLP.m_iFlcBits[0] > 14 || (*p_context).m_aModelLP.m_iFlcBits[1] > 14 {
        get_bits = crate::image::sys::strcodec::get_bit32;
    }

    let mut i_channel = 0;
    while i_channel < i_full_planes {
        let p_coeffs = a_dc[i_channel as usize];

        if (i_cbp & 1) != 0 {
            let i_num_nonzero = decode_block(
                (i_channel > 0) as Int,
                a_rl_coeffs.as_mut_ptr(),
                (*p_context).m_pAHexpt.as_mut_ptr(),
                CTDC,
                p_io,
                1 + 9 * (cf == YUV_420 && i_channel == 1) as Int
                    + (cf == YUV_422 && i_channel == 1) as Int,
            );

            if (cf == YUV_420 || cf == YUV_422) && i_channel != 0 {
                let mut a_temp: [Int; 16] = [0; 16];
                let a_remap: [Int; 7] = [4, 1, 2, 3, 5, 6, 7];
                let p_remap = a_remap.as_ptr().add((cf == YUV_420) as usize);
                let i_count = if cf == YUV_420 { 6 } else { 14 };

                *p_lm += i_num_nonzero;
                i_index = 0;

                k = 0;
                while k < i_num_nonzero {
                    i_index += a_rl_coeffs[(k * 2) as usize];
                    a_temp[(i_index & 0xf) as usize] = a_rl_coeffs[(k * 2 + 1) as usize];
                    i_index += 1;
                    k += 1;
                }

                k = 0;
                while k < i_count {
                    *a_dc[((k & 1) + 1) as usize].add(*p_remap.add((k >> 1) as usize) as usize) =
                        a_temp[k as usize];
                    k += 1;
                }
            } else {
                *p_lm += i_num_nonzero;
                i_index = 1;

                k = 0;
                while k < i_num_nonzero {
                    i_index += a_rl_coeffs[(k * 2) as usize];
                    *p_coeffs.add((*p_scan.add(i_index as usize)).uScan as usize) =
                        a_rl_coeffs[(k * 2 + 1) as usize];
                    (*p_scan.add(i_index as usize)).uTotal =
                        (*p_scan.add(i_index as usize)).uTotal.wrapping_add(1);
                    if (*p_scan.add(i_index as usize)).uTotal
                        > (*p_scan.add((i_index - 1) as usize)).uTotal
                    {
                        let c_temp = *p_scan.add(i_index as usize);
                        *p_scan.add(i_index as usize) = *p_scan.add((i_index - 1) as usize);
                        *p_scan.add((i_index - 1) as usize) = c_temp;
                    }
                    i_index += 1;
                    k += 1;
                }
            }
        }

        if i_model_bits != 0 {
            if (cf == YUV_420 || cf == YUV_422) && i_channel != 0 {
                k = 1;
                while k < if cf == YUV_420 { 4 } else { 8 } {
                    if *a_dc[1].add(k as usize) > 0 {
                        *a_dc[1].add(k as usize) <<= i_model_bits;
                        *a_dc[1].add(k as usize) += get_bits(p_io, i_model_bits as U32) as Int;
                    } else if *a_dc[1].add(k as usize) < 0 {
                        *a_dc[1].add(k as usize) <<= i_model_bits;
                        *a_dc[1].add(k as usize) -= get_bits(p_io, i_model_bits as U32) as Int;
                    } else {
                        *a_dc[1].add(k as usize) = get_bits(p_io, i_model_bits as U32) as Int;
                        if *a_dc[1].add(k as usize) != 0 && get_bool16(p_io) != 0 {
                            *a_dc[1].add(k as usize) = -*a_dc[1].add(k as usize);
                        }
                    }

                    if *a_dc[2].add(k as usize) > 0 {
                        *a_dc[2].add(k as usize) <<= i_model_bits;
                        *a_dc[2].add(k as usize) += get_bits(p_io, i_model_bits as U32) as Int;
                    } else if *a_dc[2].add(k as usize) < 0 {
                        *a_dc[2].add(k as usize) <<= i_model_bits;
                        *a_dc[2].add(k as usize) -= get_bits(p_io, i_model_bits as U32) as Int;
                    } else {
                        *a_dc[2].add(k as usize) = get_bits(p_io, i_model_bits as U32) as Int;
                        if *a_dc[2].add(k as usize) != 0 && get_bool16(p_io) != 0 {
                            *a_dc[2].add(k as usize) = -*a_dc[2].add(k as usize);
                        }
                    }
                    k += 1;
                }
            } else {
                k = 1;
                while k < 16 {
                    if *p_coeffs.add(k as usize) > 0 {
                        *p_coeffs.add(k as usize) <<= i_model_bits;
                        *p_coeffs.add(k as usize) += get_bits(p_io, i_model_bits as U32) as Int;
                    } else if *p_coeffs.add(k as usize) < 0 {
                        *p_coeffs.add(k as usize) <<= i_model_bits;
                        *p_coeffs.add(k as usize) -= get_bits(p_io, i_model_bits as U32) as Int;
                    } else {
                        let r1 = peek_bit16(p_io, (i_model_bits + 1) as U32) as Int;
                        *p_coeffs.add(k as usize) = ((r1 >> 1) ^ (-(r1 & 1))) + (r1 & 1);
                        flush_bit16(
                            p_io,
                            (i_model_bits + (*p_coeffs.add(k as usize) != 0) as Int) as U32,
                        );
                    }
                    k += 1;
                }
            }
        }
        p_lm = a_laplacian_mean.as_mut_ptr().add(1);
        i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[1];

        i_cbp >>= 1;
        i_channel += 1;
    }

    update_model_mb(
        cf,
        i_channels,
        a_laplacian_mean.as_mut_ptr(),
        std::ptr::addr_of_mut!((*p_context).m_aModelLP),
    );

    if (*p_sc).m_bResetContext != 0 {
        adapt_lowpass_dec(p_context);
    }

    ICERR_OK
}

/// Original function: `DecodeMacroblockDC` at `original/jxrlib/image/decode/segdec.c:1012`.
pub unsafe fn decode_macroblock_dc(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    _i_mbx: Int,
    _i_mby: Int,
) -> Int {
    let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = (*p_sc).m_param.cNumChannels as Int;
    let p_io = (*p_context).m_pIODC;
    let mut a_laplacian_mean: [Int; 2] = [0, 0];
    let mut p_lm = a_laplacian_mean.as_mut_ptr();
    let mut i_model_bits = (*p_context).m_aModelDC.m_iFlcBits[0];

    let mut i = 0;
    while i < i_channels {
        std::ptr::write_bytes((*p_mb_info).iBlockDC[i as usize].as_mut_ptr(), 0, 16);
        i += 1;
    }

    read_is(p_sc, p_io);

    (*p_mb_info).iQIndexLP = 0;
    (*p_mb_info).iQIndexHP = 0;

    if (*p_sc).WMISCP.bfBitstreamFormat == SPATIAL && (*p_sc).WMISCP.sbSubband != SB_DC_ONLY {
        if (*p_tile).cBitsLP > 0 {
            (*p_mb_info).iQIndexLP = decode_qp_index(p_io, (*p_tile).cBitsLP);
        }
        if (*p_sc).WMISCP.sbSubband != SB_NO_HIGHPASS && (*p_tile).cBitsHP > 0 {
            (*p_mb_info).iQIndexHP = decode_qp_index(p_io, (*p_tile).cBitsHP);
        }
    }
    if (*p_tile).cBitsHP == 0 && (*p_tile).cNumQPHP > 1 {
        (*p_mb_info).iQIndexHP = (*p_mb_info).iQIndexLP;
    }
    if (*p_mb_info).iQIndexLP >= (*p_tile).cNumQPLP || (*p_mb_info).iQIndexHP >= (*p_tile).cNumQPHP
    {
        return ICERR_ERROR;
    }

    if cf == Y_ONLY || cf == CMYK || cf == NCOMPONENT {
        i = 0;
        while i < i_channels {
            let mut i_qdcy = 0;
            if get_bool16(p_io) != 0 {
                i_qdcy = decode_significant_abs_level((*p_context).m_pAHexpt[3], p_io) - 1;
                *p_lm += 1;
            }
            if i_model_bits != 0 {
                i_qdcy = (i_qdcy << i_model_bits) | get_bit16(p_io, i_model_bits as U32) as Int;
            }
            if i_qdcy != 0 && get_bool16(p_io) != 0 {
                i_qdcy = -i_qdcy;
            }
            (*p_mb_info).iBlockDC[i as usize][0] = i_qdcy;

            p_lm = a_laplacian_mean.as_mut_ptr().add(1);
            i_model_bits = (*p_context).m_aModelDC.m_iFlcBits[1];
            i += 1;
        }
    } else {
        let p_ah = (*p_context).m_pAHexpt[2];
        let i_index = get_huff((*p_ah).m_hufDecTable, p_io);
        let mut i_qdcy = i_index >> 2;
        let mut i_qdcu = (i_index >> 1) & 1;
        let mut i_qdcv = i_index & 1;

        if i_qdcy != 0 {
            i_qdcy = decode_significant_abs_level((*p_context).m_pAHexpt[3], p_io) - 1;
            *p_lm += 1;
        }
        if i_model_bits != 0 {
            i_qdcy = (i_qdcy << i_model_bits) | get_bit16(p_io, i_model_bits as U32) as Int;
        }
        if i_qdcy != 0 && get_bool16(p_io) != 0 {
            i_qdcy = -i_qdcy;
        }
        (*p_mb_info).iBlockDC[0][0] = i_qdcy;

        p_lm = a_laplacian_mean.as_mut_ptr().add(1);
        i_model_bits = (*p_context).m_aModelDC.m_iFlcBits[1];

        if i_qdcu != 0 {
            i_qdcu = decode_significant_abs_level((*p_context).m_pAHexpt[4], p_io) - 1;
            *p_lm += 1;
        }
        if i_model_bits != 0 {
            i_qdcu = (i_qdcu << i_model_bits) | get_bit16(p_io, i_model_bits as U32) as Int;
        }
        if i_qdcu != 0 && get_bool16(p_io) != 0 {
            i_qdcu = -i_qdcu;
        }
        (*p_mb_info).iBlockDC[1][0] = i_qdcu;

        if i_qdcv != 0 {
            i_qdcv = decode_significant_abs_level((*p_context).m_pAHexpt[4], p_io) - 1;
            *p_lm += 1;
        }
        if i_model_bits != 0 {
            i_qdcv = (i_qdcv << i_model_bits) | get_bit16(p_io, i_model_bits as U32) as Int;
        }
        if i_qdcv != 0 && get_bool16(p_io) != 0 {
            i_qdcv = -i_qdcv;
        }
        (*p_mb_info).iBlockDC[2][0] = i_qdcv;
    }

    update_model_mb(
        cf,
        i_channels,
        a_laplacian_mean.as_mut_ptr(),
        std::ptr::addr_of_mut!((*p_context).m_aModelDC),
    );

    if (((*p_sc).WMISCP.bfBitstreamFormat == FREQUENCY
        && (*(*p_sc).m_Dparam).cThumbnailScale >= 16)
        || (*p_sc).WMISCP.sbSubband == SB_DC_ONLY)
        && (*p_sc).m_bResetContext != 0
    {
        let mut kk = 2;
        while kk < 5 {
            if ICERR_OK != adapt_dec_fixed((*p_context).m_pAHexpt[kk as usize]) {
                return ICERR_ERROR;
            }
            kk += 1;
        }
    }

    ICERR_OK
}

/// Original function: `DecodeMacroblockHighpass` at `original/jxrlib/image/decode/segdec.c:1130`.
pub unsafe fn decode_macroblock_highpass(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    i_mbx: Int,
    i_mby: Int,
) -> Int {
    if (*p_sc).m_bResetRGITotals != 0 {
        let i_scale = 2;
        let mut i_weight = i_scale * 16;
        (*p_context).m_aScanHoriz[0].uTotal = MAXTOTAL;
        (*p_context).m_aScanVert[0].uTotal = MAXTOTAL;
        let mut k = 1;
        while k < 16 {
            (*p_context).m_aScanHoriz[k as usize].uTotal = i_weight as U32;
            (*p_context).m_aScanVert[k as usize].uTotal = i_weight as U32;
            i_weight -= i_scale;
            k += 1;
        }
    }

    let p_tile = (*p_sc).pTile.add((*p_sc).cTileColumn);
    if (*p_sc).WMISCP.bfBitstreamFormat != SPATIAL && (*p_tile).cBitsHP > 0 {
        (*p_sc).MBInfo.iQIndexHP = decode_qp_index((*p_context).m_pIOAC, (*p_tile).cBitsHP);
        if (*p_sc).MBInfo.iQIndexHP >= (*p_tile).cNumQPHP {
            return ICERR_ERROR;
        }
    } else if (*p_tile).cBitsHP == 0 && (*p_tile).cNumQPHP > 1 {
        (*p_sc).MBInfo.iQIndexHP = (*p_sc).MBInfo.iQIndexLP;
    }

    decode_cbp(p_sc, p_context);
    pred_cbp_dec(p_sc, p_context);

    if decode_coeffs(
        p_sc,
        p_context,
        i_mbx,
        i_mby,
        (*p_context).m_pIOAC,
        (*p_context).m_pIOFL,
    ) != ICERR_OK
    {
        return ICERR_ERROR;
    }

    if (*p_sc).m_bResetContext != 0 {
        adapt_highpass_dec(p_context);
    }

    ICERR_OK
}

/// Original function: `AdaptLowpassDec` at `original/jxrlib/image/decode/segdec.c:1171`.
pub unsafe fn adapt_lowpass_dec(p_sc: *mut CCodingContext) -> Int {
    let mut kk = 0;
    while kk < CONTEXTX + CTDC {
        if ICERR_OK != adapt_dec_fixed((*p_sc).m_pAHexpt[kk as usize]) {
            return ICERR_ERROR;
        }
        kk += 1;
    }
    ICERR_OK
}

/// Original function: `AdaptHighpassDec` at `original/jxrlib/image/decode/segdec.c:1186`.
pub unsafe fn adapt_highpass_dec(p_sc: *mut CCodingContext) -> Int {
    let mut kk = 0;
    if ICERR_OK != adapt_dec_fixed((*p_sc).m_pAdaptHuffCBPCY) {
        return ICERR_ERROR;
    }
    if ICERR_OK != adapt_dec_fixed((*p_sc).m_pAdaptHuffCBPCY1) {
        return ICERR_ERROR;
    }
    while kk < CONTEXTX {
        if ICERR_OK != adapt_dec_fixed((*p_sc).m_pAHexpt[(kk + CONTEXTX + CTDC) as usize]) {
            return ICERR_ERROR;
        }
        kk += 1;
    }

    ICERR_OK
}
