// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::encode::str_pred_quant_enc::{pred_cbp_enc, pred_macroblock_enc};
use crate::image::sys::adapthuff::adapt_discriminant;
use crate::image::sys::common::{CAdaptiveHuffman, CONTEXTX, CTDC, MAXTOTAL};
use crate::image::sys::image::{gSignificantRunBin, gSignificantRunFixedLength, update_model_mb};
use crate::image::sys::strcodec::{
    blk_offset, blk_offset_uv, blk_offset_uv_422, dct_index, put_bit16, put_bit16z, put_bit32,
    tagBitIOInfo, write_is, CAdaptiveScan, CCodingContext, CWMImageStrCodec, MAX_CHANNELS,
};
use crate::image::sys::windowsmediaphoto::{SB_DC_ONLY, SB_NO_FLEXBITS, SB_NO_HIGHPASS, SPATIAL};
use crate::jxrgluelib::jxrglue::{CMYK, NCOMPONENT, YUV_420, YUV_422, YUV_444, Y_ONLY};
use crate::{Bool, Int, PixelI, UInt, FALSE, I32, ICERR_ERROR, ICERR_OK, TRUE, U32, U8};

static G_RES: [Int; 65] = [
    65 * 2 + 1,
    63 * 2 + 1,
    61 * 2 + 1,
    59 * 2 + 1,
    57 * 2 + 1,
    55 * 2 + 1,
    53 * 2 + 1,
    51 * 2 + 1,
    49 * 2 + 1,
    47 * 2 + 1,
    45 * 2 + 1,
    43 * 2 + 1,
    41 * 2 + 1,
    39 * 2 + 1,
    37 * 2 + 1,
    35 * 2 + 1,
    33 * 2 + 1,
    31 * 2 + 1,
    29 * 2 + 1,
    27 * 2 + 1,
    25 * 2 + 1,
    23 * 2 + 1,
    21 * 2 + 1,
    19 * 2 + 1,
    17 * 2 + 1,
    15 * 2 + 1,
    13 * 2 + 1,
    11 * 2 + 1,
    9 * 2 + 1,
    7 * 2 + 1,
    5 * 2 + 1,
    3 * 2 + 1,
    0,
    2 * 2 + 1,
    4 * 2 + 1,
    6 * 2 + 1,
    8 * 2 + 1,
    10 * 2 + 1,
    12 * 2 + 1,
    14 * 2 + 1,
    16 * 2 + 1,
    18 * 2 + 1,
    20 * 2 + 1,
    22 * 2 + 1,
    24 * 2 + 1,
    26 * 2 + 1,
    28 * 2 + 1,
    30 * 2 + 1,
    32 * 2 + 1,
    34 * 2 + 1,
    36 * 2 + 1,
    38 * 2 + 1,
    40 * 2 + 1,
    42 * 2 + 1,
    44 * 2 + 1,
    46 * 2 + 1,
    48 * 2 + 1,
    50 * 2 + 1,
    52 * 2 + 1,
    54 * 2 + 1,
    56 * 2 + 1,
    58 * 2 + 1,
    60 * 2 + 1,
    62 * 2 + 1,
    64 * 2 + 1,
];

/// Original function: `EncodeSignificantAbsLevel` at `original/jxrlib/image/encode/segenc.c:55`.
pub unsafe fn encode_significant_abs_level(
    mut iAbsLevel: UInt,
    pAHexpt: *mut CAdaptiveHuffman,
    pOut: *mut tagBitIOInfo,
) {
    let iIndex: Int;
    let iFixed: Int;
    let aIndex: [Int; 16] = [0, 1, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5];
    let aFixedLength: [Int; 6] = [0, 0, 1, 2, 2, 2];

    debug_assert!(iAbsLevel > 0);
    iAbsLevel = iAbsLevel.wrapping_sub(1);
    if iAbsLevel >= 16 {
        let mut i = iAbsLevel as Int;
        iIndex = 6;
        i >>= 5;
        let mut iFixedMut: Int = 4;
        while i != 0 {
            iFixedMut += 1;
            debug_assert!(iFixedMut < 30);
            i >>= 1;
        }
        iFixed = iFixedMut;

        (*pAHexpt).m_iDiscriminant = (*pAHexpt)
            .m_iDiscriminant
            .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
        put_bit16z(
            pOut,
            *(*pAHexpt).m_pTable.add((iIndex * 2 + 1) as usize) as _,
            *(*pAHexpt).m_pTable.add((iIndex * 2 + 2) as usize) as _,
        );
        if iFixed > 18 {
            put_bit16z(pOut, 15, 4);
            if iFixed > 21 {
                put_bit16z(pOut, 3, 2);
                put_bit16(pOut, (iFixed - 22) as _, 3);
            } else {
                put_bit16z(pOut, (iFixed - 19) as _, 2);
            }
        } else {
            put_bit16z(pOut, (iFixed - 4) as _, 4);
        }
        put_bit32(pOut, iAbsLevel, iFixed as _);
    } else {
        iIndex = aIndex[iAbsLevel as usize];
        iFixed = aFixedLength[iIndex as usize];

        (*pAHexpt).m_iDiscriminant = (*pAHexpt)
            .m_iDiscriminant
            .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
        put_bit16z(
            pOut,
            *(*pAHexpt).m_pTable.add((iIndex * 2 + 1) as usize) as _,
            *(*pAHexpt).m_pTable.add((iIndex * 2 + 2) as usize) as _,
        );
        put_bit32(pOut, iAbsLevel, iFixed as _);
    }
}

/// Original function: `encodeQPIndex` at `original/jxrlib/image/encode/segenc.c:104`.
pub unsafe fn encode_qp_index(pIO: *mut tagBitIOInfo, iIndex: U8, cBits: U8) {
    if iIndex == 0 {
        put_bit16z(pIO, 0, 1);
    } else {
        put_bit16z(pIO, 1, 1);
        put_bit16z(pIO, iIndex.wrapping_sub(1) as _, cBits as _);
    }
}

/// Original function: `EncodeMacroblockDC` at `original/jxrlib/image/encode/segenc.c:114`.
pub unsafe fn encode_macroblock_dc(
    pSC: *mut CWMImageStrCodec,
    pContext: *mut CCodingContext,
    _iMBX: Int,
    _iMBY: Int,
) -> Int {
    let p_tile = (*pSC).pTile.add((*pSC).cTileColumn);
    let p_io = (*pContext).m_pIODC;
    let p_mb_info = std::ptr::addr_of_mut!((*pSC).MBInfo);
    let i_index: Int;
    let mut j: Int = 0;
    let p_ah: *mut CAdaptiveHuffman;
    let mut a_laplacian_mean: [Int; 2] = [0, 0];
    let mut p_lm = a_laplacian_mean.as_mut_ptr();
    let mut i_model_bits = (*pContext).m_aModelDC.m_iFlcBits[0];
    let cf = (*pSC).m_param.cfColorFormat;
    let i_channels = (*pSC).m_param.cNumChannels as Int;

    write_is(pSC, p_io);

    if (*pSC).m_param.bTranscode == FALSE {
        (*p_mb_info).iQIndexLP = if (*p_tile).cNumQPLP > 1 {
            (libc::rand() % (*p_tile).cNumQPLP as Int) as U8
        } else {
            0
        };
        (*p_mb_info).iQIndexHP = if (*p_tile).cNumQPHP > 1 {
            (libc::rand() % (*p_tile).cNumQPHP as Int) as U8
        } else {
            0
        };
    }
    if (*p_tile).cBitsHP == 0 && (*p_tile).cNumQPHP > 1 {
        (*p_mb_info).iQIndexHP = (*p_mb_info).iQIndexLP;
    }

    if (*pSC).WMISCP.bfBitstreamFormat == SPATIAL && (*pSC).WMISCP.sbSubband != SB_DC_ONLY {
        if (*p_tile).cBitsLP > 0 {
            encode_qp_index(p_io, (*p_mb_info).iQIndexLP, (*p_tile).cBitsLP);
        }
        if (*pSC).WMISCP.sbSubband != SB_NO_HIGHPASS && (*p_tile).cBitsHP > 0 {
            encode_qp_index(p_io, (*p_mb_info).iQIndexHP, (*p_tile).cBitsHP);
        }
    }

    if (*pSC).m_param.bTranscode == FALSE {
        if let Some(quantize) = (*pSC).Quantize {
            quantize(pSC);
        }
    }

    pred_macroblock_enc(pSC);

    if cf == Y_ONLY || cf == CMYK || cf == NCOMPONENT {
        let mut i_qdc: Int;
        let mut i_dc: Int;
        let mut i_sign: Int;
        while j < i_channels {
            i_dc = (*p_mb_info).iBlockDC[j as usize][0];
            i_sign = (i_dc < 0) as Int;
            i_dc = i_dc.abs();
            i_qdc = i_dc >> i_model_bits;

            if i_qdc != 0 {
                put_bit16z(p_io, 1, 1);
                encode_significant_abs_level(i_qdc as UInt, (*pContext).m_pAHexpt[3], p_io);
                *p_lm += 1;
            } else {
                put_bit16z(p_io, 0, 1);
            }

            put_bit16(p_io, i_dc as U32, i_model_bits as U32);
            if i_dc != 0 {
                put_bit16z(p_io, i_sign as U32, 1);
            }

            p_lm = a_laplacian_mean.as_mut_ptr().add(1);
            i_model_bits = (*pContext).m_aModelDC.m_iFlcBits[1];
            j += 1;
        }
    } else {
        let i_dcy: Int;
        let i_dcu: Int;
        let i_dcv: Int;
        let mut i_qdcy: Int;
        let mut i_qdcu: Int;
        let mut i_qdcv: Int;

        p_ah = (*pContext).m_pAHexpt[2];
        i_dcy = (*p_mb_info).iBlockDC[0][0];
        i_qdcy = i_dcy.abs();
        i_dcu = (*p_mb_info).iBlockDC[1][0];
        i_qdcu = i_dcu.abs();
        i_dcv = (*p_mb_info).iBlockDC[2][0];
        i_qdcv = i_dcv.abs();
        if i_model_bits != 0 {
            i_qdcy >>= i_model_bits;
        }

        i_model_bits = (*pContext).m_aModelDC.m_iFlcBits[1];
        if i_model_bits != 0 {
            i_qdcu >>= i_model_bits;
            i_qdcv >>= i_model_bits;
        }
        i_model_bits = (*pContext).m_aModelDC.m_iFlcBits[0];

        i_index = ((i_qdcy != 0) as Int) * 4 + ((i_qdcu != 0) as Int) * 2 + ((i_qdcv != 0) as Int);
        put_bit16z(
            p_io,
            *(*p_ah).m_pTable.add((i_index * 2 + 1) as usize) as U32,
            *(*p_ah).m_pTable.add((i_index * 2 + 2) as usize) as U32,
        );

        if i_qdcy != 0 {
            encode_significant_abs_level(i_qdcy as UInt, (*pContext).m_pAHexpt[3], p_io);
            *p_lm += 1;
        }
        put_bit16(p_io, i_dcy.abs() as U32, i_model_bits as U32);
        if i_dcy != 0 {
            put_bit16z(p_io, (i_dcy < 0) as U32, 1);
        }

        p_lm = a_laplacian_mean.as_mut_ptr().add(1);
        i_model_bits = (*pContext).m_aModelDC.m_iFlcBits[1];

        if i_qdcu != 0 {
            encode_significant_abs_level(i_qdcu as UInt, (*pContext).m_pAHexpt[4], p_io);
            *p_lm += 1;
        }
        put_bit16(p_io, i_dcu.abs() as U32, i_model_bits as U32);
        if i_dcu != 0 {
            put_bit16z(p_io, (i_dcu < 0) as U32, 1);
        }

        if i_qdcv != 0 {
            encode_significant_abs_level(i_qdcv as UInt, (*pContext).m_pAHexpt[4], p_io);
            *p_lm += 1;
        }
        put_bit16(p_io, i_dcv.abs() as U32, i_model_bits as U32);
        if i_dcv != 0 {
            put_bit16z(p_io, (i_dcv < 0) as U32, 1);
        }
    }

    update_model_mb(
        cf,
        i_channels,
        a_laplacian_mean.as_mut_ptr(),
        std::ptr::addr_of_mut!((*pContext).m_aModelDC),
    );

    if (*pSC).m_bResetContext != 0 && (*pSC).WMISCP.sbSubband == SB_DC_ONLY {
        adapt_discriminant((*pContext).m_pAHexpt[2]);
        adapt_discriminant((*pContext).m_pAHexpt[3]);
        adapt_discriminant((*pContext).m_pAHexpt[4]);
    }

    ICERR_OK
}

/// Original function: `AdaptiveScanZero` at `original/jxrlib/image/encode/segenc.c:247`.
pub unsafe fn adaptive_scan_zero(
    pCoeffs: *const PixelI,
    pScan: *mut CAdaptiveScan,
    pRLCoeffs: *mut Int,
    iCount: Int,
) -> Int {
    let mut iRun: Int = 1;
    let mut iNumNonzero: Int = 0;

    let mut iLevel = *pCoeffs.add((*pScan.add(1)).uScan as usize);
    if iLevel != 0 {
        (*pScan.add(1)).uTotal = (*pScan.add(1)).uTotal.wrapping_add(1);
        *pRLCoeffs.add((iNumNonzero * 2) as usize) = 0;
        *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) = iLevel;
        iNumNonzero += 1;
        iRun = 0;
    }

    let mut k: Int = 2;
    while k < iCount {
        iLevel = *pCoeffs.add((*pScan.add(k as usize)).uScan as usize);
        iRun += 1;
        if iLevel != 0 {
            (*pScan.add(k as usize)).uTotal = (*pScan.add(k as usize)).uTotal.wrapping_add(1);
            if (*pScan.add(k as usize)).uTotal > (*pScan.add((k - 1) as usize)).uTotal {
                let cTemp = *pScan.add(k as usize);
                *pScan.add(k as usize) = *pScan.add((k - 1) as usize);
                *pScan.add((k - 1) as usize) = cTemp;
            }
            *pRLCoeffs.add((iNumNonzero * 2) as usize) = iRun - 1;
            *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) = iLevel;
            iNumNonzero += 1;
            iRun = 0;
        }
        k += 1;
    }

    iNumNonzero
}

/// Original function: `AdaptiveScanTrim` at `original/jxrlib/image/encode/segenc.c:285`.
pub unsafe fn adaptive_scan_trim(
    pCoeffs: *const PixelI,
    pScan: *mut CAdaptiveScan,
    iModelBits: Int,
    pRLCoeffs: *mut Int,
    iCount: Int,
) -> Int {
    let mut iRun: Int = 1;
    let mut iNumNonzero: Int = 0;
    let iThOff: UInt = (1u32 << iModelBits).wrapping_sub(1);
    let iTh: UInt = iThOff.wrapping_mul(2).wrapping_add(1);

    let mut iLevel = *pCoeffs.add((*pScan.add(1)).uScan as usize);
    if (iLevel as UInt).wrapping_add(iThOff) >= iTh {
        let iTemp = if iLevel < 0 {
            iLevel.wrapping_neg()
        } else {
            iLevel
        } >> iModelBits;
        (*pScan.add(1)).uTotal = (*pScan.add(1)).uTotal.wrapping_add(1);
        *pRLCoeffs.add((iNumNonzero * 2) as usize) = 0;
        *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) = if iLevel < 0 { -iTemp } else { iTemp };
        iNumNonzero += 1;
        iRun = 0;
    }

    let mut k: Int = 2;
    while k < iCount {
        iRun += 1;
        iLevel = *pCoeffs.add((*pScan.add(k as usize)).uScan as usize);
        if (iLevel as UInt).wrapping_add(iThOff) >= iTh {
            let iTemp = if iLevel < 0 {
                iLevel.wrapping_neg()
            } else {
                iLevel
            } >> iModelBits;
            (*pScan.add(k as usize)).uTotal = (*pScan.add(k as usize)).uTotal.wrapping_add(1);
            if (*pScan.add(k as usize)).uTotal > (*pScan.add((k - 1) as usize)).uTotal {
                let cTemp = *pScan.add(k as usize);
                *pScan.add(k as usize) = *pScan.add((k - 1) as usize);
                *pScan.add((k - 1) as usize) = cTemp;
            }
            *pRLCoeffs.add((iNumNonzero * 2) as usize) = iRun - 1;
            *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) =
                if iLevel < 0 { -iTemp } else { iTemp };
            iNumNonzero += 1;
            iRun = 0;
        }
        k += 1;
    }

    iNumNonzero
}

/// Original function: `AdaptiveScan` at `original/jxrlib/image/encode/segenc.c:343`.
pub unsafe fn adaptive_scan(
    pCoeffs: *const PixelI,
    pResidual: *mut Int,
    pScan: *mut CAdaptiveScan,
    iModelBits: Int,
    iTrimBits: Int,
    pRLCoeffs: *mut Int,
    iCount: Int,
) -> Int {
    if iModelBits == 0 {
        adaptive_scan_zero(pCoeffs, pScan, pRLCoeffs, iCount)
    } else if iModelBits <= iTrimBits {
        adaptive_scan_trim(pCoeffs, pScan, iModelBits, pRLCoeffs, iCount)
    } else if iTrimBits == 0 && iModelBits < 6 {
        let mut iRun: Int = 0;
        let mut iNumNonzero: Int = 0;
        let iThOff: UInt = (1u32 << iModelBits).wrapping_sub(1);
        let iTh: UInt = iThOff.wrapping_mul(2).wrapping_add(1);

        let mut iLevel = *pCoeffs.add((*pScan.add(1)).uScan as usize);
        if (iLevel as UInt).wrapping_add(iThOff) >= iTh {
            let iTemp1 = if iLevel < 0 {
                iLevel.wrapping_neg()
            } else {
                iLevel
            };
            let iTemp = iTemp1 >> iModelBits;
            *pResidual.add((*pScan.add(1)).uScan as usize) = (iTemp1 & iThOff as Int) * 2;
            (*pScan.add(1)).uTotal = (*pScan.add(1)).uTotal.wrapping_add(1);
            *pRLCoeffs.add((iNumNonzero * 2) as usize) = iRun;
            *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) =
                if iLevel < 0 { -iTemp } else { iTemp };
            iNumNonzero += 1;
            iRun = 0;
        } else {
            iRun += 1;
            *pResidual.add((*pScan.add(1)).uScan as usize) = G_RES[(iLevel + 32) as usize];
        }

        let mut k: Int = 2;
        while k < iCount {
            let sk = (*pScan.add(k as usize)).uScan as usize;
            iLevel = *pCoeffs.add(sk);
            if (iLevel as UInt).wrapping_add(iThOff) >= iTh {
                let iSign: Int = if iLevel < 0 { -1 } else { 0 };
                let iTemp1 = (iSign ^ iLevel) - iSign;
                let iTemp = iTemp1 >> iModelBits;
                *pResidual.add(sk) = (iTemp1 & iThOff as Int) * 2;
                (*pScan.add(k as usize)).uTotal = (*pScan.add(k as usize)).uTotal.wrapping_add(1);
                if (*pScan.add(k as usize)).uTotal > (*pScan.add((k - 1) as usize)).uTotal {
                    let cTemp = *pScan.add(k as usize);
                    *pScan.add(k as usize) = *pScan.add((k - 1) as usize);
                    *pScan.add((k - 1) as usize) = cTemp;
                }
                *pRLCoeffs.add((iNumNonzero * 2) as usize) = iRun;
                *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) = (iTemp ^ iSign) - iSign;
                iNumNonzero += 1;
                iRun = 0;
            } else {
                iRun += 1;
                *pResidual.add(sk) = G_RES[(iLevel + 32) as usize];
            }
            k += 1;
        }
        iNumNonzero
    } else {
        let mut iRun: Int = 0;
        let mut iNumNonzero: Int = 0;
        let iThOff: UInt = (1u32 << iModelBits).wrapping_sub(1);
        let iTh: UInt = iThOff.wrapping_mul(2).wrapping_add(1);

        let mut iLevel = *pCoeffs.add((*pScan.add(1)).uScan as usize);
        if (iLevel as UInt).wrapping_add(iThOff) >= iTh {
            let iTemp1 = if iLevel < 0 {
                iLevel.wrapping_neg()
            } else {
                iLevel
            };
            let iTemp = iTemp1 >> iModelBits;
            *pResidual.add((*pScan.add(1)).uScan as usize) =
                ((iTemp1 & iThOff as Int) >> iTrimBits) * 2;
            (*pScan.add(1)).uTotal = (*pScan.add(1)).uTotal.wrapping_add(1);
            *pRLCoeffs.add((iNumNonzero * 2) as usize) = iRun;
            *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) =
                if iLevel < 0 { -iTemp } else { iTemp };
            iNumNonzero += 1;
            iRun = 0;
        } else {
            iRun += 1;
            let mut iTemp = if iLevel < 0 { -1 } else { 0 };
            iLevel = ((iLevel + iTemp) >> iTrimBits) - iTemp;
            iTemp = if iLevel < 0 { -1 } else { 0 };
            *pResidual.add((*pScan.add(1)).uScan as usize) =
                (iLevel ^ iTemp) * 4 + (6 & iTemp) + (iLevel != 0) as Int;
        }

        let mut k: Int = 2;
        while k < iCount {
            let sk = (*pScan.add(k as usize)).uScan as usize;
            iLevel = *pCoeffs.add(sk);
            if (iLevel as UInt).wrapping_add(iThOff) >= iTh {
                let iTemp1 = if iLevel < 0 {
                    iLevel.wrapping_neg()
                } else {
                    iLevel
                };
                let iTemp = iTemp1 >> iModelBits;
                *pResidual.add(sk) = ((iTemp1 & iThOff as Int) >> iTrimBits) * 2;
                (*pScan.add(k as usize)).uTotal = (*pScan.add(k as usize)).uTotal.wrapping_add(1);
                if (*pScan.add(k as usize)).uTotal > (*pScan.add((k - 1) as usize)).uTotal {
                    let cTemp = *pScan.add(k as usize);
                    *pScan.add(k as usize) = *pScan.add((k - 1) as usize);
                    *pScan.add((k - 1) as usize) = cTemp;
                }
                *pRLCoeffs.add((iNumNonzero * 2) as usize) = iRun;
                *pRLCoeffs.add((iNumNonzero * 2 + 1) as usize) =
                    if iLevel < 0 { -iTemp } else { iTemp };
                iNumNonzero += 1;
                iRun = 0;
            } else {
                iRun += 1;
                let mut iTemp = if iLevel < 0 { -1 } else { 0 };
                iLevel = ((iLevel + iTemp) >> iTrimBits) - iTemp;
                iTemp = if iLevel < 0 { -1 } else { 0 };
                *pResidual.add(sk) = (iLevel ^ iTemp) * 4 + (6 & iTemp) + (iLevel != 0) as Int;
            }
            k += 1;
        }
        iNumNonzero
    }
}

/// Original function: `EncodeMacroblockLowpass` at `original/jxrlib/image/encode/segenc.c:475`.
pub unsafe fn encode_macroblock_lowpass(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    _i_mbx: Int,
    _i_mby: Int,
) -> Int {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = (*p_sc).m_param.cNumChannels as Int;
    let mut i_full_channels = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        i_channels
    };
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let p_io = (*p_context).m_pIOLP;
    let p_scan = (*p_context).m_aScanLowpass.as_mut_ptr();
    let mut i_run: Int;
    let mut i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[0];
    let mut a_buf: [[PixelI; 8]; 2] = [[0; 8]; 2];
    let mut a_laplacian_mean: [Int; 2] = [0, 0];
    let mut p_lm = a_laplacian_mean.as_mut_ptr();
    let mut i_val: Int = 0;
    let mut a_rl_coeffs: [[Int; 32]; MAX_CHANNELS] = [[0; 32]; MAX_CHANNELS];
    let mut i_num_coeffs: [Int; MAX_CHANNELS] = [0; MAX_CHANNELS];
    let mut a_dc: [*const I32; MAX_CHANNELS] = [std::ptr::null(); MAX_CHANNELS];
    let mut a_residual: [[Int; 16]; MAX_CHANNELS] = [[0; 16]; MAX_CHANNELS];

    if i_channels > MAX_CHANNELS as Int {
        return ICERR_ERROR;
    }

    if (*p_sc).WMISCP.bfBitstreamFormat != SPATIAL
        && (*(*p_sc).pTile.add((*p_sc).cTileColumn)).cBitsLP > 0
    {
        encode_qp_index(
            p_io,
            (*p_mb_info).iQIndexLP,
            (*(*p_sc).pTile.add((*p_sc).cTileColumn)).cBitsLP,
        );
    }

    let mut k = 0;
    while k < i_channels {
        a_dc[k as usize] = (*p_mb_info).iBlockDC[k as usize].as_ptr();
        k += 1;
    }

    if (*p_sc).m_bResetRGITotals != 0 {
        let i_scale: Int = 2;
        let mut i_weight: Int = i_scale * 16;
        (*p_scan).uTotal = MAXTOTAL;
        k = 1;
        while k < 16 {
            (*p_scan.add(k as usize)).uTotal = i_weight as U32;
            i_weight -= i_scale;
            k += 1;
        }
    }

    let mut i_channel = 0;
    while i_channel < i_full_channels {
        i_num_coeffs[i_channel as usize] = adaptive_scan(
            a_dc[i_channel as usize],
            a_residual[i_channel as usize].as_mut_ptr(),
            p_scan,
            i_model_bits,
            0,
            a_rl_coeffs[i_channel as usize].as_mut_ptr(),
            16,
        );

        i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[1];
        i_channel += 1;
    }

    if cf == YUV_420 || cf == YUV_422 {
        const A_REMAP: [Int; 7] = [4, 1, 2, 3, 5, 6, 7];
        let p_remap = A_REMAP.as_ptr().add((cf == YUV_420) as usize);
        let i_count = if cf == YUV_420 { 6 } else { 14 };
        let mut i_coef: Int = 0;

        i_run = 0;
        i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[1];

        k = 0;
        while k < i_count {
            let i_index = *p_remap.add((k >> 1) as usize);
            let i_dc = *a_dc[((k & 1) + 1) as usize].add(i_index as usize);
            i_val = if i_dc < 0 { i_dc.wrapping_neg() } else { i_dc } >> i_model_bits;
            a_buf[(k & 1) as usize][i_index as usize] = i_val;

            if i_val != 0 {
                a_rl_coeffs[1][(i_coef * 2) as usize] = i_run;
                a_rl_coeffs[1][(i_coef * 2 + 1) as usize] = if i_dc < 0 { -i_val } else { i_val };
                i_coef += 1;
                i_run = 0;
            } else {
                i_run += 1;
            }
            k += 1;
        }
        i_num_coeffs[1] = i_coef;
    }

    if cf == YUV_420 || cf == YUV_422 {
        i_full_channels = 2;
    }

    if cf == YUV_420 || cf == YUV_422 || cf == YUV_444 {
        let i_cbp: Int;
        let i_max = i_full_channels * 4 - 5;
        let mut i_count_m = (*p_context).m_iCBPCountMax;
        let mut i_count_z = (*p_context).m_iCBPCountZero;

        i_cbp = ((i_num_coeffs[0] > 0) as Int)
            + ((i_num_coeffs[1] > 0) as Int) * 2
            + if i_full_channels == 3 {
                ((i_num_coeffs[2] > 0) as Int) * 4
            } else {
                0
            };

        if i_count_z <= 0 || i_count_m < 0 {
            i_val = i_cbp;
            if i_count_m < i_count_z {
                i_val = i_max - i_cbp;
            }
            if i_val == 0 {
                put_bit16z(p_io, 0, 1);
            } else if i_val == 1 {
                put_bit16z(
                    p_io,
                    ((i_full_channels + 1) & 0x6) as UInt,
                    i_full_channels as UInt,
                );
            } else {
                put_bit16z(
                    p_io,
                    (i_val + i_max + 1) as UInt,
                    (i_full_channels + 1) as UInt,
                );
            }
        } else {
            put_bit16z(p_io, i_cbp as UInt, i_full_channels as UInt);
        }

        i_count_m += 1 - 4 * ((i_cbp == i_max) as Int);
        i_count_z += 1 - 4 * ((i_cbp == 0) as Int);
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
        i_channel = 0;
        while i_channel < i_channels {
            put_bit16z(p_io, (i_num_coeffs[i_channel as usize] > 0) as UInt, 1);
            i_channel += 1;
        }
    }

    i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[0];

    i_channel = 0;
    while i_channel < i_full_channels {
        let p_rl = a_rl_coeffs[i_channel as usize].as_ptr();
        let i_coef = i_num_coeffs[i_channel as usize];

        if i_coef != 0 {
            *p_lm += i_coef;
            if encode_block(
                (i_channel > 0) as Bool,
                p_rl,
                i_coef,
                (*p_context).m_pAHexpt.as_mut_ptr(),
                CTDC,
                p_io,
                (1 + 9 * ((cf == YUV_420 && i_channel == 1) as Int)
                    + ((cf == YUV_422 && i_channel == 1) as Int)) as UInt,
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }
        }

        if i_model_bits != 0 {
            if (cf == YUV_420 || cf == YUV_422) && i_channel != 0 {
                k = 1;
                while k < if cf == YUV_420 { 4 } else { 8 } {
                    let dc_u = *a_dc[1].add(k as usize);
                    let abs_u = if dc_u < 0 { dc_u.wrapping_neg() } else { dc_u };
                    if (*p_context).m_aModelLP.m_iFlcBits[0] > 14
                        || (*p_context).m_aModelLP.m_iFlcBits[1] > 14
                    {
                        put_bit32(p_io, abs_u as UInt, i_model_bits as UInt);
                    } else {
                        put_bit16(p_io, abs_u as UInt, i_model_bits as UInt);
                    }
                    if a_buf[0][k as usize] == 0 && dc_u != 0 {
                        put_bit16z(p_io, (dc_u < 0) as UInt, 1);
                    }

                    let dc_v = *a_dc[2].add(k as usize);
                    let abs_v = if dc_v < 0 { dc_v.wrapping_neg() } else { dc_v };
                    if (*p_context).m_aModelLP.m_iFlcBits[0] > 14
                        || (*p_context).m_aModelLP.m_iFlcBits[1] > 14
                    {
                        put_bit32(p_io, abs_v as UInt, i_model_bits as UInt);
                    } else {
                        put_bit16(p_io, abs_v as UInt, i_model_bits as UInt);
                    }
                    if a_buf[1][k as usize] == 0 && dc_v != 0 {
                        put_bit16z(p_io, (dc_v < 0) as UInt, 1);
                    }

                    k += 1;
                }
            } else {
                k = 1;
                while k < 16 {
                    let residual = a_residual[i_channel as usize][k as usize];
                    put_bit16z(
                        p_io,
                        (residual >> 1) as UInt,
                        (i_model_bits + (residual & 1)) as UInt,
                    );
                    k += 1;
                }
            }
        }

        p_lm = a_laplacian_mean.as_mut_ptr().add(1);
        i_model_bits = (*p_context).m_aModelLP.m_iFlcBits[1];
        i_channel += 1;
    }

    write_is(p_sc, p_io);

    update_model_mb(
        cf,
        i_channels,
        a_laplacian_mean.as_mut_ptr(),
        std::ptr::addr_of_mut!((*p_context).m_aModelLP),
    );

    if (*p_sc).m_bResetContext != 0 {
        adapt_lowpass_enc(p_context);
    }

    ICERR_OK
}

/// Original function: `AdaptLowpassEnc` at `original/jxrlib/image/encode/segenc.c:657`.
pub unsafe fn adapt_lowpass_enc(p_sc: *mut CCodingContext) {
    let mut kk = 0;
    while kk < CONTEXTX + CTDC {
        adapt_discriminant((*p_sc).m_pAHexpt[kk as usize]);
        kk += 1;
    }
}

/// Original function: `AdaptHighpassEnc` at `original/jxrlib/image/encode/segenc.c:665`.
pub unsafe fn adapt_highpass_enc(p_sc: *mut CCodingContext) {
    let mut kk = 0;
    adapt_discriminant((*p_sc).m_pAdaptHuffCBPCY);
    adapt_discriminant((*p_sc).m_pAdaptHuffCBPCY1);
    while kk < CONTEXTX {
        adapt_discriminant((*p_sc).m_pAHexpt[(kk + CONTEXTX + CTDC) as usize]);
        kk += 1;
    }
}

/// Original function: `EncodeSignificantRun` at `original/jxrlib/image/encode/segenc.c:693`.
pub unsafe fn encode_significant_run(
    iRun: Int,
    iMaxRun: Int,
    pAHexpt: *mut CAdaptiveHuffman,
    pOut: *mut tagBitIOInfo,
) {
    let aIndex: [Int; 34] = [
        0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 0, 0, 0, 0, 0, 1,
        2, 3, 4, 4,
    ];

    if iMaxRun < 5 {
        let gLen: [Int; 4] = [3, 3, 2, 1];
        if iMaxRun > 1 {
            put_bit16z(
                pOut,
                (iMaxRun != iRun) as UInt,
                (gLen[(iMaxRun - iRun) as usize] - (4 - iMaxRun)) as UInt,
            );
        }
        return;
    }

    let iBin = gSignificantRunBin[iMaxRun as usize];
    let iIndex = aIndex[(iRun + iBin * 14 - 1) as usize];
    let iFLC = gSignificantRunFixedLength[(iIndex + iBin * 5) as usize];
    put_bit16z(
        pOut,
        *(*pAHexpt).m_pTable.add((iIndex * 2 + 1) as usize) as UInt,
        *(*pAHexpt).m_pTable.add((iIndex * 2 + 2) as usize) as UInt,
    );
    put_bit16(pOut, (iRun + 1) as UInt, iFLC as UInt);
}

/// Original function: `EncodeFirstIndex` at `original/jxrlib/image/encode/segenc.c:735`.
pub unsafe fn encode_first_index(
    bChroma: Bool,
    _iLoc: Int,
    _iCont: Int,
    iIndex: Int,
    iSign: Int,
    ppAHexpt: *mut *mut CAdaptiveHuffman,
    pOut: *mut tagBitIOInfo,
) {
    let pAHexpt = *ppAHexpt.add((bChroma * 3) as usize);
    (*pAHexpt).m_iDiscriminant = (*pAHexpt)
        .m_iDiscriminant
        .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
    (*pAHexpt).m_iDiscriminant1 = (*pAHexpt)
        .m_iDiscriminant1
        .wrapping_add(*(*pAHexpt).m_pDelta1.add(iIndex as usize));
    put_bit16z(
        pOut,
        (*(*pAHexpt).m_pTable.add((iIndex * 2 + 1) as usize) * 2 + iSign) as UInt,
        (*(*pAHexpt).m_pTable.add((iIndex * 2 + 2) as usize) + 1) as UInt,
    );
}

/// Original function: `EncodeIndex` at `original/jxrlib/image/encode/segenc.c:751`.
pub unsafe fn encode_index(
    bChroma: Bool,
    iLoc: Int,
    iCont: Int,
    iIndex: Int,
    iSign: Int,
    ppAHexpt: *mut *mut CAdaptiveHuffman,
    pOut: *mut tagBitIOInfo,
) {
    let iContext = iCont + 1 + bChroma * 3;

    if iLoc < 15 {
        let pAHexpt = *ppAHexpt.add(iContext as usize);
        (*pAHexpt).m_iDiscriminant = (*pAHexpt)
            .m_iDiscriminant
            .wrapping_add(*(*pAHexpt).m_pDelta.add(iIndex as usize));
        (*pAHexpt).m_iDiscriminant1 = (*pAHexpt)
            .m_iDiscriminant1
            .wrapping_add(*(*pAHexpt).m_pDelta1.add(iIndex as usize));
        put_bit16z(
            pOut,
            (*(*pAHexpt).m_pTable.add((iIndex * 2 + 1) as usize) * 2 + iSign) as UInt,
            (*(*pAHexpt).m_pTable.add((iIndex * 2 + 2) as usize) + 1) as UInt,
        );
    } else if iLoc == 15 {
        let gCode: [UInt; 4] = [0, 6, 2, 7];
        let gLen: [UInt; 4] = [1, 3, 2, 3];
        put_bit16z(
            pOut,
            gCode[iIndex as usize] * 2 + iSign as UInt,
            gLen[iIndex as usize] + 1,
        );
    } else {
        put_bit16z(pOut, (iIndex * 2 + iSign) as UInt, 2);
    }
}

/// Original function: `EncodeBlock` at `original/jxrlib/image/encode/segenc.c:777`.
pub unsafe fn encode_block(
    bChroma: Bool,
    aLocalCoef: *const Int,
    iNumNonzero: Int,
    pAHexpt: *mut *mut CAdaptiveHuffman,
    iContextOffset: Int,
    pOut: *mut tagBitIOInfo,
    mut iLocation: UInt,
) -> Int {
    let mut iLev = *aLocalCoef.add(1);
    let iSR = (*aLocalCoef.add(0) == 0) as Int;
    let iSL = ((iLev + 1) as UInt > 2) as Int;
    let mut iSRn = 1;
    if iNumNonzero == 1 {
        iSRn = 0;
    } else if *aLocalCoef.add(2) > 0 {
        iSRn = 2;
    }
    let mut iIndex = iSRn * 4 + iSL * 2 + iSR;
    encode_first_index(
        bChroma,
        iLocation as Int,
        0,
        iIndex,
        (iLev < 0) as Int,
        pAHexpt.add(iContextOffset as usize),
        pOut,
    );
    let mut iCont = iSR & iSRn;
    if iSL != 0 {
        let abs_lev = if iLev < 0 { iLev.wrapping_neg() } else { iLev };
        encode_significant_abs_level(
            (abs_lev - 1) as UInt,
            *pAHexpt.add((6 + iContextOffset + iCont) as usize),
            pOut,
        );
    }
    if iSR == 0 {
        encode_significant_run(
            *aLocalCoef.add(0),
            15 - iLocation as Int,
            *pAHexpt.add(0),
            pOut,
        );
    }
    iLocation = iLocation.wrapping_add((*aLocalCoef.add(0) + 1) as UInt);

    let mut k = 1;
    while k < iNumNonzero {
        if iSRn == 2 {
            encode_significant_run(
                *aLocalCoef.add((k * 2) as usize),
                15 - iLocation as Int,
                *pAHexpt.add(0),
                pOut,
            );
        }
        iLocation = iLocation.wrapping_add((*aLocalCoef.add((k * 2) as usize) + 1) as UInt);
        iSRn = 1;
        if k == iNumNonzero - 1 {
            iSRn = 0;
        } else if *aLocalCoef.add((k * 2 + 2) as usize) > 0 {
            iSRn = 2;
        }
        iLev = *aLocalCoef.add((k * 2 + 1) as usize);
        let iSL = ((iLev + 1) as UInt > 2) as Int;
        iIndex = iSRn * 2 + iSL;
        encode_index(
            bChroma,
            iLocation as Int,
            iCont,
            iIndex,
            (iLev < 0) as Int,
            pAHexpt.add(iContextOffset as usize),
            pOut,
        );

        iCont &= iSRn;
        if iSL != 0 {
            let abs_lev = if iLev < 0 { iLev.wrapping_neg() } else { iLev };
            encode_significant_abs_level(
                (abs_lev - 1) as UInt,
                *pAHexpt.add((6 + iContextOffset + iCont) as usize),
                pOut,
            );
        }
        k += 1;
    }

    ICERR_OK
}

/// Original function: `CodeCoeffs` at `original/jxrlib/image/encode/segenc.c:841`.
pub unsafe fn code_coeffs(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    _i_mbx: Int,
    _i_mby: Int,
    p_io: *mut tagBitIOInfo,
    p_io_fl: *mut tagBitIOInfo,
) -> Int {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channels = (*p_sc).m_param.cNumChannels as Int;
    let i_planes = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        i_channels
    };
    let p_mb_info = std::ptr::addr_of_mut!((*p_sc).MBInfo);
    let mut p_scan: *mut CAdaptiveScan;
    let mut i_n_blocks: Int = 4;
    let mut i_model_bits = (*p_context).m_aModelAC.m_iFlcBits[0];
    let mut i_flex: Int = 0;
    let mut i_trim: Int = 0;
    let mut i_mask: Int = 0;
    let mut a_laplacian_mean: [Int; 2] = [0, 0];
    let mut p_lm = a_laplacian_mean.as_mut_ptr();
    let mut b_chroma: Bool = FALSE;

    debug_assert!(i_model_bits < 16);
    if (*p_context).m_iTrimFlexBits <= i_model_bits && (*p_sc).WMISCP.sbSubband != SB_NO_FLEXBITS {
        i_trim = (*p_context).m_iTrimFlexBits;
        i_flex = i_model_bits - (*p_context).m_iTrimFlexBits;
        i_mask = (1 << i_flex) - 1;
    }

    if (*p_sc).WMISCP.sbSubband != SB_NO_FLEXBITS {
        write_is(p_sc, p_io_fl);
    }

    if (*p_mb_info).iOrientation == 1 {
        p_scan = (*p_context).m_aScanVert.as_mut_ptr();
    } else {
        p_scan = (*p_context).m_aScanHoriz.as_mut_ptr();
    }

    let mut i = 0;
    while i < i_planes {
        let mut i_pattern = (*p_mb_info).iCBP[i as usize];

        if cf == YUV_420 {
            i_n_blocks = 6;
            i_pattern += ((*p_mb_info).iCBP[1] << 16) + ((*p_mb_info).iCBP[2] << 20);
        } else if cf == YUV_422 {
            i_n_blocks = 8;
            i_pattern += ((*p_mb_info).iCBP[1] << 16) + ((*p_mb_info).iCBP[2] << 24);
        }

        let mut i_block = 0;
        let mut i_index = 0;
        while i_block < i_n_blocks {
            write_is(p_sc, p_io);
            if p_io != p_io_fl {
                write_is(p_sc, p_io_fl);
            }

            let mut i_subblock = 0;
            while i_subblock < 4 {
                let mut p_coeffs: *const PixelI = std::ptr::null();

                if i_block < 4 {
                    p_coeffs =
                        (*p_sc).pPlane[i as usize].add(blk_offset[i_index as usize] as usize);
                } else if cf == YUV_420 {
                    p_coeffs = (*p_sc).pPlane[(i_block - 3) as usize]
                        .add(blk_offset_uv[i_subblock as usize] as usize);
                } else if cf == YUV_422 {
                    p_coeffs = (*p_sc).pPlane[(1 + ((i_block - 4) >> 1)) as usize]
                        .add(blk_offset_uv_422[((i_block & 1) * 4 + i_subblock) as usize] as usize);
                }

                if (i_pattern & 1) == 0 {
                    if i_flex != 0 {
                        let mut k = 1;
                        while k < 16 {
                            let data = *p_coeffs.add(dct_index[0][k as usize] as usize);
                            let atdata =
                                (if data < 0 { data.wrapping_neg() } else { data }) >> i_trim;
                            let mut word = atdata & i_mask;
                            let mut len = i_flex;
                            if atdata != 0 {
                                word += word + ((data < 0) as Int);
                                len += 1;
                            }
                            put_bit16z(p_io_fl, word as UInt, len as UInt);
                            k += 1;
                        }
                    }
                } else {
                    let mut a_local_coef: [Int; 32] = [0; 32];
                    let mut a_residual: [Int; 16] = [0; 16];

                    let i_num_nonzero = adaptive_scan(
                        p_coeffs,
                        a_residual.as_mut_ptr(),
                        p_scan,
                        i_model_bits,
                        i_trim,
                        a_local_coef.as_mut_ptr(),
                        16,
                    );
                    *p_lm += i_num_nonzero;
                    encode_block(
                        b_chroma,
                        a_local_coef.as_ptr(),
                        i_num_nonzero,
                        (*p_context).m_pAHexpt.as_mut_ptr(),
                        CTDC + CONTEXTX,
                        p_io,
                        1,
                    );

                    if i_flex != 0 {
                        let mut k = 1;
                        while k < 16 {
                            let residual = a_residual[dct_index[0][k as usize] as usize];
                            put_bit16z(
                                p_io_fl,
                                (residual >> 1) as UInt,
                                (i_flex + (residual & 1)) as UInt,
                            );
                            k += 1;
                        }
                    }
                }

                i_subblock += 1;
                i_pattern >>= 1;
                i_index += 1;
            }

            if i_block == 3 {
                i_model_bits = (*p_context).m_aModelAC.m_iFlcBits[1];
                debug_assert!(i_model_bits < 16);
                p_lm = a_laplacian_mean.as_mut_ptr().add(1);
                b_chroma = TRUE;
                i_trim = 0;
                i_flex = 0;
                i_mask = 0;
                if (*p_context).m_iTrimFlexBits <= i_model_bits
                    && (*p_sc).WMISCP.sbSubband != SB_NO_FLEXBITS
                {
                    i_trim = (*p_context).m_iTrimFlexBits;
                    i_flex = i_model_bits - i_trim;
                    i_mask = (1 << i_flex) - 1;
                }
            }
            i_block += 1;
        }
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

/// Original function: `CodeCBP` at `original/jxrlib/image/encode/segenc.c:972`.
pub unsafe fn code_cbp(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    _i_mbx: Int,
    _i_mby: Int,
    p_io: *mut tagBitIOInfo,
) {
    let cf = (*p_sc).m_param.cfColorFormat;
    let i_channel = if cf == NCOMPONENT || cf == CMYK {
        (*p_sc).m_param.cNumChannels as Int
    } else {
        1
    };
    let mut i_diff_cbpcu: Int;
    let mut i_diff_cbpcv: Int;
    let mut i_diff_cbpcy: Int;
    let mut i_dy: Int;
    let mut i_block: Int;
    let mut i: Int;
    let mut k: Int;
    const A_NUM_ONES: [Int; 16] = [0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4];
    const A_TAB_LEN: [Int; 16] = [0, 2, 2, 2, 2, 2, 3, 2, 2, 3, 3, 2, 3, 2, 2, 0];
    const A_TAB_CODE: [Int; 16] = [0, 0, 1, 0, 2, 1, 4, 3, 3, 5, 6, 2, 7, 1, 0, 0];
    let mut p_ah: *mut CAdaptiveHuffman;
    let mut i_count: Int;
    let mut i_pattern: Int;
    let mut i_code: Int;
    let mut i_code_u: Int = 0;
    let mut i_code_v: Int = 0;

    pred_cbp_enc(p_sc, p_context);
    write_is(p_sc, p_io);

    i_diff_cbpcu = (*p_sc).MBInfo.iDiffCBP[1];
    i_diff_cbpcv = (*p_sc).MBInfo.iDiffCBP[2];

    i = 0;
    while i < i_channel {
        i_diff_cbpcy = (*p_sc).MBInfo.iDiffCBP[i as usize];

        if cf == YUV_420 {
            i_diff_cbpcy = (i_diff_cbpcy & 0xf)
                + ((i_diff_cbpcu & 1) << 4)
                + ((i_diff_cbpcv & 1) << 5)
                + ((i_diff_cbpcy & 0x00f0) << 2)
                + ((i_diff_cbpcu & 2) << 9)
                + ((i_diff_cbpcv & 2) << 10)
                + ((i_diff_cbpcy & 0x0f00) << 4)
                + ((i_diff_cbpcu & 4) << 14)
                + ((i_diff_cbpcv & 4) << 15)
                + ((i_diff_cbpcy & 0xf000) << 6)
                + ((i_diff_cbpcu & 8) << 19)
                + ((i_diff_cbpcv & 8) << 20);
        } else if cf == YUV_422 {
            i_diff_cbpcy = (i_diff_cbpcy & 0xf)
                + ((i_diff_cbpcu & 1) << 4)
                + ((i_diff_cbpcu & 4) << 3)
                + ((i_diff_cbpcv & 1) << 6)
                + ((i_diff_cbpcv & 4) << 5)
                + ((i_diff_cbpcy & 0x00f0) << 4)
                + ((i_diff_cbpcu & 2) << 11)
                + ((i_diff_cbpcu & 8) << 10)
                + ((i_diff_cbpcv & 2) << 13)
                + ((i_diff_cbpcv & 8) << 12)
                + ((i_diff_cbpcy & 0x0f00) << 8)
                + ((i_diff_cbpcu & 16) << 16)
                + ((i_diff_cbpcu & 64) << 15)
                + ((i_diff_cbpcv & 16) << 18)
                + ((i_diff_cbpcv & 64) << 17)
                + ((i_diff_cbpcy & 0xf000) << 12)
                + ((i_diff_cbpcu & 32) << 23)
                + ((i_diff_cbpcu & 128) << 22)
                + ((i_diff_cbpcv & 32) << 25)
                + ((i_diff_cbpcv & 128) << 24);
        }

        i_pattern = 0;
        i_dy = i_diff_cbpcy;
        if cf == YUV_444 {
            i_dy |= i_diff_cbpcu | i_diff_cbpcv;
        }

        i_block = 0;
        while i_block < 4 {
            if cf == YUV_422 {
                i_pattern |= (((i_dy & 0xff) != 0) as Int) * 0x10;
                i_dy >>= 8;
            } else if cf == YUV_420 {
                i_pattern |= (((i_dy & 0x3f) != 0) as Int) * 0x10;
                i_dy >>= 6;
            } else {
                i_pattern |= (((i_dy & 0xf) != 0) as Int) * 0x10;
                i_dy >>= 4;
            }
            i_pattern >>= 1;
            i_block += 1;
        }

        p_ah = (*p_context).m_pAdaptHuffCBPCY1;
        i_count = A_NUM_ONES[i_pattern as usize];
        put_bit16z(
            p_io,
            *(*p_ah).m_pTable.add((i_count * 2 + 1) as usize) as _,
            *(*p_ah).m_pTable.add((i_count * 2 + 2) as usize) as _,
        );
        (*p_ah).m_iDiscriminant = (*p_ah)
            .m_iDiscriminant
            .wrapping_add(*(*p_ah).m_pDelta.add(i_count as usize));
        if A_TAB_LEN[i_pattern as usize] != 0 {
            put_bit16z(
                p_io,
                A_TAB_CODE[i_pattern as usize] as _,
                A_TAB_LEN[i_pattern as usize] as _,
            );
        }

        i_block = 0;
        while i_block < 4 {
            if cf == YUV_444 {
                i_code = i_diff_cbpcy & 0xf;
                i_code_u = i_diff_cbpcu & 0xf;
                i_code_v = i_diff_cbpcv & 0xf;
                i_code |= ((i_code_u != 0) as Int) << 4;
                i_code |= ((i_code_v != 0) as Int) << 5;
                i_diff_cbpcy >>= 4;
                i_diff_cbpcu >>= 4;
                i_diff_cbpcv >>= 4;
            } else if cf == YUV_422 {
                i_code = i_diff_cbpcy & 0xff;
                i_diff_cbpcy >>= 8;
            } else if cf == YUV_420 {
                i_code = i_diff_cbpcy & 0x3f;
                i_diff_cbpcy >>= 6;
            } else {
                i_code = i_diff_cbpcy & 0xf;
                i_diff_cbpcy >>= 4;
            }

            if i_code != 0 {
                const G_TAB0: [Int; 16] = [0, 1, 1, 2, 1, 3, 3, 4, 1, 3, 3, 4, 2, 4, 4, 5];
                const G_FL0: [Int; 16] = [0, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 0];
                const G_CODE0: [Int; 16] = [0, 0, 1, 0, 2, 0, 1, 0, 3, 2, 3, 1, 1, 2, 3, 0];
                let val: Int;
                let mut i_chroma = i_code >> 4;
                i_code &= 0xf;

                if cf == YUV_422 {
                    i_code_u = i_chroma & 3;
                    i_code_v = (i_chroma >> 2) & 3;
                    i_chroma = if i_code_u == 0 { 0 } else { 1 };
                    if i_code_v != 0 {
                        i_chroma += 2;
                    }
                }

                if i_chroma != 0 {
                    if G_TAB0[i_code as usize] > 2 {
                        val = 8;
                    } else {
                        val = G_TAB0[i_code as usize] + 6 - 1;
                    }
                } else {
                    val = G_TAB0[i_code as usize] - 1;
                }
                p_ah = (*p_context).m_pAdaptHuffCBPCY;
                put_bit16z(
                    p_io,
                    *(*p_ah).m_pTable.add((val * 2 + 1) as usize) as _,
                    *(*p_ah).m_pTable.add((val * 2 + 2) as usize) as _,
                );
                (*p_ah).m_iDiscriminant = (*p_ah)
                    .m_iDiscriminant
                    .wrapping_add(*(*p_ah).m_pDelta.add(val as usize));

                if i_chroma != 0 {
                    if i_chroma == 1 {
                        put_bit16z(p_io, 1, 1);
                    } else {
                        put_bit16z(p_io, (3 - i_chroma) as _, 2);
                    }
                }
                if val == 8 {
                    if G_TAB0[i_code as usize] == 3 {
                        put_bit16z(p_io, 1, 1);
                    } else {
                        put_bit16z(p_io, (5 - G_TAB0[i_code as usize]) as _, 2);
                    }
                }
                if G_FL0[i_code as usize] != 0 {
                    put_bit16z(
                        p_io,
                        G_CODE0[i_code as usize] as _,
                        G_FL0[i_code as usize] as _,
                    );
                }

                if cf == YUV_444 {
                    p_ah = (*p_context).m_pAHexpt[1];
                    i_pattern = i_code_u;
                    k = 0;
                    while k < 2 {
                        if i_pattern != 0 {
                            i_count = A_NUM_ONES[i_pattern as usize];
                            i_count -= 1;
                            put_bit16z(
                                p_io,
                                *(*p_ah).m_pTable.add((i_count * 2 + 1) as usize) as _,
                                *(*p_ah).m_pTable.add((i_count * 2 + 2) as usize) as _,
                            );
                            if A_TAB_LEN[i_pattern as usize] != 0 {
                                put_bit16z(
                                    p_io,
                                    A_TAB_CODE[i_pattern as usize] as _,
                                    A_TAB_LEN[i_pattern as usize] as _,
                                );
                            }
                        }
                        i_pattern = i_code_v;
                        k += 1;
                    }
                } else if cf == YUV_422 {
                    i_pattern = i_code_u;
                    k = 0;
                    while k < 2 {
                        if i_pattern != 0 {
                            if i_pattern == 1 {
                                put_bit16z(p_io, 1, 1);
                            } else {
                                put_bit16z(p_io, (3 - i_pattern) as _, 2);
                            }
                        }
                        i_pattern = i_code_v;
                        k += 1;
                    }
                }
            }
            i_block += 1;
        }

        i += 1;
    }
}

/// Original function: `EncodeMacroblockHighpass` at `original/jxrlib/image/encode/segenc.c:1158`.
pub unsafe fn encode_macroblock_highpass(
    p_sc: *mut CWMImageStrCodec,
    p_context: *mut CCodingContext,
    i_mbx: Int,
    i_mby: Int,
) -> Int {
    let p_io = (*p_context).m_pIOAC;
    let p_io_fl = (*p_context).m_pIOFL;

    if (*p_sc).WMISCP.bfBitstreamFormat != SPATIAL
        && (*(*p_sc).pTile.add((*p_sc).cTileColumn)).cBitsHP > 0
    {
        encode_qp_index(
            p_io,
            (*p_sc).MBInfo.iQIndexHP,
            (*(*p_sc).pTile.add((*p_sc).cTileColumn)).cBitsHP,
        );
    }

    if (*p_sc).m_bResetRGITotals != 0 {
        let i_scale: Int = 2;
        let mut i_weight: Int = i_scale * 16;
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

    code_cbp(p_sc, p_context, i_mbx, i_mby, p_io);
    if code_coeffs(p_sc, p_context, i_mbx, i_mby, p_io, p_io_fl) != ICERR_OK {
        return ICERR_ERROR;
    }

    if (*p_sc).m_bResetContext != 0 {
        adapt_highpass_enc(p_context);
    }

    ICERR_OK
}
