// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::strcodec::{
    tagCWMIMBInfo, tagCWMIPredInfo, tagCWMIQuantizer, CWMImageStrCodec,
};
use crate::jxrgluelib::jxrglue::{COLORFORMAT, NCOMPONENT, YUV_420, YUV_422, Y_ONLY};
use crate::{Bool, PixelI, I32, ICERR_ERROR, ICERR_OK};

pub const SHIFTZERO: I32 = 1;
pub const QPFRACBITS: I32 = 2;

/// Original struct: `tagQPManExp` at `original/jxrlib/image/sys/strPredQuant.c:34`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagQPManExp {
    pub iMan: I32,
    pub iExp: I32,
}

static gs_QPRecipTable: [tagQPManExp; 32] = [
    tagQPManExp { iMan: 0x0, iExp: 0 },
    tagQPManExp { iMan: 0x0, iExp: 0 },
    tagQPManExp { iMan: 0x0, iExp: 1 },
    tagQPManExp {
        iMan: 0xaaaaaaabu32 as I32,
        iExp: 1,
    },
    tagQPManExp { iMan: 0x0, iExp: 2 },
    tagQPManExp {
        iMan: 0xcccccccdu32 as I32,
        iExp: 2,
    },
    tagQPManExp {
        iMan: 0xaaaaaaabu32 as I32,
        iExp: 2,
    },
    tagQPManExp {
        iMan: 0x92492493u32 as I32,
        iExp: 2,
    },
    tagQPManExp { iMan: 0x0, iExp: 3 },
    tagQPManExp {
        iMan: 0xe38e38e4u32 as I32,
        iExp: 3,
    },
    tagQPManExp {
        iMan: 0xcccccccdu32 as I32,
        iExp: 3,
    },
    tagQPManExp {
        iMan: 0xba2e8ba3u32 as I32,
        iExp: 3,
    },
    tagQPManExp {
        iMan: 0xaaaaaaabu32 as I32,
        iExp: 3,
    },
    tagQPManExp {
        iMan: 0x9d89d89eu32 as I32,
        iExp: 3,
    },
    tagQPManExp {
        iMan: 0x92492493u32 as I32,
        iExp: 3,
    },
    tagQPManExp {
        iMan: 0x88888889u32 as I32,
        iExp: 3,
    },
    tagQPManExp { iMan: 0x0, iExp: 4 },
    tagQPManExp {
        iMan: 0xf0f0f0f1u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xe38e38e4u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xd79435e6u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xcccccccdu32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xc30c30c4u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xba2e8ba3u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xb21642c9u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xaaaaaaabu32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0xa3d70a3eu32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0x9d89d89eu32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0x97b425eeu32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0x92492493u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0x8d3dcb09u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0x88888889u32 as I32,
        iExp: 4,
    },
    tagQPManExp {
        iMan: 0x84210843u32 as I32,
        iExp: 4,
    },
];

/// Original function: `remapQP` at `original/jxrlib/image/sys/strPredQuant.c:79`.
pub unsafe fn remap_qp(pQP: *mut tagCWMIQuantizer, iShift: I32, bScaledArith: Bool) {
    let uiQPIndex = (*pQP).iIndex;

    if uiQPIndex == 0 {
        (*pQP).iQP = 1;
        (*pQP).iMan = 0;
        (*pQP).iExp = 0;
        (*pQP).iOffset = 0;
    } else if bScaledArith == 0 {
        let man;
        let exp;
        let ciShift = SHIFTZERO - (SHIFTZERO + QPFRACBITS);

        if (*pQP).iIndex < 32 {
            man = (((*pQP).iIndex as I32) + 3) >> 2;
            exp = ciShift + 2;
        } else if (*pQP).iIndex < 48 {
            man = (16 + (((*pQP).iIndex as I32) & 0xf) + 1) >> 1;
            exp = (((*pQP).iIndex as I32 >> 4) - 1) + 1 + ciShift;
        } else {
            man = 16 + (((*pQP).iIndex as I32) & 0xf);
            exp = (((*pQP).iIndex as I32 >> 4) - 1) + ciShift;
        }

        (*pQP).iQP = man.wrapping_shl(exp as u32);
        (*pQP).iMan = gs_QPRecipTable[man as usize].iMan;
        (*pQP).iExp = gs_QPRecipTable[man as usize].iExp + exp;
        (*pQP).iOffset = ((*pQP).iQP.wrapping_mul(3).wrapping_add(1)) >> 3;
    } else {
        let man;
        let exp;

        if (*pQP).iIndex < 16 {
            man = (*pQP).iIndex as I32;
            exp = iShift;
        } else {
            man = 16 + (((*pQP).iIndex as I32) & 0xf);
            exp = (((*pQP).iIndex as I32 >> 4) - 1) + iShift;
        }

        (*pQP).iQP = man.wrapping_shl(exp as u32);
        (*pQP).iMan = gs_QPRecipTable[man as usize].iMan;
        (*pQP).iExp = gs_QPRecipTable[man as usize].iExp + exp;
        (*pQP).iOffset = ((*pQP).iQP.wrapping_mul(3).wrapping_add(1)) >> 3;
    }
}

/// Original function: `allocatePredInfo` at `original/jxrlib/image/sys/strPredQuant.c:125`.
pub unsafe fn allocate_pred_info(p_sc: *mut CWMImageStrCodec) -> I32 {
    let mb_width = (*p_sc).cmbWidth;
    let i_channels = (*p_sc).m_param.cNumChannels;
    let b32_bit = std::mem::size_of::<usize>() == 4;

    if b32_bit
        && (((mb_width >> 16)
            .wrapping_mul(i_channels)
            .wrapping_mul(2)
            .wrapping_mul(std::mem::size_of::<tagCWMIPredInfo>()))
            & 0xffff0000)
            != 0
    {
        return ICERR_ERROR;
    }

    let p_memory = libc::malloc(
        mb_width
            .wrapping_mul(i_channels)
            .wrapping_mul(2)
            .wrapping_mul(std::mem::size_of::<tagCWMIPredInfo>()),
    )
    .cast::<tagCWMIPredInfo>();
    if p_memory.is_null() {
        return ICERR_ERROR;
    }

    (*p_sc).pPredInfoMemory = p_memory;
    let mut p_memory_walk = p_memory;
    let mut i = 0;
    while i < i_channels {
        (*p_sc).PredInfo[i] = p_memory_walk;
        p_memory_walk = p_memory_walk.add(mb_width);
        (*p_sc).PredInfoPrevRow[i] = p_memory_walk;
        p_memory_walk = p_memory_walk.add(mb_width);

        let mut j = 0;
        while j < mb_width {
            (*(*p_sc).PredInfo[i].add(j)).piAD = (*(*p_sc).PredInfo[i].add(j)).iAD.as_mut_ptr();
            (*(*p_sc).PredInfoPrevRow[i].add(j)).piAD =
                (*(*p_sc).PredInfoPrevRow[i].add(j)).iAD.as_mut_ptr();
            j += 1;
        }
        i += 1;
    }

    ICERR_OK
}

/// Original function: `freePredInfo` at `original/jxrlib/image/sys/strPredQuant.c:158`.
pub unsafe fn free_pred_info(p_sc: *mut CWMImageStrCodec) {
    if !(*p_sc).pPredInfoMemory.is_null() {
        libc::free((*p_sc).pPredInfoMemory.cast::<libc::c_void>());
    }
    (*p_sc).pPredInfoMemory = std::ptr::null_mut();
}

/// Original function: `getACPredMode` at `original/jxrlib/image/sys/strPredQuant.c:166`.
pub unsafe fn get_ac_pred_mode(p_mb_info: *mut tagCWMIMBInfo, cf: COLORFORMAT) -> I32 {
    const ORIENT_WEIGHT: I32 = 4;
    let p_coeffs = (*p_mb_info).iBlockDC[0].as_ptr();
    let mut str_h = (*p_coeffs.add(1)).abs() + (*p_coeffs.add(2)).abs() + (*p_coeffs.add(3)).abs();
    let mut str_v = (*p_coeffs.add(4)).abs() + (*p_coeffs.add(8)).abs() + (*p_coeffs.add(12)).abs();

    if cf != Y_ONLY && cf != NCOMPONENT {
        let p_coeffs_u = (*p_mb_info).iBlockDC[1].as_ptr();
        let p_coeffs_v = (*p_mb_info).iBlockDC[2].as_ptr();

        str_h += (*p_coeffs_u.add(1)).abs() + (*p_coeffs_v.add(1)).abs();
        if cf == YUV_420 {
            str_v += (*p_coeffs_u.add(2)).abs() + (*p_coeffs_v.add(2)).abs();
        } else if cf == YUV_422 {
            str_v += (*p_coeffs_u.add(2)).abs()
                + (*p_coeffs_v.add(2)).abs()
                + (*p_coeffs_u.add(6)).abs()
                + (*p_coeffs_v.add(6)).abs();
            str_h += (*p_coeffs_u.add(5)).abs() + (*p_coeffs_v.add(5)).abs();
        } else {
            str_v += (*p_coeffs_u.add(4)).abs() + (*p_coeffs_v.add(4)).abs();
        }
    }

    if str_h * ORIENT_WEIGHT < str_v {
        1
    } else if str_v * ORIENT_WEIGHT < str_h {
        0
    } else {
        2
    }
}

/// Original function: `getDCACPredMode` at `original/jxrlib/image/sys/strPredQuant.c:194`.
pub unsafe fn get_dcac_pred_mode(p_sc: *mut CWMImageStrCodec, mb_x: usize) -> I32 {
    const ORIENT_WEIGHT: I32 = 4;
    let i_dc_mode;
    let mut i_ad_mode = 2;

    if (*p_sc).m_bCtxLeft != 0 && (*p_sc).m_bCtxTop != 0 {
        i_dc_mode = 3;
    } else if (*p_sc).m_bCtxLeft != 0 {
        i_dc_mode = 1;
    } else if (*p_sc).m_bCtxTop != 0 {
        i_dc_mode = 0;
    } else {
        let cf = (*p_sc).m_param.cfColorFormat;
        let i_l = (*(*p_sc).PredInfo[0].add(mb_x - 1)).iDC;
        let i_t = (*(*p_sc).PredInfoPrevRow[0].add(mb_x)).iDC;
        let i_tl = (*(*p_sc).PredInfoPrevRow[0].add(mb_x - 1)).iDC;
        let str_h;
        let str_v;

        if cf == Y_ONLY || cf == NCOMPONENT {
            str_h = (i_tl - i_l).abs();
            str_v = (i_tl - i_t).abs();
        } else {
            let p_tu = (*p_sc).PredInfoPrevRow[1].add(mb_x);
            let p_lu = (*p_sc).PredInfo[1].add(mb_x - 1);
            let p_tlu = p_tu.offset(-1);
            let p_tv = (*p_sc).PredInfoPrevRow[2].add(mb_x);
            let p_lv = (*p_sc).PredInfo[2].add(mb_x - 1);
            let p_tlv = p_tv.offset(-1);
            let scale = if cf == YUV_420 {
                8
            } else if cf == YUV_422 {
                4
            } else {
                2
            };

            str_h = (i_tl - i_l).abs() * scale
                + ((*p_tlu).iDC - (*p_lu).iDC).abs()
                + ((*p_tlv).iDC - (*p_lv).iDC).abs();
            str_v = (i_tl - i_t).abs() * scale
                + ((*p_tlu).iDC - (*p_tu).iDC).abs()
                + ((*p_tlv).iDC - (*p_tv).iDC).abs();
        }
        i_dc_mode = if str_h * ORIENT_WEIGHT < str_v {
            1
        } else if str_v * ORIENT_WEIGHT < str_h {
            0
        } else {
            2
        };
    }

    if i_dc_mode == 1
        && (*p_sc).MBInfo.iQIndexLP as I32 == (*(*p_sc).PredInfoPrevRow[0].add(mb_x)).iQPIndex
    {
        i_ad_mode = 1;
    }
    if i_dc_mode == 0
        && (*p_sc).MBInfo.iQIndexLP as I32 == (*(*p_sc).PredInfo[0].add(mb_x - 1)).iQPIndex
    {
        i_ad_mode = 0;
    }

    i_dc_mode + (i_ad_mode << 2)
}

/// Original function: `copyAC` at `original/jxrlib/image/sys/strPredQuant.c:236`.
pub unsafe fn copy_ac(src: *const PixelI, dst: *mut PixelI) {
    *dst.add(0) = *src.add(1);
    *dst.add(1) = *src.add(2);
    *dst.add(2) = *src.add(3);
    *dst.add(3) = *src.add(4);
    *dst.add(4) = *src.add(8);
    *dst.add(5) = *src.add(12);
}

/// Original function: `updatePredInfo` at `original/jxrlib/image/sys/strPredQuant.c:250`.
pub unsafe fn update_pred_info(
    p_sc: *mut CWMImageStrCodec,
    p_mb_info: *mut tagCWMIMBInfo,
    mb_x: usize,
    cf: COLORFORMAT,
) {
    let i_channels = if cf == YUV_420 || cf == YUV_422 {
        1
    } else {
        (*p_sc).m_param.cNumChannels as I32
    };

    let mut i = 0;
    while i < i_channels {
        let p_pred_info = (*p_sc).PredInfo[i as usize].add(mb_x);
        let p = (*p_mb_info).iBlockDC[i as usize].as_ptr();

        (*p_pred_info).iDC = *p.add(0);
        (*p_pred_info).iQPIndex = (*p_mb_info).iQIndexLP as I32;
        copy_ac(p, (*p_pred_info).piAD);

        i += 1;
    }

    if cf == YUV_420 {
        i = 1;
        while i < 3 {
            let p_pred_info = (*p_sc).PredInfo[i as usize].add(mb_x);
            let p = (*p_mb_info).iBlockDC[i as usize].as_ptr();

            (*p_pred_info).iDC = *p.add(0);
            (*p_pred_info).iQPIndex = (*p_mb_info).iQIndexLP as I32;
            *(*p_pred_info).piAD.add(0) = *p.add(1);
            *(*p_pred_info).piAD.add(1) = *p.add(2);

            i += 1;
        }
    } else if cf == YUV_422 {
        i = 1;
        while i < 3 {
            let p_pred_info = (*p_sc).PredInfo[i as usize].add(mb_x);
            let p = (*p_mb_info).iBlockDC[i as usize].as_ptr();

            (*p_pred_info).iQPIndex = (*p_mb_info).iQIndexLP as I32;
            (*p_pred_info).iDC = *p.add(0);
            *(*p_pred_info).piAD.add(0) = *p.add(1);
            *(*p_pred_info).piAD.add(1) = *p.add(2);
            *(*p_pred_info).piAD.add(2) = *p.add(5);
            *(*p_pred_info).piAD.add(3) = *p.add(6);
            *(*p_pred_info).piAD.add(4) = *p.add(4);

            i += 1;
        }
    }
}
