// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::adapthuff::{allocate, DECODER};
use crate::image::sys::common::{CAdaptiveHuffman, NUMVLCTABLES};
use crate::image::sys::image::{init_zigzag_scan, reset_coding_context};
use crate::image::sys::strcodec::{CCodingContext, CWMImageStrCodec};
use crate::jxrgluelib::jxrglue::{CMYK, NCOMPONENT, Y_ONLY};
use crate::{Bool, CccOpaque, CccTodo, Int, ICERR_ERROR, ICERR_OK};

use super::segdec::{adapt_highpass_dec, adapt_lowpass_dec};

/// Original struct: `CWMDecoderParameters` at `original/jxrlib/image/decode/decode.h:32`.
#[derive(Debug, Clone, Default)]
pub struct CWMDecoderParameters {
    pub bDecodeFullFrame: Bool,
    pub bDecodeFullWidth: Bool,
    pub bSkipFlexbits: Bool,
    pub cThumbnailScale: usize,
    pub bDecodeHP: Bool,
    pub bDecodeLP: Bool,
    pub cROILeftX: usize,
    pub cROIRightX: usize,
    pub cROITopY: usize,
    pub cROIBottomY: usize,
    pub pOffsetX: *mut usize,
    pub pOffsetY: *mut usize,
}

/// Original function: `CleanAH` at `original/jxrlib/image/decode/decode.c:53`.
pub unsafe fn clean_ah(ppAdHuff: *mut *mut CAdaptiveHuffman) {
    if !ppAdHuff.is_null() {
        let pAdHuff = *ppAdHuff;
        if !pAdHuff.is_null() {
            libc::free(pAdHuff.cast::<libc::c_void>());
        }
        *ppAdHuff = std::ptr::null_mut();
    }
}

/// Original function: `CleanAHDec` at `original/jxrlib/image/decode/decode.c:66`.
pub unsafe fn clean_ah_dec(p_sc: *mut CCodingContext) {
    let mut kk = 0;

    while kk < NUMVLCTABLES {
        clean_ah(std::ptr::addr_of_mut!((*p_sc).m_pAHexpt[kk as usize]));
        kk += 1;
    }
    clean_ah(std::ptr::addr_of_mut!((*p_sc).m_pAdaptHuffCBPCY));
    clean_ah(std::ptr::addr_of_mut!((*p_sc).m_pAdaptHuffCBPCY1));
}

/// Original function: `InitializeAH` at `original/jxrlib/image/decode/decode.c:80`.
pub unsafe fn initialize_ah(pp_ad_huff: *mut *mut CAdaptiveHuffman, i_sym: Int) -> Int {
    let p_ad_huff = allocate(i_sym, DECODER);
    if p_ad_huff.is_null() {
        if !p_ad_huff.is_null() {
            libc::free(p_ad_huff.cast::<libc::c_void>());
        }
        *pp_ad_huff = std::ptr::null_mut();
        libc::printf(b"Insufficient memory to init decoder.\n\0".as_ptr().cast());
        return ICERR_ERROR;
    }

    *pp_ad_huff = p_ad_huff;
    ICERR_OK
}

/// Original function: `AllocateCodingContextDec` at `original/jxrlib/image/decode/decode.c:113`.
pub unsafe fn allocate_coding_context_dec(p_sc: *mut CWMImageStrCodec, i_num_contexts: Int) -> Int {
    const A_ALPHABET: [Int; NUMVLCTABLES as usize] = [
        5, 4, 8, 7, 7, 12, 6, 6, 12, 6, 6, 7, 7, 12, 6, 6, 12, 6, 6, 7, 7,
    ];

    if i_num_contexts > crate::image::sys::windowsmediaphoto::MAX_TILES as Int || i_num_contexts < 1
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

        if initialize_ah(
            std::ptr::addr_of_mut!((*p_context).m_pAdaptHuffCBPCY),
            i_cbp_size,
        ) != ICERR_OK
        {
            return ICERR_ERROR;
        }
        if initialize_ah(std::ptr::addr_of_mut!((*p_context).m_pAdaptHuffCBPCY1), 5) != ICERR_OK {
            return ICERR_ERROR;
        }

        let mut k = 0;
        while k < NUMVLCTABLES {
            if initialize_ah(
                std::ptr::addr_of_mut!((*p_context).m_pAHexpt[k as usize]),
                A_ALPHABET[k as usize],
            ) != ICERR_OK
            {
                return ICERR_ERROR;
            }
            k += 1;
        }

        reset_coding_context_dec(p_context);
        i += 1;
    }

    ICERR_OK
}

/// Original function: `ResetCodingContextDec` at `original/jxrlib/image/decode/decode.c:162`.
pub unsafe fn reset_coding_context_dec(p_context: *mut CCodingContext) {
    (*(*p_context).m_pAdaptHuffCBPCY).m_bInitialize = 0;
    (*(*p_context).m_pAdaptHuffCBPCY1).m_bInitialize = 0;
    let mut k = 0;
    while k < NUMVLCTABLES {
        (*(*p_context).m_pAHexpt[k as usize]).m_bInitialize = 0;
        k += 1;
    }

    adapt_lowpass_dec(p_context);
    adapt_highpass_dec(p_context);

    init_zigzag_scan(p_context);
    reset_coding_context(p_context);
}

/// Original function: `FreeCodingContextDec` at `original/jxrlib/image/decode/decode.c:184`.
pub unsafe fn free_coding_context_dec(p_sc: *mut CWMImageStrCodec) {
    let i_contexts = (*p_sc).cNumCodingContext as Int;

    if i_contexts > 0 && !(*p_sc).m_pCodingContext.is_null() {
        let mut i = 0;
        while i < i_contexts {
            let p_context = (*p_sc).m_pCodingContext.add(i as usize);
            clean_ah(std::ptr::addr_of_mut!((*p_context).m_pAdaptHuffCBPCY));
            clean_ah(std::ptr::addr_of_mut!((*p_context).m_pAdaptHuffCBPCY1));
            let mut k = 0;
            while k < NUMVLCTABLES {
                clean_ah(std::ptr::addr_of_mut!((*p_context).m_pAHexpt[k as usize]));
                k += 1;
            }
            i += 1;
        }
        libc::free((*p_sc).m_pCodingContext.cast::<libc::c_void>());
    }
}
