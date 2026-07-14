// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::adapthuff::{allocate, clean, ENCODER};
use crate::image::sys::common::NUMVLCTABLES;
use crate::image::sys::image::{init_zigzag_scan, reset_coding_context};
use crate::image::sys::strcodec::{CCodingContext, CWMImageStrCodec};
use crate::jxrgluelib::jxrglue::{CMYK, NCOMPONENT, Y_ONLY};
use crate::{CccOpaque, CccTodo, Int, ICERR_ERROR, ICERR_OK};

use super::segenc::{adapt_highpass_enc, adapt_lowpass_enc};

/// Original function: `AllocateCodingContextEnc` at `original/jxrlib/image/encode/encode.c:48`.
pub unsafe fn allocate_coding_context_enc(
    p_sc: *mut CWMImageStrCodec,
    i_num_contexts: Int,
    mut i_trim_flex_bits: Int,
) -> Int {
    const A_ALPHABET: [Int; NUMVLCTABLES as usize] = [
        5, 4, 8, 7, 7, 12, 6, 6, 12, 6, 6, 7, 7, 12, 6, 6, 12, 6, 6, 7, 7,
    ];

    if i_trim_flex_bits < 0 {
        i_trim_flex_bits = 0;
    } else if i_trim_flex_bits > 15 {
        i_trim_flex_bits = 15;
    }
    (*p_sc).m_param.bTrimFlexbitsFlag = (i_trim_flex_bits > 0) as i32;

    if i_num_contexts < 1 || i_num_contexts > crate::image::sys::windowsmediaphoto::MAX_TILES as Int
    {
        return ICERR_ERROR;
    }

    if p_sc.is_null() {
        return ICERR_ERROR;
    }

    (*p_sc).m_pCodingContext =
        libc::malloc(i_num_contexts as usize * std::mem::size_of::<CCodingContext>())
            .cast::<CCodingContext>();
    if (*p_sc).m_pCodingContext.is_null() {
        (*p_sc).cNumCodingContext = 0;
        return ICERR_ERROR;
    }
    std::ptr::write_bytes((*p_sc).m_pCodingContext, 0, i_num_contexts as usize);

    (*p_sc).cNumCodingContext = i_num_contexts as usize;
    let i_cbp_size = if (*p_sc).m_param.cfColorFormat == Y_ONLY
        || (*p_sc).m_param.cfColorFormat == NCOMPONENT
        || (*p_sc).m_param.cfColorFormat == CMYK
    {
        5
    } else {
        9
    };

    let mut i = 0;
    while i < i_num_contexts {
        let p_context = (*p_sc).m_pCodingContext.add(i as usize);

        (*p_context).m_pAdaptHuffCBPCY = allocate(i_cbp_size, ENCODER);
        if (*p_context).m_pAdaptHuffCBPCY.is_null() {
            return ICERR_ERROR;
        }
        (*p_context).m_pAdaptHuffCBPCY1 = allocate(5, ENCODER);
        if (*p_context).m_pAdaptHuffCBPCY1.is_null() {
            return ICERR_ERROR;
        }

        let mut k = 0;
        while k < NUMVLCTABLES {
            (*p_context).m_pAHexpt[k as usize] = allocate(A_ALPHABET[k as usize], ENCODER);
            if (*p_context).m_pAHexpt[k as usize].is_null() {
                return ICERR_ERROR;
            }
            k += 1;
        }

        reset_coding_context_enc(p_context);
        (*p_context).m_iTrimFlexBits = i_trim_flex_bits;
        i += 1;
    }

    ICERR_OK
}

/// Original function: `ResetCodingContextEnc` at `original/jxrlib/image/encode/encode.c:107`.
pub unsafe fn reset_coding_context_enc(p_context: *mut CCodingContext) {
    (*(*p_context).m_pAdaptHuffCBPCY).m_bInitialize = 0;
    (*(*p_context).m_pAdaptHuffCBPCY1).m_bInitialize = 0;
    let mut k = 0;
    while k < NUMVLCTABLES {
        (*(*p_context).m_pAHexpt[k as usize]).m_bInitialize = 0;
        k += 1;
    }

    adapt_lowpass_enc(p_context);
    adapt_highpass_enc(p_context);

    init_zigzag_scan(p_context);
    reset_coding_context(p_context);
}

/// Original function: `FreeCodingContextEnc` at `original/jxrlib/image/encode/encode.c:129`.
pub unsafe fn free_coding_context_enc(p_sc: *mut CWMImageStrCodec) {
    let i_contexts = (*p_sc).cNumCodingContext as Int;
    if i_contexts > 0 && !(*p_sc).m_pCodingContext.is_null() {
        let mut i = 0;
        while i < i_contexts {
            let p_context = (*p_sc).m_pCodingContext.add(i as usize);
            clean((*p_context).m_pAdaptHuffCBPCY);
            clean((*p_context).m_pAdaptHuffCBPCY1);
            let mut k = 0;
            while k < NUMVLCTABLES {
                clean((*p_context).m_pAHexpt[k as usize]);
                k += 1;
            }
            i += 1;
        }
        libc::free((*p_sc).m_pCodingContext.cast::<libc::c_void>());
    }
}
