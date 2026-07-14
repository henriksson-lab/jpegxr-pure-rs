// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::decode::jxrtranscode::wm_photo_transcode;
use crate::image::decode::strdec::{
    image_str_dec_decode, image_str_dec_get_info, image_str_dec_init, image_str_dec_term,
};
use crate::image::encode::strenc::{image_str_enc_encode, image_str_enc_init, image_str_enc_term};
use crate::image::sys::windowsmediaphoto::{
    tagCWMImageBufferInfo, tagCWMTranscodingParam, WMPStream, BD_LONG, BD_SHORT, O_MAX, O_NONE,
    O_RCW,
};
use crate::jxrgluelib::jxrglue::{
    pixel_format_lookup, pk_alloc, pk_free, pk_image_decode_create, pk_image_decode_initialize,
    pk_image_decode_release, pk_image_encode_create, tagPKImageDecode, tagPKImageEncode,
    tagPKPixelInfo, tagPKRect, Float, PKPixelFormatGUID, PK_pixfmtBGR, PK_pixfmtHasAlpha,
    BANDEDENCSTATE_ENCODING, BANDEDENCSTATE_INIT, BANDEDENCSTATE_NONBANDEDENCODE,
    BANDEDENCSTATE_UNINITIALIZED, BD_10, BD_16, BD_16F, BD_16S, BD_32, BD_32F, BD_32S, BD_5,
    BD_565, BD_8, CFT_MAX, LOOKUP_FORWARD, NCOMPONENT, YUV_420, Y_ONLY,
};
use crate::jxrgluelib::jxrmeta::{
    buffer_copy_ifd, get_u_long, get_u_short, put_u_long, put_u_short, read_propvar,
    stream_calc_ifd_size, tagWmpDE, write_wmp_de, WMP_tagAlphaByteCount, WMP_tagAlphaDataDiscard,
    WMP_tagAlphaOffset, WMP_tagArtist, WMP_tagCameraMake, WMP_tagCameraModel, WMP_tagCaption,
    WMP_tagCompression, WMP_tagCopyright, WMP_tagDateTime, WMP_tagDocumentName,
    WMP_tagEXIFMetadata, WMP_tagGPSInfoMetadata, WMP_tagHeightResolution, WMP_tagHostComputer,
    WMP_tagIPTCNAAMetadata, WMP_tagIccProfile, WMP_tagImageByteCount, WMP_tagImageDataDiscard,
    WMP_tagImageDescription, WMP_tagImageHeight, WMP_tagImageOffset, WMP_tagImageType,
    WMP_tagImageWidth, WMP_tagPageName, WMP_tagPageNumber, WMP_tagPhotoshopMetadata,
    WMP_tagPixelFormat, WMP_tagRatingStars, WMP_tagRatingValue, WMP_tagSoftware,
    WMP_tagTransformation, WMP_tagWidthResolution, WMP_tagXMPMetadata, WMP_typASCII, WMP_typBYTE,
    WMP_typFLOAT, WMP_typLONG, WMP_typSHORT, WMP_typUNDEFINED, WMP_valWMPhotoID,
    DESCRIPTIVEMETADATA, DPKPROPVARIANT, DPKVT_BYREF, DPKVT_EMPTY, DPKVT_LPSTR, DPKVT_LPWSTR,
    DPKVT_UI1, DPKVT_UI2, DPKVT_UI4, SIZEOF_IFD_ENTRY, WMP_INTEL_ENDIAN,
};
use crate::{
    Bool, CccOpaque, CccTodo, WMP_errAlphaModeCannotBeTranscoded, WMP_errBufferOverflow,
    WMP_errFail, WMP_errInvalidArgument, WMP_errInvalidParameter,
    WMP_errMustBeMultipleOf16LinesUntilLastCall, WMP_errNotYetImplemented, WMP_errOutOfSequence,
    WMP_errPlanarAlphaBandedEncRequiresTempFile, WMP_errSuccess, WMP_errUnsupportedFormat, ERR,
    FALSE, I32, ICERR_OK, TRUE, U16, U32, U8,
};

pub const TEMPFILE_COPYBUF_SIZE: usize = 8192;

/// Original union: `uf` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1544`.
#[derive(Debug, Clone, Default)]
pub struct uf {
    pub uVal: CccOpaque,
    pub fVal: CccOpaque,
}

/// Original function: `CalcMetadataSizeLPSTR` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:39`.
pub unsafe fn calc_metadata_size_lpstr(
    var: DPKPROPVARIANT,
    pcInactiveMetadata: *mut U16,
    pcbOffsetSize: *mut U32,
    pcbCount: *mut U32,
) {
    if DPKVT_EMPTY != var.vt {
        let uiLenWithNull = libc::strlen(var.VT.pszVal).wrapping_add(1) as U32;
        debug_assert_eq!(DPKVT_LPSTR, var.vt);

        if uiLenWithNull > 4 {
            *pcbOffsetSize = (*pcbOffsetSize).wrapping_add(uiLenWithNull);
        }

        if !pcbCount.is_null() {
            *pcbCount = uiLenWithNull;
        }
    } else {
        *pcInactiveMetadata = (*pcInactiveMetadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataSizeLPWSTR` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:60`.
pub unsafe fn calc_metadata_size_lpwstr(
    var: DPKPROPVARIANT,
    pcInactiveMetadata: *mut U16,
    pcbOffsetSize: *mut U32,
    pcbCount: *mut U32,
) {
    if DPKVT_EMPTY != var.vt {
        let mut cch = 0_u32;
        while *var.VT.pwszVal.add(cch as usize) != 0 {
            cch = cch.wrapping_add(1);
        }
        let uiCBWithNull = std::mem::size_of::<U16>() as U32 * cch.wrapping_add(1);
        debug_assert_eq!(DPKVT_LPWSTR, var.vt);

        if uiCBWithNull > 4 {
            *pcbOffsetSize = (*pcbOffsetSize).wrapping_add(uiCBWithNull);
        }

        if !pcbCount.is_null() {
            *pcbCount = uiCBWithNull;
        }
    } else {
        *pcInactiveMetadata = (*pcInactiveMetadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataSizeUI2` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:81`.
pub unsafe fn calc_metadata_size_ui2(
    var: DPKPROPVARIANT,
    pcInactiveMetadata: *mut U16,
    _pcbMetadataSize: *mut U32,
) {
    if DPKVT_EMPTY != var.vt {
        debug_assert_eq!(DPKVT_UI2, var.vt);
    } else {
        *pcInactiveMetadata = (*pcInactiveMetadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataSizeUI4` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:95`.
pub unsafe fn calc_metadata_size_ui4(
    var: DPKPROPVARIANT,
    pcInactiveMetadata: *mut U16,
    _pcbContainer: *mut U32,
) {
    if DPKVT_EMPTY != var.vt {
        debug_assert_eq!(DPKVT_UI4, var.vt);
    } else {
        *pcInactiveMetadata = (*pcInactiveMetadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataOffsetSize` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:109`.
pub unsafe fn calc_metadata_offset_size(
    p_ie: *mut tagPKImageEncode,
    pc_inactive_metadata: *mut U16,
    pcb_metadata_size: *mut U32,
) -> ERR {
    let err = WMP_errSuccess;

    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarImageDescription,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarCameraMake,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarCameraModel,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarSoftware,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarDateTime,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarArtist,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarCopyright,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_ui2(
        (*p_ie).sDescMetadata.pvarRatingStars,
        pc_inactive_metadata,
        pcb_metadata_size,
    );
    calc_metadata_size_ui2(
        (*p_ie).sDescMetadata.pvarRatingValue,
        pc_inactive_metadata,
        pcb_metadata_size,
    );
    calc_metadata_size_lpwstr(
        (*p_ie).sDescMetadata.pvarCaption,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarDocumentName,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarPageName,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );
    calc_metadata_size_ui4(
        (*p_ie).sDescMetadata.pvarPageNumber,
        pc_inactive_metadata,
        pcb_metadata_size,
    );
    calc_metadata_size_lpstr(
        (*p_ie).sDescMetadata.pvarHostComputer,
        pc_inactive_metadata,
        pcb_metadata_size,
        std::ptr::null_mut(),
    );

    err
}

/// Original function: `CopyDescMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:134`.
pub unsafe fn copy_desc_metadata(pvarDst: *mut DPKPROPVARIANT, varSrc: DPKPROPVARIANT) -> ERR {
    let mut err = WMP_errSuccess;
    let uiSize: usize;

    (*pvarDst).vt = varSrc.vt;
    match varSrc.vt {
        DPKVT_LPSTR => {
            (*pvarDst).vt = DPKVT_LPSTR;
            uiSize = libc::strlen(varSrc.VT.pszVal).wrapping_add(1);
            err = pk_alloc(
                std::ptr::addr_of_mut!((*pvarDst).VT.pszVal).cast::<*mut libc::c_void>(),
                uiSize,
            );
            if err != WMP_errSuccess {
                return err;
            }
            std::ptr::copy_nonoverlapping(
                varSrc.VT.pszVal.cast::<u8>(),
                (*pvarDst).VT.pszVal.cast::<u8>(),
                uiSize,
            );
        }
        DPKVT_LPWSTR => {
            (*pvarDst).vt = DPKVT_LPWSTR;
            let mut cch = 0_usize;
            while *varSrc.VT.pwszVal.add(cch) != 0 {
                cch = cch.wrapping_add(1);
            }
            uiSize = std::mem::size_of::<U16>() * cch.wrapping_add(1);
            err = pk_alloc(
                std::ptr::addr_of_mut!((*pvarDst).VT.pszVal).cast::<*mut libc::c_void>(),
                uiSize,
            );
            if err != WMP_errSuccess {
                return err;
            }
            std::ptr::copy_nonoverlapping(
                varSrc.VT.pwszVal.cast::<u8>(),
                (*pvarDst).VT.pwszVal.cast::<u8>(),
                uiSize,
            );
        }
        DPKVT_UI2 => {
            (*pvarDst).VT.uiVal = varSrc.VT.uiVal;
        }
        DPKVT_UI4 => {
            (*pvarDst).VT.ulVal = varSrc.VT.ulVal;
        }
        DPKVT_EMPTY => {
            std::ptr::write_bytes(pvarDst, 0, 1);
            debug_assert_eq!(DPKVT_EMPTY, (*pvarDst).vt);
        }
        _ => {
            debug_assert!(false);
            err = WMP_errNotYetImplemented;
        }
    }

    err
}

/// Original function: `FreeDescMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:182`.
pub unsafe fn free_desc_metadata(pvar: *mut DPKPROPVARIANT) {
    match (*pvar).vt {
        DPKVT_LPSTR => {
            pk_free(std::ptr::addr_of_mut!((*pvar).VT.pszVal).cast::<*mut libc::c_void>());
        }
        DPKVT_LPWSTR => {
            pk_free(std::ptr::addr_of_mut!((*pvar).VT.pwszVal).cast::<*mut libc::c_void>());
        }
        DPKVT_EMPTY | DPKVT_UI2 | DPKVT_UI4 => {}
        _ => {
            debug_assert!(false);
        }
    }
}

/// Original function: `WriteDescMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:206`.
pub unsafe fn write_desc_metadata(
    p_ie: *mut tagPKImageEncode,
    var: DPKPROPVARIANT,
    pwmp_de: *mut tagWmpDE,
    pui_curr_desc_metadata_offset: *mut U32,
    poff_pos: *mut usize,
) -> ERR {
    let p_de_misc = std::ptr::addr_of_mut!((*p_ie).WMP.wmiDEMisc);
    let p_ws = (*p_ie).pStream;
    let mut ui_metadata_offset_size = 0;
    let mut ui_count = 0;
    let mut ui_data_written_to_offset = 0;
    let mut ui_temp = 0;

    if (*p_de_misc).uDescMetadataOffset == 0 || (*p_de_misc).uDescMetadataByteCount == 0 {
        return WMP_errSuccess;
    }

    debug_assert!(*pui_curr_desc_metadata_offset <= (*p_de_misc).uDescMetadataByteCount);

    match var.vt {
        DPKVT_EMPTY => {}
        DPKVT_LPSTR => {
            calc_metadata_size_lpstr(
                var,
                std::ptr::addr_of_mut!(ui_temp),
                std::ptr::addr_of_mut!(ui_metadata_offset_size),
                std::ptr::addr_of_mut!(ui_count),
            );
            (*pwmp_de).uCount = ui_count;
            (*pwmp_de).uValueOrOffset =
                (*p_de_misc).uDescMetadataOffset + *pui_curr_desc_metadata_offset;
            let err = write_wmp_de(
                p_ws,
                poff_pos,
                pwmp_de,
                var.VT.pszVal.cast::<U8>(),
                std::ptr::addr_of_mut!(ui_data_written_to_offset),
            );
            if err != WMP_errSuccess {
                return err;
            }
        }
        DPKVT_LPWSTR => {
            calc_metadata_size_lpwstr(
                var,
                std::ptr::addr_of_mut!(ui_temp),
                std::ptr::addr_of_mut!(ui_metadata_offset_size),
                std::ptr::addr_of_mut!(ui_count),
            );
            (*pwmp_de).uCount = ui_count;
            (*pwmp_de).uValueOrOffset =
                (*p_de_misc).uDescMetadataOffset + *pui_curr_desc_metadata_offset;
            let err = write_wmp_de(
                p_ws,
                poff_pos,
                pwmp_de,
                var.VT.pwszVal.cast::<U8>(),
                std::ptr::addr_of_mut!(ui_data_written_to_offset),
            );
            if err != WMP_errSuccess {
                return err;
            }
        }
        DPKVT_UI2 => {
            calc_metadata_size_ui2(
                var,
                std::ptr::addr_of_mut!(ui_temp),
                std::ptr::addr_of_mut!(ui_metadata_offset_size),
            );
            (*pwmp_de).uCount = 1;
            (*pwmp_de).uValueOrOffset = var.VT.uiVal as U32;
            let err = write_wmp_de(
                p_ws,
                poff_pos,
                pwmp_de,
                std::ptr::null(),
                std::ptr::null_mut(),
            );
            if err != WMP_errSuccess {
                return err;
            }
        }
        DPKVT_UI4 => {
            calc_metadata_size_ui4(
                var,
                std::ptr::addr_of_mut!(ui_temp),
                std::ptr::addr_of_mut!(ui_metadata_offset_size),
            );
            (*pwmp_de).uCount = 1;
            (*pwmp_de).uValueOrOffset = var.VT.ulVal;
            let err = write_wmp_de(
                p_ws,
                poff_pos,
                pwmp_de,
                std::ptr::null(),
                std::ptr::null_mut(),
            );
            if err != WMP_errSuccess {
                return err;
            }
        }
        _ => {
            debug_assert!(false);
            return WMP_errNotYetImplemented;
        }
    }

    *pui_curr_desc_metadata_offset += ui_data_written_to_offset;
    debug_assert!(*pui_curr_desc_metadata_offset <= (*p_de_misc).uDescMetadataByteCount);

    WMP_errSuccess
}

/// Original function: `WriteContainerPre` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:279`.
pub unsafe fn write_container_pre(pIE: *mut tagPKImageEncode) -> ERR {
    let mut err = WMP_errSuccess;
    let _ = err;
    const OFFSET_OF_PFD: U32 = 0x20;
    let pWS = (*pIE).pStream;
    let pDEMisc = std::ptr::addr_of_mut!((*pIE).WMP.wmiDEMisc);
    let mut pi: tagPKPixelInfo = std::mem::zeroed();
    let mut offPos = 0usize;
    let iimm = [0x49_u8, 0x49_u8];
    let mut cbMetadataOffsetSize = 0_u32;
    let mut cInactiveMetadata = 0_u16;
    let mut uiCurrDescMetadataOffset = 0_u32;
    let wmpDEs = [
        tagWmpDE {
            uTag: WMP_tagDocumentName,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageDescription,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCameraMake,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCameraModel,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPageName,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPageNumber,
            uType: WMP_typSHORT,
            uCount: 2,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagSoftware,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagDateTime,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagArtist,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagHostComputer,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagRatingStars,
            uType: WMP_typSHORT,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagRatingValue,
            uType: WMP_typSHORT,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCopyright,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCaption,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagXMPMetadata,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagIPTCNAAMetadata,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPhotoshopMetadata,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagEXIFMetadata,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagIccProfile,
            uType: WMP_typUNDEFINED,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagGPSInfoMetadata,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPixelFormat,
            uType: WMP_typBYTE,
            uCount: 16,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagTransformation,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageWidth,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageHeight,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagWidthResolution,
            uType: WMP_typFLOAT,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagHeightResolution,
            uType: WMP_typFLOAT,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageOffset,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageByteCount,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagAlphaOffset,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagAlphaByteCount,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: U32::MAX,
        },
    ];
    let mut cWmpDEs = wmpDEs.len() as U16;
    let mut i = 0usize;
    let mut pbEXIFMetadata: *mut U8 = std::ptr::null_mut();
    let mut pbGPSInfoMetadata: *mut U8 = std::ptr::null_mut();
    let zero_len = (SIZEOF_IFD_ENTRY as usize) * wmpDEs.len() + std::mem::size_of::<U32>();
    let zero = vec![0_u8; zero_len];
    debug_assert!(zero_len > 0x20);

    'cleanup: loop {
        err = ((*pWS).GetPos.unwrap_unchecked())(pWS, std::ptr::addr_of_mut!(offPos));
        if err < 0 {
            break 'cleanup;
        }
        if offPos != 0 {
            err = WMP_errUnsupportedFormat;
            break 'cleanup;
        }

        err = ((*pWS).Write.unwrap_unchecked())(
            pWS,
            iimm.as_ptr().cast::<libc::c_void>(),
            iimm.len(),
        );
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_short(pWS, offPos, 0x01bc);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_long(pWS, offPos, OFFSET_OF_PFD);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 4;

        (*pDEMisc).uOffPixelFormat = offPos as U32;
        pi.pGUIDPixFmt = std::ptr::addr_of!((*pIE).guidPixFormat);
        err = pixel_format_lookup(std::ptr::addr_of_mut!(pi), LOOKUP_FORWARD);
        if err < 0 {
            break 'cleanup;
        }

        let pGuid = std::ptr::addr_of!((*pIE).guidPixFormat).cast::<U8>();
        err = put_u_long(pWS, offPos, std::ptr::read_unaligned(pGuid.cast::<U32>()));
        if err < 0 {
            break 'cleanup;
        }
        err = put_u_short(
            pWS,
            offPos + 4,
            std::ptr::read_unaligned(pGuid.add(4).cast::<U16>()),
        );
        if err < 0 {
            break 'cleanup;
        }
        err = put_u_short(
            pWS,
            offPos + 6,
            std::ptr::read_unaligned(pGuid.add(6).cast::<U16>()),
        );
        if err < 0 {
            break 'cleanup;
        }
        err = ((*pWS).Write.unwrap_unchecked())(pWS, pGuid.add(8).cast::<libc::c_void>(), 8);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 16;

        err = calc_metadata_offset_size(
            pIE,
            std::ptr::addr_of_mut!(cInactiveMetadata),
            std::ptr::addr_of_mut!(cbMetadataOffsetSize),
        );
        if err < 0 {
            break 'cleanup;
        }
        cWmpDEs = cWmpDEs.wrapping_sub(cInactiveMetadata);

        debug_assert!(offPos <= OFFSET_OF_PFD as usize);
        if offPos < OFFSET_OF_PFD as usize {
            err = ((*pWS).Write.unwrap_unchecked())(
                pWS,
                zero.as_ptr().cast::<libc::c_void>(),
                OFFSET_OF_PFD as usize - offPos,
            );
            if err < 0 {
                break 'cleanup;
            }
        }
        offPos = OFFSET_OF_PFD as usize;

        if (*pIE).WMP.bHasAlpha == 0 || (*pIE).WMP.wmiSCP.uAlphaMode != 2 {
            cWmpDEs = cWmpDEs.wrapping_sub(2);
        }
        if (*pIE).cbXMPMetadataByteCount == 0 {
            cWmpDEs = cWmpDEs.wrapping_sub(1);
        }
        if (*pIE).cbIPTCNAAMetadataByteCount == 0 {
            cWmpDEs = cWmpDEs.wrapping_sub(1);
        }
        if (*pIE).cbPhotoshopMetadataByteCount == 0 {
            cWmpDEs = cWmpDEs.wrapping_sub(1);
        }
        if (*pIE).cbEXIFMetadataByteCount == 0 {
            cWmpDEs = cWmpDEs.wrapping_sub(1);
        }
        if (*pIE).cbColorContext == 0 {
            cWmpDEs = cWmpDEs.wrapping_sub(1);
        }
        if (*pIE).cbGPSInfoMetadataByteCount == 0 {
            cWmpDEs = cWmpDEs.wrapping_sub(1);
        }

        (*pDEMisc).uImageOffset = (offPos
            + std::mem::size_of::<U16>()
            + SIZEOF_IFD_ENTRY as usize * cWmpDEs as usize
            + std::mem::size_of::<U32>()) as U32;

        if cbMetadataOffsetSize > 0 {
            (*pDEMisc).uDescMetadataByteCount = cbMetadataOffsetSize;
            (*pDEMisc).uDescMetadataOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc).uImageOffset.wrapping_add(cbMetadataOffsetSize);
        }
        if (*pIE).cbXMPMetadataByteCount > 0 {
            (*pDEMisc).uXMPMetadataOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pIE).cbXMPMetadataByteCount);
        }
        if (*pIE).cbIPTCNAAMetadataByteCount > 0 {
            (*pDEMisc).uIPTCNAAMetadataOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pIE).cbIPTCNAAMetadataByteCount);
        }
        if (*pIE).cbPhotoshopMetadataByteCount > 0 {
            (*pDEMisc).uPhotoshopMetadataOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pIE).cbPhotoshopMetadataByteCount);
        }
        if (*pIE).cbEXIFMetadataByteCount > 0 {
            (*pDEMisc).uEXIFMetadataOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pDEMisc).uImageOffset & 1);
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pIE).cbEXIFMetadataByteCount);
        }
        if (*pIE).cbColorContext > 0 {
            (*pDEMisc).uColorProfileOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc).uImageOffset.wrapping_add((*pIE).cbColorContext);
        }
        if (*pIE).cbGPSInfoMetadataByteCount > 0 {
            (*pDEMisc).uGPSInfoMetadataOffset = (*pDEMisc).uImageOffset;
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pDEMisc).uImageOffset & 1);
            (*pDEMisc).uImageOffset = (*pDEMisc)
                .uImageOffset
                .wrapping_add((*pIE).cbGPSInfoMetadataByteCount);
        }

        err = put_u_short(pWS, offPos, cWmpDEs);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = ((*pWS).Write.unwrap_unchecked())(
            pWS,
            zero.as_ptr().cast::<libc::c_void>(),
            SIZEOF_IFD_ENTRY as usize * cWmpDEs as usize + std::mem::size_of::<U32>(),
        );
        if err < 0 {
            break 'cleanup;
        }

        let desc = [
            (*pIE).sDescMetadata.pvarDocumentName,
            (*pIE).sDescMetadata.pvarImageDescription,
            (*pIE).sDescMetadata.pvarCameraMake,
            (*pIE).sDescMetadata.pvarCameraModel,
            (*pIE).sDescMetadata.pvarPageName,
            (*pIE).sDescMetadata.pvarPageNumber,
            (*pIE).sDescMetadata.pvarSoftware,
            (*pIE).sDescMetadata.pvarDateTime,
            (*pIE).sDescMetadata.pvarArtist,
            (*pIE).sDescMetadata.pvarHostComputer,
            (*pIE).sDescMetadata.pvarRatingStars,
            (*pIE).sDescMetadata.pvarRatingValue,
            (*pIE).sDescMetadata.pvarCopyright,
            (*pIE).sDescMetadata.pvarCaption,
        ];
        let desc_tags = [
            WMP_tagDocumentName,
            WMP_tagImageDescription,
            WMP_tagCameraMake,
            WMP_tagCameraModel,
            WMP_tagPageName,
            WMP_tagPageNumber,
            WMP_tagSoftware,
            WMP_tagDateTime,
            WMP_tagArtist,
            WMP_tagHostComputer,
            WMP_tagRatingStars,
            WMP_tagRatingValue,
            WMP_tagCopyright,
            WMP_tagCaption,
        ];
        let mut idesc = 0usize;
        while idesc < desc.len() {
            let mut wmpDE = wmpDEs[i].clone();
            i += 1;
            debug_assert_eq!(desc_tags[idesc], wmpDE.uTag);
            err = write_desc_metadata(
                pIE,
                desc[idesc],
                std::ptr::addr_of_mut!(wmpDE),
                std::ptr::addr_of_mut!(uiCurrDescMetadataOffset),
                std::ptr::addr_of_mut!(offPos),
            );
            if err < 0 {
                break 'cleanup;
            }
            idesc += 1;
        }

        let mut wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagXMPMetadata, wmpDE.uTag);
        if (*pIE).cbXMPMetadataByteCount > 0 {
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbXMPMetadataByteCount;
            wmpDE.uValueOrOffset = (*pDEMisc).uXMPMetadataOffset;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                (*pIE).pbXMPMetadata,
                std::ptr::addr_of_mut!(uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagIPTCNAAMetadata, wmpDE.uTag);
        if (*pIE).cbIPTCNAAMetadataByteCount > 0 {
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbIPTCNAAMetadataByteCount;
            wmpDE.uValueOrOffset = (*pDEMisc).uIPTCNAAMetadataOffset;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                (*pIE).pbIPTCNAAMetadata,
                std::ptr::addr_of_mut!(uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagPhotoshopMetadata, wmpDE.uTag);
        if (*pIE).cbPhotoshopMetadataByteCount > 0 {
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbPhotoshopMetadataByteCount;
            wmpDE.uValueOrOffset = (*pDEMisc).uPhotoshopMetadataOffset;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                (*pIE).pbPhotoshopMetadata,
                std::ptr::addr_of_mut!(uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagEXIFMetadata, wmpDE.uTag);
        if (*pIE).cbEXIFMetadataByteCount > 0 {
            let mut uiTemp: U32;
            if ((*pDEMisc).uEXIFMetadataOffset & 1) != 0 {
                err = ((*pWS).SetPos.unwrap_unchecked())(
                    pWS,
                    (*pDEMisc).uEXIFMetadataOffset as usize,
                );
                if err < 0 {
                    break 'cleanup;
                }
                err =
                    ((*pWS).Write.unwrap_unchecked())(pWS, zero.as_ptr().cast::<libc::c_void>(), 1);
                if err < 0 {
                    break 'cleanup;
                }
            }
            (*pDEMisc).uEXIFMetadataOffset = (*pDEMisc)
                .uEXIFMetadataOffset
                .wrapping_add((*pDEMisc).uEXIFMetadataOffset & 1);
            wmpDE.uValueOrOffset = (*pDEMisc).uEXIFMetadataOffset;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                std::ptr::null(),
                std::ptr::null_mut(),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = pk_alloc(
                std::ptr::addr_of_mut!(pbEXIFMetadata).cast::<*mut libc::c_void>(),
                (*pIE).cbEXIFMetadataByteCount as usize,
            );
            if err < 0 {
                break 'cleanup;
            }
            uiTemp = (*pDEMisc).uEXIFMetadataOffset;
            err = buffer_copy_ifd(
                (*pIE).pbEXIFMetadata,
                (*pIE).cbEXIFMetadataByteCount,
                0,
                WMP_INTEL_ENDIAN,
                pbEXIFMetadata.offset(-((*pDEMisc).uEXIFMetadataOffset as isize)),
                (*pDEMisc)
                    .uEXIFMetadataOffset
                    .wrapping_add((*pIE).cbEXIFMetadataByteCount),
                std::ptr::addr_of_mut!(uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pDEMisc).uEXIFMetadataOffset as usize);
            if err < 0 {
                break 'cleanup;
            }
            err = ((*pWS).Write.unwrap_unchecked())(
                pWS,
                pbEXIFMetadata.cast::<libc::c_void>(),
                (*pIE).cbEXIFMetadataByteCount as usize,
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagIccProfile, wmpDE.uTag);
        if (*pIE).cbColorContext > 0 {
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbColorContext;
            wmpDE.uValueOrOffset = (*pDEMisc).uColorProfileOffset;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                (*pIE).pbColorContext,
                std::ptr::addr_of_mut!(uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagGPSInfoMetadata, wmpDE.uTag);
        if (*pIE).cbGPSInfoMetadataByteCount > 0 {
            let mut uiTemp: U32;
            if ((*pDEMisc).uGPSInfoMetadataOffset & 1) != 0 {
                err = ((*pWS).SetPos.unwrap_unchecked())(
                    pWS,
                    (*pDEMisc).uGPSInfoMetadataOffset as usize,
                );
                if err < 0 {
                    break 'cleanup;
                }
                err =
                    ((*pWS).Write.unwrap_unchecked())(pWS, zero.as_ptr().cast::<libc::c_void>(), 1);
                if err < 0 {
                    break 'cleanup;
                }
            }
            (*pDEMisc).uGPSInfoMetadataOffset = (*pDEMisc)
                .uGPSInfoMetadataOffset
                .wrapping_add((*pDEMisc).uGPSInfoMetadataOffset & 1);
            wmpDE.uValueOrOffset = (*pDEMisc).uGPSInfoMetadataOffset;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                std::ptr::null(),
                std::ptr::null_mut(),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = pk_alloc(
                std::ptr::addr_of_mut!(pbGPSInfoMetadata).cast::<*mut libc::c_void>(),
                (*pIE).cbGPSInfoMetadataByteCount as usize,
            );
            if err < 0 {
                break 'cleanup;
            }
            uiTemp = (*pDEMisc).uGPSInfoMetadataOffset;
            err = buffer_copy_ifd(
                (*pIE).pbGPSInfoMetadata,
                (*pIE).cbGPSInfoMetadataByteCount,
                0,
                WMP_INTEL_ENDIAN,
                pbGPSInfoMetadata.offset(-((*pDEMisc).uGPSInfoMetadataOffset as isize)),
                (*pDEMisc)
                    .uGPSInfoMetadataOffset
                    .wrapping_add((*pIE).cbGPSInfoMetadataByteCount),
                std::ptr::addr_of_mut!(uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
            err =
                ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pDEMisc).uGPSInfoMetadataOffset as usize);
            if err < 0 {
                break 'cleanup;
            }
            err = ((*pWS).Write.unwrap_unchecked())(
                pWS,
                pbGPSInfoMetadata.cast::<libc::c_void>(),
                (*pIE).cbGPSInfoMetadataByteCount as usize,
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagPixelFormat, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pDEMisc).uOffPixelFormat;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagTransformation, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).WMP.oOrientation as U32;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageWidth, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).uWidth;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageHeight, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).uHeight;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagWidthResolution, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).fResX.to_bits();
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagHeightResolution, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).fResY.to_bits();
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageOffset, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pDEMisc).uImageOffset;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageByteCount, wmpDE.uTag);
        (*pDEMisc).uOffImageByteCount = offPos as U32;
        wmpDE.uValueOrOffset = 0;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(wmpDE),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err < 0 {
            break 'cleanup;
        }

        if (*pIE).WMP.bHasAlpha != 0 && (*pIE).WMP.wmiSCP.uAlphaMode == 2 {
            wmpDE = wmpDEs[i].clone();
            i += 1;
            debug_assert_eq!(WMP_tagAlphaOffset, wmpDE.uTag);
            (*pDEMisc).uOffAlphaOffset = offPos as U32;
            wmpDE.uValueOrOffset = 0;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                std::ptr::null(),
                std::ptr::null_mut(),
            );
            if err < 0 {
                break 'cleanup;
            }

            wmpDE = wmpDEs[i].clone();
            debug_assert_eq!(WMP_tagAlphaByteCount, wmpDE.uTag);
            (*pDEMisc).uOffAlphaByteCount = offPos as U32;
            wmpDE.uValueOrOffset = 0;
            err = write_wmp_de(
                pWS,
                std::ptr::addr_of_mut!(offPos),
                std::ptr::addr_of!(wmpDE),
                std::ptr::null(),
                std::ptr::null_mut(),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        err = put_u_long(pWS, offPos, 0);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 4;

        debug_assert_eq!(0, offPos & 1);
        if (*pDEMisc).uColorProfileOffset > 0
            || (*pDEMisc).uDescMetadataOffset > 0
            || (*pDEMisc).uXMPMetadataOffset > 0
            || (*pDEMisc).uIPTCNAAMetadataOffset > 0
            || (*pDEMisc).uPhotoshopMetadataOffset > 0
            || (*pDEMisc).uEXIFMetadataOffset > 0
            || (*pDEMisc).uGPSInfoMetadataOffset > 0
        {
            debug_assert!(
                (*pDEMisc).uColorProfileOffset == offPos as U32
                    || (*pDEMisc).uDescMetadataOffset == offPos as U32
                    || (*pDEMisc).uXMPMetadataOffset == offPos as U32
                    || (*pDEMisc).uIPTCNAAMetadataOffset == offPos as U32
                    || (*pDEMisc).uPhotoshopMetadataOffset == offPos as U32
                    || (*pDEMisc).uEXIFMetadataOffset == offPos as U32
                    || (*pDEMisc).uGPSInfoMetadataOffset == offPos as U32
            );
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pDEMisc).uImageOffset as usize);
            if err < 0 {
                break 'cleanup;
            }
            offPos = (*pDEMisc).uImageOffset as usize;
        }
        debug_assert_eq!((*pDEMisc).uImageOffset as usize, offPos);
        break 'cleanup;
    }

    if !pbEXIFMetadata.is_null() {
        pk_free(std::ptr::addr_of_mut!(pbEXIFMetadata).cast::<*mut libc::c_void>());
    }
    if !pbGPSInfoMetadata.is_null() {
        pk_free(std::ptr::addr_of_mut!(pbGPSInfoMetadata).cast::<*mut libc::c_void>());
    }
    err
}

/// Original function: `WriteContainerPost` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:704`.
pub unsafe fn write_container_post(pIE: *mut tagPKImageEncode) -> ERR {
    let pWS = (*pIE).pStream;
    let pDEMisc = std::ptr::addr_of_mut!((*pIE).WMP.wmiDEMisc);
    let mut offPos: usize;

    let mut deImageByteCount = tagWmpDE {
        uTag: WMP_tagImageByteCount,
        uType: WMP_typLONG,
        uCount: 1,
        uValueOrOffset: 0,
    };
    let mut deAlphaOffset = tagWmpDE {
        uTag: WMP_tagAlphaOffset,
        uType: WMP_typLONG,
        uCount: 1,
        uValueOrOffset: 0,
    };
    let mut deAlphaByteCount = tagWmpDE {
        uTag: WMP_tagAlphaByteCount,
        uType: WMP_typLONG,
        uCount: 1,
        uValueOrOffset: 0,
    };

    deImageByteCount.uValueOrOffset = (*pIE).WMP.nCbImage as U32;
    offPos = (*pDEMisc).uOffImageByteCount as usize;
    let mut err = write_wmp_de(
        pWS,
        std::ptr::addr_of_mut!(offPos),
        std::ptr::addr_of!(deImageByteCount),
        std::ptr::null(),
        std::ptr::null_mut(),
    );
    if err != WMP_errSuccess {
        return err;
    }

    if (*pIE).WMP.bHasAlpha != 0 && (*pIE).WMP.wmiSCP.uAlphaMode == 2 {
        deAlphaOffset.uValueOrOffset = (*pIE).WMP.nOffAlpha as U32;
        offPos = (*pDEMisc).uOffAlphaOffset as usize;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(deAlphaOffset),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err != WMP_errSuccess {
            return err;
        }

        deAlphaByteCount.uValueOrOffset = ((*pIE).WMP.nCbAlpha + (*pIE).WMP.nOffAlpha) as U32;
        offPos = (*pDEMisc).uOffAlphaByteCount as usize;
        err = write_wmp_de(
            pWS,
            std::ptr::addr_of_mut!(offPos),
            std::ptr::addr_of!(deAlphaByteCount),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if err != WMP_errSuccess {
            return err;
        }
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_Initialize_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:739`.
pub unsafe fn pk_image_encode_initialize_wmp(
    pIE: *mut tagPKImageEncode,
    pStream: *mut WMPStream,
    pvParam: *mut libc::c_void,
    cbParam: usize,
) -> ERR {
    if std::mem::size_of_val(&(*pIE).WMP.wmiSCP) != cbParam {
        return WMP_errInvalidArgument;
    }

    (*pIE).WMP.wmiSCP = *(pvParam as *mut crate::jxrgluelib::jxrglue::tagWmpStrCodecParam);
    (*pIE).WMP.wmiSCP_Alpha = *(pvParam as *mut crate::jxrgluelib::jxrglue::tagWmpStrCodecParam);
    (*pIE).pStream = pStream;

    (*pIE).WMP.wmiSCP.pWStream = (*pIE).pStream;
    (*pIE).WMP.wmiSCP_Alpha.pWStream = (*pIE).pStream;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_Terminate_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:760`.
pub unsafe fn pk_image_encode_terminate_wmp(_pIE: *mut tagPKImageEncode) -> ERR {
    let err = WMP_errSuccess;
    err
}

/// Original function: `PKImageEncode_EncodeContent_Init` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:769`.
pub unsafe fn pk_image_encode_encode_content_init(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
) -> ERR {
    (*pIE).WMP.wmiI.cWidth = (*pIE).uWidth as usize;
    (*pIE).WMP.wmiI.cHeight = (*pIE).uHeight as usize;
    (*pIE).WMP.wmiI.bdBitDepth = PI.bdBitDepth;
    (*pIE).WMP.wmiI.cBitsPerUnit = PI.cbitUnit as usize;
    (*pIE).WMP.wmiI.bRGB = ((PI.grBit & PK_pixfmtBGR) == 0) as i32;
    (*pIE).WMP.wmiI.cfColorFormat = PI.cfColorFormat;
    (*pIE).WMP.wmiI.oOrientation = (*pIE).WMP.oOrientation;

    if 0 == (pbPixels as usize % 128)
        && 0 == ((*pIE).uWidth % 16)
        && 0 == (cLine % 16)
        && 0 == (cbStride % 128)
    {
        (*pIE).WMP.wmiI.fPaddedUserBuffer = crate::TRUE;
    }

    if PI.cfColorFormat == NCOMPONENT && (PI.grBit & PK_pixfmtHasAlpha) == 0 {
        (*pIE).WMP.wmiSCP.cChannel = PI.cChannel;
    } else {
        (*pIE).WMP.wmiSCP.cChannel = PI.cChannel - 1;
    }

    (*pIE).idxCurrentLine = 0;

    (*pIE).WMP.wmiSCP.fMeasurePerf = crate::TRUE;
    if image_str_enc_init(
        std::ptr::addr_of_mut!((*pIE).WMP.wmiI),
        std::ptr::addr_of_mut!((*pIE).WMP.wmiSCP),
        std::ptr::addr_of_mut!((*pIE).WMP.ctxSC),
    ) != crate::ICERR_OK
    {
        return WMP_errFail;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeContent_Encode` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:819`.
pub unsafe fn pk_image_encode_encode_content_encode(
    pIE: *mut tagPKImageEncode,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: U32 = 0;

    while i < cLine {
        let f420 = (*pIE).WMP.wmiI.cfColorFormat == YUV_420
            || ((*pIE).WMP.wmiSCP.bYUVData != 0 && (*pIE).WMP.wmiSCP.cfColorFormat == YUV_420);
        let mut wmiBI = tagCWMImageBufferInfo {
            pv: std::ptr::null_mut(),
            cLine: 0,
            cbStride: 0,
        };
        wmiBI.pv = pbPixels
            .add((cbStride as usize * i as usize) / if f420 { 2 } else { 1 })
            .cast::<libc::c_void>();
        wmiBI.cLine = std::cmp::min(16, cLine - i) as usize;
        wmiBI.cbStride = cbStride as usize;
        if image_str_enc_encode((*pIE).WMP.ctxSC, std::ptr::addr_of!(wmiBI)) != crate::ICERR_OK {
            return WMP_errFail;
        }
        i += 16;
    }
    (*pIE).idxCurrentLine = (*pIE).idxCurrentLine.wrapping_add(cLine);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeContent_Term` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:845`.
pub unsafe fn pk_image_encode_encode_content_term(pIE: *mut tagPKImageEncode) -> ERR {
    if image_str_enc_term((*pIE).WMP.ctxSC) != crate::ICERR_OK {
        return WMP_errFail;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeContent` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:855`.
pub unsafe fn pk_image_encode_encode_content(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut offPos: usize = 0;

    let mut err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
        (*pIE).pStream,
        std::ptr::addr_of_mut!(offPos),
    );
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nOffImage = offPos as _;

    err = pk_image_encode_encode_content_init(pIE, PI, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    err = pk_image_encode_encode_content_encode(pIE, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    err = pk_image_encode_encode_content_term(pIE);
    if err != WMP_errSuccess {
        return err;
    }

    err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
        (*pIE).pStream,
        std::ptr::addr_of_mut!(offPos),
    );
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbImage = offPos as crate::jxrgluelib::jxrglue::Long - (*pIE).WMP.nOffImage;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha_Init` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:880`.
pub unsafe fn pk_image_encode_encode_alpha_init(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    _cLine: U32,
    _pbPixels: *mut U8,
    _cbStride: U32,
) -> ERR {
    (*pIE).WMP.wmiI_Alpha = (*pIE).WMP.wmiI;

    (*pIE).WMP.wmiI_Alpha.cWidth = (*pIE).uWidth as usize;
    (*pIE).WMP.wmiI_Alpha.cHeight = (*pIE).uHeight as usize;
    (*pIE).WMP.wmiI_Alpha.bdBitDepth = PI.bdBitDepth;
    (*pIE).WMP.wmiI_Alpha.cBitsPerUnit = PI.cbitUnit as usize;
    (*pIE).WMP.wmiI_Alpha.bRGB = ((PI.grBit & PK_pixfmtBGR) == 0) as i32;
    (*pIE).WMP.wmiI.oOrientation = (*pIE).WMP.oOrientation;

    match (*pIE).WMP.wmiI.bdBitDepth {
        BD_8 => {
            (*pIE).WMP.wmiI_Alpha.cLeadingPadding += ((*pIE).WMP.wmiI.cBitsPerUnit >> 3) - 1;
        }
        BD_16 | BD_16S | BD_16F => {
            (*pIE).WMP.wmiI_Alpha.cLeadingPadding +=
                ((*pIE).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<U16>() - 1;
        }
        BD_32 | BD_32S | BD_32F => {
            (*pIE).WMP.wmiI_Alpha.cLeadingPadding +=
                ((*pIE).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<libc::c_float>() - 1;
        }
        BD_5 | BD_10 | BD_565 => {}
        _ => {}
    }

    (*pIE).WMP.wmiI_Alpha.cfColorFormat = Y_ONLY;

    (*pIE).WMP.wmiSCP_Alpha.cfColorFormat = Y_ONLY;

    (*pIE).idxCurrentLine = 0;
    (*pIE).WMP.wmiSCP_Alpha.fMeasurePerf = crate::TRUE;
    if image_str_enc_init(
        std::ptr::addr_of_mut!((*pIE).WMP.wmiI_Alpha),
        std::ptr::addr_of_mut!((*pIE).WMP.wmiSCP_Alpha),
        std::ptr::addr_of_mut!((*pIE).WMP.ctxSC_Alpha),
    ) != crate::ICERR_OK
    {
        return WMP_errFail;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha_Encode` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:945`.
pub unsafe fn pk_image_encode_encode_alpha_encode(
    pIE: *mut tagPKImageEncode,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: U32 = 0;

    while i < cLine {
        let mut wmiBI = tagCWMImageBufferInfo {
            pv: std::ptr::null_mut(),
            cLine: 0,
            cbStride: 0,
        };
        wmiBI.pv = pbPixels
            .add(cbStride as usize * i as usize)
            .cast::<libc::c_void>();
        wmiBI.cLine = std::cmp::min(16, cLine - i) as usize;
        wmiBI.cbStride = cbStride as usize;
        if image_str_enc_encode((*pIE).WMP.ctxSC_Alpha, std::ptr::addr_of!(wmiBI))
            != crate::ICERR_OK
        {
            return WMP_errFail;
        }
        i += 16;
    }
    (*pIE).idxCurrentLine = (*pIE).idxCurrentLine.wrapping_add(cLine);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha_Term` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:969`.
pub unsafe fn pk_image_encode_encode_alpha_term(pIE: *mut tagPKImageEncode) -> ERR {
    if image_str_enc_term((*pIE).WMP.ctxSC_Alpha) != crate::ICERR_OK {
        return WMP_errFail;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:979`.
pub unsafe fn pk_image_encode_encode_alpha(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut offPos: usize = 0;

    let mut err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
        (*pIE).pStream,
        std::ptr::addr_of_mut!(offPos),
    );
    if err != WMP_errSuccess {
        return err;
    }
    if (offPos & 1) != 0 {
        let zero: libc::c_char = 0;
        err = ((*(*pIE).pStream).Write.unwrap_unchecked())(
            (*pIE).pStream,
            std::ptr::addr_of!(zero).cast::<libc::c_void>(),
            1,
        );
        if err != WMP_errSuccess {
            return err;
        }
        offPos += 1;
    }
    (*pIE).WMP.nOffAlpha = offPos as _;

    err = pk_image_encode_encode_alpha_init(pIE, PI, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    err = pk_image_encode_encode_alpha_encode(pIE, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    err = pk_image_encode_encode_alpha_term(pIE);
    if err != WMP_errSuccess {
        return err;
    }

    err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
        (*pIE).pStream,
        std::ptr::addr_of_mut!(offPos),
    );
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbAlpha = offPos as crate::jxrgluelib::jxrglue::Long - (*pIE).WMP.nOffAlpha;

    WMP_errSuccess
}

/// Original function: `SetMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1012`.
pub unsafe fn set_metadata(
    pIE: *mut tagPKImageEncode,
    pbMetadata: *const U8,
    cbMetadata: U32,
    pbSet: *mut *mut U8,
    pcbSet: *mut U32,
) -> ERR {
    let mut err = WMP_errSuccess;

    if (*pIE).fHeaderDone != 0 {
        err = WMP_errOutOfSequence;
        return err;
    }

    pk_free(pbSet.cast::<*mut libc::c_void>());
    *pcbSet = 0;

    err = pk_alloc(pbSet.cast::<*mut libc::c_void>(), cbMetadata as usize);
    if err != WMP_errSuccess {
        return err;
    }
    std::ptr::copy_nonoverlapping(pbMetadata, *pbSet, cbMetadata as usize);
    *pcbSet = cbMetadata;

    err
}

/// Original function: `PKImageEncode_SetColorContext_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1038`.
pub unsafe fn pk_image_encode_set_color_context_wmp(
    pIE: *mut tagPKImageEncode,
    pbColorContext: *const U8,
    cbColorContext: U32,
) -> ERR {
    set_metadata(
        pIE,
        pbColorContext,
        cbColorContext,
        &mut (*pIE).pbColorContext,
        &mut (*pIE).cbColorContext,
    )
}

/// Original function: `PKImageEncode_SetXMPMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1047`.
pub unsafe fn pk_image_encode_set_xmpmetadata_wmp(
    pIE: *mut tagPKImageEncode,
    pbXMPMetadata: *const U8,
    mut cbXMPMetadata: U32,
) -> ERR {
    let mut pbTemp: *mut libc::c_char = std::ptr::null_mut();
    let cbTemp: U32;
    let pszFormatBegin: *mut libc::c_char;
    let cbBuffer: usize;
    let szHDPhotoFormat =
        b"<dc:format>image/vnd.ms-photo</dc:format>\0".as_ptr() as *const libc::c_char;

    if (*pIE).fHeaderDone != 0 {
        return WMP_errOutOfSequence;
    }

    pk_free(std::ptr::addr_of_mut!((*pIE).pbXMPMetadata).cast::<*mut libc::c_void>());
    (*pIE).cbXMPMetadataByteCount = 0;

    cbBuffer = cbXMPMetadata as usize
        + 1
        + b"<dc:format>".len()
        + b"</dc:format>".len()
        + b"<dc:format>image/vnd.ms-photo</dc:format>".len();
    let err = pk_alloc(
        std::ptr::addr_of_mut!(pbTemp).cast::<*mut libc::c_void>(),
        cbBuffer,
    );
    if err != WMP_errSuccess {
        (*pIE).cbXMPMetadataByteCount = 0;
        return err;
    }
    std::ptr::copy_nonoverlapping(pbXMPMetadata, pbTemp.cast::<U8>(), cbXMPMetadata as usize);
    *pbTemp.add(cbXMPMetadata as usize) = 0;
    cbXMPMetadata = libc::strlen(pbTemp) as U32;

    pszFormatBegin = libc::strstr(pbTemp, b"<dc:format>\0".as_ptr() as *const libc::c_char);
    if !pszFormatBegin.is_null() {
        let mut pszFormatEnd = libc::strstr(
            pszFormatBegin,
            b"</dc:format>\0".as_ptr() as *const libc::c_char,
        );
        if pszFormatEnd.is_null() {
            pk_free(std::ptr::addr_of_mut!(pbTemp).cast::<*mut libc::c_void>());
            (*pIE).cbXMPMetadataByteCount = 0;
            return WMP_errFail;
        }
        let pszLessThan = libc::strchr(pszFormatBegin.add(b"<dc:format>".len()), '<' as _);
        if pszLessThan != pszFormatEnd {
            pk_free(std::ptr::addr_of_mut!(pbTemp).cast::<*mut libc::c_void>());
            (*pIE).cbXMPMetadataByteCount = 0;
            return WMP_errFail;
        }
        pszFormatEnd = pszFormatEnd.add(b"</dc:format>".len());

        let format_span = pszFormatEnd.offset_from(pszFormatBegin) as U32;
        cbTemp =
            cbXMPMetadata - format_span + b"<dc:format>image/vnd.ms-photo</dc:format>".len() as U32;
        debug_assert!(cbTemp as usize <= cbBuffer);
        if libc::strncpy(
            pszFormatBegin,
            szHDPhotoFormat,
            cbBuffer - pszFormatBegin.offset_from(pbTemp) as usize,
        ) != pszFormatBegin
        {
            pk_free(std::ptr::addr_of_mut!(pbTemp).cast::<*mut libc::c_void>());
            (*pIE).cbXMPMetadataByteCount = 0;
            return WMP_errBufferOverflow;
        }
        std::ptr::copy_nonoverlapping(
            pbXMPMetadata.add(pszFormatEnd.offset_from(pbTemp) as usize),
            pszFormatBegin
                .add(b"<dc:format>image/vnd.ms-photo</dc:format>".len())
                .cast::<U8>(),
            cbXMPMetadata as usize - pszFormatEnd.offset_from(pbTemp) as usize,
        );
    } else {
        cbTemp = cbXMPMetadata;
    }

    (*pIE).pbXMPMetadata = pbTemp.cast::<U8>();
    (*pIE).cbXMPMetadataByteCount = cbTemp;
    err
}

/// Original function: `PKImageEncode_SetEXIFMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1112`.
pub unsafe fn pk_image_encode_set_exifmetadata_wmp(
    pIE: *mut tagPKImageEncode,
    pbEXIFMetadata: *const U8,
    cbEXIFMetadata: U32,
) -> ERR {
    set_metadata(
        pIE,
        pbEXIFMetadata,
        cbEXIFMetadata,
        &mut (*pIE).pbEXIFMetadata,
        &mut (*pIE).cbEXIFMetadataByteCount,
    )
}

/// Original function: `PKImageEncode_SetGPSInfoMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1120`.
pub unsafe fn pk_image_encode_set_gpsinfo_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    pbGPSInfoMetadata: *const U8,
    cbGPSInfoMetadata: U32,
) -> ERR {
    set_metadata(
        pIE,
        pbGPSInfoMetadata,
        cbGPSInfoMetadata,
        &mut (*pIE).pbGPSInfoMetadata,
        &mut (*pIE).cbGPSInfoMetadataByteCount,
    )
}

/// Original function: `PKImageEncode_SetIPTCNAAMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1128`.
pub unsafe fn pk_image_encode_set_iptcna_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    pbIPTCNAAMetadata: *const U8,
    cbIPTCNAAMetadata: U32,
) -> ERR {
    set_metadata(
        pIE,
        pbIPTCNAAMetadata,
        cbIPTCNAAMetadata,
        &mut (*pIE).pbIPTCNAAMetadata,
        &mut (*pIE).cbIPTCNAAMetadataByteCount,
    )
}

/// Original function: `PKImageEncode_SetPhotoshopMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1136`.
pub unsafe fn pk_image_encode_set_photoshop_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    pbPhotoshopMetadata: *const U8,
    cbPhotoshopMetadata: U32,
) -> ERR {
    set_metadata(
        pIE,
        pbPhotoshopMetadata,
        cbPhotoshopMetadata,
        &mut (*pIE).pbPhotoshopMetadata,
        &mut (*pIE).cbPhotoshopMetadataByteCount,
    )
}

/// Original function: `PKImageEncode_SetDescriptiveMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1144`.
pub unsafe fn pk_image_encode_set_descriptive_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    pSrcMeta: *const DESCRIPTIVEMETADATA,
) -> ERR {
    let pDstMeta = std::ptr::addr_of_mut!((*pIE).sDescMetadata);

    if (*pIE).fHeaderDone != 0 {
        return WMP_errOutOfSequence;
    }

    let mut err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarImageDescription),
        (*pSrcMeta).pvarImageDescription,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarCameraMake),
        (*pSrcMeta).pvarCameraMake,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarCameraModel),
        (*pSrcMeta).pvarCameraModel,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarSoftware),
        (*pSrcMeta).pvarSoftware,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarDateTime),
        (*pSrcMeta).pvarDateTime,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarArtist),
        (*pSrcMeta).pvarArtist,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarCopyright),
        (*pSrcMeta).pvarCopyright,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarRatingStars),
        (*pSrcMeta).pvarRatingStars,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarRatingValue),
        (*pSrcMeta).pvarRatingValue,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarCaption),
        (*pSrcMeta).pvarCaption,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarDocumentName),
        (*pSrcMeta).pvarDocumentName,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarPageName),
        (*pSrcMeta).pvarPageName,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarPageNumber),
        (*pSrcMeta).pvarPageNumber,
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = copy_desc_metadata(
        std::ptr::addr_of_mut!((*pDstMeta).pvarHostComputer),
        (*pSrcMeta).pvarHostComputer,
    );
    if err != WMP_errSuccess {
        return err;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_WritePixels_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1178`.
pub unsafe fn pk_image_encode_write_pixels_wmp(
    pIE: *mut tagPKImageEncode,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut PI: tagPKPixelInfo = std::mem::zeroed();

    debug_assert!(BANDEDENCSTATE_UNINITIALIZED == (*pIE).WMP.eBandedEncState);
    (*pIE).WMP.eBandedEncState = BANDEDENCSTATE_NONBANDEDENCODE;

    PI.pGUIDPixFmt = std::ptr::addr_of!((*pIE).guidPixFormat);
    let mut err = pixel_format_lookup(std::ptr::addr_of_mut!(PI), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.bHasAlpha = ((PI.grBit & PK_pixfmtHasAlpha) != 0) as Bool;

    if (*pIE).fHeaderDone == FALSE {
        err = write_container_pre(pIE);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).fHeaderDone = TRUE;
    }

    err = pk_image_encode_encode_content(pIE, PI, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    if (*pIE).WMP.bHasAlpha != FALSE && (*pIE).WMP.wmiSCP.uAlphaMode == 2 {
        err = pk_image_encode_encode_alpha(pIE, PI, cLine, pbPixels, cbStride);
        if err != WMP_errSuccess {
            return err;
        }
    }

    write_container_post(pIE)
}

/// Original function: `PKImageEncode_WritePixelsBandedBegin_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1220`.
pub unsafe fn pk_image_encode_write_pixels_banded_begin_wmp(
    pIE: *mut tagPKImageEncode,
    pPATempFile: *mut WMPStream,
) -> ERR {
    debug_assert!(BANDEDENCSTATE_UNINITIALIZED == (*pIE).WMP.eBandedEncState);
    (*pIE).WMP.eBandedEncState = BANDEDENCSTATE_INIT;
    (*pIE).WMP.pPATempFile = pPATempFile;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_WritePixelsBanded_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1235`.
pub unsafe fn pk_image_encode_write_pixels_banded_wmp(
    pIE: *mut tagPKImageEncode,
    cLine: U32,
    pbPixels: *mut U8,
    cbStride: U32,
    fLastCall: Bool,
) -> ERR {
    let mut PI: tagPKPixelInfo = std::mem::zeroed();
    let mut fPI = FALSE;
    let eEncStateOrig = (*pIE).WMP.eBandedEncState;
    let pPATempFile = (*pIE).WMP.pPATempFile;

    if fLastCall == FALSE && 0 != cLine % 16 {
        return WMP_errMustBeMultipleOf16LinesUntilLastCall;
    }

    if (*pIE).fHeaderDone == FALSE || BANDEDENCSTATE_INIT == (*pIE).WMP.eBandedEncState {
        PI.pGUIDPixFmt = std::ptr::addr_of!((*pIE).guidPixFormat);
        let err = pixel_format_lookup(std::ptr::addr_of_mut!(PI), LOOKUP_FORWARD);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.bHasAlpha = ((PI.grBit & PK_pixfmtHasAlpha) != 0) as Bool;
        fPI = TRUE;

        if (*pIE).WMP.bHasAlpha != FALSE
            && (*pIE).WMP.wmiSCP.uAlphaMode == 2
            && pPATempFile.is_null()
        {
            return WMP_errPlanarAlphaBandedEncRequiresTempFile;
        }
    }

    if (*pIE).fHeaderDone == FALSE {
        debug_assert!(fPI != FALSE);
        let err = write_container_pre(pIE);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).fHeaderDone = TRUE;
    }

    if BANDEDENCSTATE_INIT == (*pIE).WMP.eBandedEncState {
        let mut offPos: usize = 0;
        let err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
            (*pIE).pStream,
            std::ptr::addr_of_mut!(offPos),
        );
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.nOffImage = offPos as _;

        debug_assert!(fPI != FALSE);
        let err = pk_image_encode_encode_content_init(pIE, PI, cLine, pbPixels, cbStride);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.eBandedEncState = BANDEDENCSTATE_ENCODING;
    }

    let mut err = pk_image_encode_encode_content_encode(pIE, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    if (*pIE).WMP.bHasAlpha != FALSE && (*pIE).WMP.wmiSCP.uAlphaMode == 2 {
        if BANDEDENCSTATE_INIT == eEncStateOrig {
            let mut offStart: usize = 0;

            err = ((*pPATempFile).GetPos.unwrap_unchecked())(
                pPATempFile,
                std::ptr::addr_of_mut!(offStart),
            );
            if err != WMP_errSuccess {
                return err;
            }
            debug_assert_eq!(0, offStart);
            debug_assert!((*pIE).WMP.wmiSCP_Alpha.pWStream == (*pIE).WMP.wmiSCP.pWStream);

            (*pIE).WMP.wmiSCP_Alpha.pWStream = pPATempFile;
            err = pk_image_encode_encode_alpha_init(pIE, PI, cLine, pbPixels, cbStride);
            if err != WMP_errSuccess {
                return err;
            }
        }

        err = pk_image_encode_encode_alpha_encode(pIE, cLine, pbPixels, cbStride);
        if err != WMP_errSuccess {
            return err;
        }
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_WritePixelsBandedEnd_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1305`.
pub unsafe fn pk_image_encode_write_pixels_banded_end_wmp(pIE: *mut tagPKImageEncode) -> ERR {
    let pMainStream = (*pIE).WMP.wmiSCP.pWStream;
    let mut offAlpha: usize = 0;

    debug_assert!(BANDEDENCSTATE_ENCODING == (*pIE).WMP.eBandedEncState);

    let mut err = pk_image_encode_encode_content_term(pIE);
    if err != WMP_errSuccess {
        return err;
    }
    err = ((*pMainStream).GetPos.unwrap_unchecked())(
        (*pIE).pStream,
        std::ptr::addr_of_mut!(offAlpha),
    );
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbImage = offAlpha as crate::jxrgluelib::jxrglue::Long - (*pIE).WMP.nOffImage;

    if (*pIE).WMP.bHasAlpha != FALSE && (*pIE).WMP.wmiSCP.uAlphaMode == 2 {
        let mut cbAlpha: usize = 0;
        let mut cbBytesCopied: usize;
        let pAlphaStream = (*pIE).WMP.wmiSCP_Alpha.pWStream;

        debug_assert!(pAlphaStream != pMainStream);

        err = pk_image_encode_encode_alpha_term(pIE);
        if err != WMP_errSuccess {
            return err;
        }

        err = ((*pAlphaStream).GetPos.unwrap_unchecked())(
            pAlphaStream,
            std::ptr::addr_of_mut!(cbAlpha),
        );
        if err != WMP_errSuccess {
            return err;
        }

        cbBytesCopied = 0;
        err = ((*pAlphaStream).SetPos.unwrap_unchecked())(pAlphaStream, 0);
        if err != WMP_errSuccess {
            return err;
        }
        while cbBytesCopied < cbAlpha {
            let mut rgbBuf = [0 as libc::c_char; TEMPFILE_COPYBUF_SIZE];
            let cbCopy = std::cmp::min(rgbBuf.len(), cbAlpha - cbBytesCopied);

            err = ((*pAlphaStream).Read.unwrap_unchecked())(
                pAlphaStream,
                rgbBuf.as_mut_ptr().cast::<libc::c_void>(),
                cbCopy,
            );
            if err != WMP_errSuccess {
                return err;
            }
            err = ((*pMainStream).Write.unwrap_unchecked())(
                pMainStream,
                rgbBuf.as_ptr().cast::<libc::c_void>(),
                cbCopy,
            );
            if err != WMP_errSuccess {
                return err;
            }

            cbBytesCopied += cbCopy;
        }
        debug_assert_eq!(cbBytesCopied, cbAlpha);

        (*pIE).WMP.nOffAlpha = offAlpha as _;
        (*pIE).WMP.nCbAlpha = cbAlpha as _;
    }

    write_container_post(pIE)
}

/// Original function: `PKImageEncode_Transcode_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1360`.
pub unsafe fn pk_image_encode_transcode_wmp(
    pIE: *mut tagPKImageEncode,
    pID: *mut tagPKImageDecode,
    pParam: *mut tagCWMTranscodingParam,
) -> ERR {
    let mut fResX: Float = 0.0;
    let mut fResY: Float = 0.0;
    let mut pixGUID: PKPixelFormatGUID = std::mem::zeroed();
    let mut tcParamAlpha = tagCWMTranscodingParam::default();
    let mut offPos: usize = 0;
    let fPlanarAlpha: Bool;
    let mut PI: tagPKPixelInfo = std::mem::zeroed();

    let mut pWSDec: *mut WMPStream = std::ptr::null_mut();
    let pWSEnc = (*pIE).pStream;

    let mut err = ((*pID).GetPixelFormat.unwrap_unchecked())(pID, std::ptr::addr_of_mut!(pixGUID));
    if err != WMP_errSuccess {
        return err;
    }
    err = ((*pIE).SetPixelFormat.unwrap_unchecked())(pIE, pixGUID);
    if err != WMP_errSuccess {
        return err;
    }

    err =
        ((*pIE).SetSize.unwrap_unchecked())(pIE, (*pParam).cWidth as I32, (*pParam).cHeight as I32);
    if err != WMP_errSuccess {
        return err;
    }

    err = ((*pID).GetResolution.unwrap_unchecked())(
        pID,
        std::ptr::addr_of_mut!(fResX),
        std::ptr::addr_of_mut!(fResY),
    );
    if err != WMP_errSuccess {
        return err;
    }
    err = ((*pIE).SetResolution.unwrap_unchecked())(pIE, fResX, fResY);
    if err != WMP_errSuccess {
        return err;
    }

    PI.pGUIDPixFmt = std::ptr::addr_of!((*pIE).guidPixFormat);
    err = pixel_format_lookup(std::ptr::addr_of_mut!(PI), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.bHasAlpha =
        (((PI.grBit & PK_pixfmtHasAlpha) != 0) && (2 == (*pParam).uAlphaMode)) as Bool;
    debug_assert!((*pIE).WMP.bHasAlpha == 0 || (*pParam).uAlphaMode == 2);

    PI.pGUIDPixFmt = std::ptr::addr_of!(pixGUID);
    err = pixel_format_lookup(std::ptr::addr_of_mut!(PI), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        return err;
    }
    if (PI.grBit & PK_pixfmtHasAlpha) == 0 && (*pParam).uAlphaMode != 0 {
        return WMP_errAlphaModeCannotBeTranscoded;
    }
    if (PI.grBit & PK_pixfmtHasAlpha) != 0
        && 2 == (*pParam).uAlphaMode
        && (*pID).WMP.bHasAlpha == FALSE
    {
        return WMP_errAlphaModeCannotBeTranscoded;
    }
    if (PI.grBit & PK_pixfmtHasAlpha) != 0
        && 3 == (*pParam).uAlphaMode
        && (*pID).WMP.bHasAlpha != FALSE
    {
        return WMP_errAlphaModeCannotBeTranscoded;
    }
    debug_assert!((*pParam).uAlphaMode <= 3);

    fPlanarAlpha = ((*pIE).WMP.bHasAlpha != FALSE && 2 == (*pParam).uAlphaMode) as Bool;

    err = write_container_pre(pIE);
    if err != WMP_errSuccess {
        return err;
    }

    if fPlanarAlpha != FALSE {
        tcParamAlpha = (*pParam).clone();
    }

    err = ((*pID).GetRawStream.unwrap_unchecked())(pID, std::ptr::addr_of_mut!(pWSDec));
    if err != WMP_errSuccess {
        return err;
    }

    if wm_photo_transcode(pWSDec, pWSEnc, pParam) != ICERR_OK {
        return WMP_errFail;
    }
    err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
        (*pIE).pStream,
        std::ptr::addr_of_mut!(offPos),
    );
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbImage = offPos as crate::jxrgluelib::jxrglue::Long - (*pIE).WMP.nOffImage;

    if fPlanarAlpha != FALSE {
        (*pIE).WMP.nOffAlpha = offPos as _;

        debug_assert!((*pID).WMP.wmiDEMisc.uAlphaOffset > 0);
        err = ((*pWSDec).SetPos.unwrap_unchecked())(
            pWSDec,
            (*pID).WMP.wmiDEMisc.uAlphaOffset as usize,
        );
        if err != WMP_errSuccess {
            return err;
        }

        if wm_photo_transcode(pWSDec, pWSEnc, std::ptr::addr_of_mut!(tcParamAlpha)) != ICERR_OK {
            return WMP_errFail;
        }
        err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())(
            (*pIE).pStream,
            std::ptr::addr_of_mut!(offPos),
        );
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.nCbAlpha = offPos as crate::jxrgluelib::jxrglue::Long - (*pIE).WMP.nOffAlpha;
    }

    write_container_post(pIE)
}

/// Original function: `PKImageEncode_CreateNewFrame_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1438`.
pub unsafe fn pk_image_encode_create_new_frame_wmp(
    _pIE: *mut tagPKImageEncode,
    _pvParam: *mut libc::c_void,
    _cbParam: usize,
) -> ERR {
    let err;

    err = WMP_errNotYetImplemented;

    err
}

/// Original function: `PKImageEncode_Release_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1455`.
pub unsafe fn pk_image_encode_release_wmp(ppIE: *mut *mut tagPKImageEncode) -> ERR {
    let pIE = *ppIE;
    ((*(*pIE).pStream).Close.unwrap_unchecked())(std::ptr::addr_of_mut!((*pIE).pStream));

    pk_free(std::ptr::addr_of_mut!((*pIE).pbColorContext).cast::<*mut libc::c_void>());
    (*pIE).cbColorContext = 0;
    pk_free(std::ptr::addr_of_mut!((*pIE).pbXMPMetadata).cast::<*mut libc::c_void>());
    (*pIE).cbXMPMetadataByteCount = 0;
    pk_free(std::ptr::addr_of_mut!((*pIE).pbEXIFMetadata).cast::<*mut libc::c_void>());
    (*pIE).cbEXIFMetadataByteCount = 0;
    pk_free(std::ptr::addr_of_mut!((*pIE).pbGPSInfoMetadata).cast::<*mut libc::c_void>());
    (*pIE).cbGPSInfoMetadataByteCount = 0;
    pk_free(std::ptr::addr_of_mut!((*pIE).pbIPTCNAAMetadata).cast::<*mut libc::c_void>());
    (*pIE).cbIPTCNAAMetadataByteCount = 0;
    pk_free(std::ptr::addr_of_mut!((*pIE).pbPhotoshopMetadata).cast::<*mut libc::c_void>());
    (*pIE).cbPhotoshopMetadataByteCount = 0;

    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pIE).sDescMetadata.pvarImageDescription
    ));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarCameraMake));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarCameraModel));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarSoftware));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarDateTime));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarArtist));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarCopyright));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarRatingStars));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarRatingValue));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarCaption));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pIE).sDescMetadata.pvarDocumentName
    ));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarPageName));
    free_desc_metadata(std::ptr::addr_of_mut!((*pIE).sDescMetadata.pvarPageNumber));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pIE).sDescMetadata.pvarHostComputer
    ));

    let err = pk_free(ppIE.cast::<*mut libc::c_void>());
    if err != WMP_errSuccess {
        return err;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_Create_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1499`.
pub unsafe fn pk_image_encode_create_wmp(ppIE: *mut *mut tagPKImageEncode) -> ERR {
    let mut err = pk_image_encode_create(ppIE);
    if err != WMP_errSuccess {
        return err;
    }

    let pIE = *ppIE;
    (*pIE).Initialize = Some(pk_image_encode_initialize_wmp);
    (*pIE).Terminate = Some(pk_image_encode_terminate_wmp);
    (*pIE).SetColorContext = Some(pk_image_encode_set_color_context_wmp);
    (*pIE).SetDescriptiveMetadata = Some(pk_image_encode_set_descriptive_metadata_wmp);
    (*pIE).WritePixels = Some(pk_image_encode_write_pixels_wmp);

    (*pIE).WritePixelsBandedBegin = Some(pk_image_encode_write_pixels_banded_begin_wmp);
    (*pIE).WritePixelsBanded = Some(pk_image_encode_write_pixels_banded_wmp);
    (*pIE).WritePixelsBandedEnd = Some(pk_image_encode_write_pixels_banded_end_wmp);

    (*pIE).Transcode = Some(pk_image_encode_transcode_wmp);
    (*pIE).CreateNewFrame = Some(pk_image_encode_create_new_frame_wmp);
    (*pIE).Release = Some(pk_image_encode_release_wmp);
    (*pIE).bWMP = TRUE;

    err
}

/// Original function: `ParsePFDEntry` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1531`.
pub unsafe fn parse_pfd_entry(
    pID: *mut tagPKImageDecode,
    uTag: U16,
    uType: U16,
    uCount: U32,
    uValue: U32,
) -> ERR {
    let err = WMP_errSuccess;
    let mut err_tmp: ERR;
    let mut pi: tagPKPixelInfo = std::mem::zeroed();
    let p_ws = (*pID).pStream;

    match uTag {
        WMP_tagPixelFormat => {
            let p_guid = std::ptr::addr_of_mut!((*pID).guidPixFormat);
            err_tmp = get_u_long(
                p_ws,
                uValue as usize,
                std::ptr::addr_of_mut!((*p_guid).Data1),
            );
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }
            err_tmp = get_u_short(
                p_ws,
                uValue as usize + 4,
                std::ptr::addr_of_mut!((*p_guid).Data2),
            );
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }
            err_tmp = get_u_short(
                p_ws,
                uValue as usize + 6,
                std::ptr::addr_of_mut!((*p_guid).Data3),
            );
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }
            err_tmp = ((*p_ws).Read.unwrap_unchecked())(
                p_ws,
                (*p_guid).Data4.as_mut_ptr().cast::<libc::c_void>(),
                8,
            );
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }

            pi.pGUIDPixFmt = std::ptr::addr_of!((*pID).guidPixFormat);
            pixel_format_lookup(std::ptr::addr_of_mut!(pi), LOOKUP_FORWARD);

            (*pID).WMP.bHasAlpha = ((pi.grBit & PK_pixfmtHasAlpha) != 0) as Bool;
            (*pID).WMP.wmiI.cBitsPerUnit = pi.cbitUnit as usize;
            (*pID).WMP.wmiI.bRGB = ((pi.grBit & PK_pixfmtBGR) == 0) as Bool;
        }
        WMP_tagTransformation => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            debug_assert!((uValue as i32) < O_MAX);
            (*pID).WMP.fOrientationFromContainer = TRUE;
            (*pID).WMP.oOrientationFromContainer = uValue as _;
        }
        WMP_tagImageWidth => {
            if uValue == 0 {
                return WMP_errUnsupportedFormat;
            }
        }
        WMP_tagImageHeight => {
            if uValue == 0 {
                return WMP_errUnsupportedFormat;
            }
        }
        WMP_tagImageOffset => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            (*pID).WMP.wmiDEMisc.uImageOffset = uValue;
        }
        WMP_tagImageByteCount => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            (*pID).WMP.wmiDEMisc.uImageByteCount = uValue;
        }
        WMP_tagAlphaOffset => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            (*pID).WMP.wmiDEMisc.uAlphaOffset = uValue;
        }
        WMP_tagAlphaByteCount => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            (*pID).WMP.wmiDEMisc.uAlphaByteCount = uValue;
        }
        WMP_tagWidthResolution => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            (*pID).fResX = f32::from_bits(uValue);
        }
        WMP_tagHeightResolution => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            (*pID).fResY = f32::from_bits(uValue);
        }
        WMP_tagIccProfile => {
            (*pID).WMP.wmiDEMisc.uColorProfileByteCount = uCount;
            (*pID).WMP.wmiDEMisc.uColorProfileOffset = uValue;
        }
        WMP_tagXMPMetadata => {
            (*pID).WMP.wmiDEMisc.uXMPMetadataByteCount = uCount;
            (*pID).WMP.wmiDEMisc.uXMPMetadataOffset = uValue;
        }
        WMP_tagEXIFMetadata => {
            (*pID).WMP.wmiDEMisc.uEXIFMetadataOffset = uValue;
            err_tmp = stream_calc_ifd_size(
                p_ws,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.wmiDEMisc.uEXIFMetadataByteCount),
            );
            let _ = err_tmp;
        }
        WMP_tagGPSInfoMetadata => {
            (*pID).WMP.wmiDEMisc.uGPSInfoMetadataOffset = uValue;
            err_tmp = stream_calc_ifd_size(
                p_ws,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.wmiDEMisc.uGPSInfoMetadataByteCount),
            );
            let _ = err_tmp;
        }
        WMP_tagIPTCNAAMetadata => {
            (*pID).WMP.wmiDEMisc.uIPTCNAAMetadataByteCount = uCount;
            (*pID).WMP.wmiDEMisc.uIPTCNAAMetadataOffset = uValue;
        }
        WMP_tagPhotoshopMetadata => {
            (*pID).WMP.wmiDEMisc.uPhotoshopMetadataByteCount = uCount;
            (*pID).WMP.wmiDEMisc.uPhotoshopMetadataOffset = uValue;
        }
        WMP_tagCompression
        | WMP_tagImageType
        | WMP_tagImageDataDiscard
        | WMP_tagAlphaDataDiscard => {}
        WMP_tagImageDescription => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarImageDescription),
            );
            let _ = err_tmp;
            debug_assert_eq!(
                (*pID).WMP.sDescMetadata.pvarImageDescription.vt,
                DPKVT_LPSTR
            );
        }
        WMP_tagCameraMake => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarCameraMake),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarCameraMake.vt, DPKVT_LPSTR);
        }
        WMP_tagCameraModel => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarCameraModel),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarCameraModel.vt, DPKVT_LPSTR);
        }
        WMP_tagSoftware => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarSoftware),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarSoftware.vt, DPKVT_LPSTR);
        }
        WMP_tagDateTime => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarDateTime),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarDateTime.vt, DPKVT_LPSTR);
        }
        WMP_tagArtist => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarArtist),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarArtist.vt, DPKVT_LPSTR);
        }
        WMP_tagCopyright => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarCopyright),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarCopyright.vt, DPKVT_LPSTR);
        }
        WMP_tagRatingStars => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarRatingStars),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarRatingStars.vt, DPKVT_UI2);
        }
        WMP_tagRatingValue => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarRatingValue),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarRatingValue.vt, DPKVT_UI2);
        }
        WMP_tagCaption => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarCaption),
            );
            let _ = err_tmp;
            debug_assert_eq!(
                (*pID).WMP.sDescMetadata.pvarCaption.vt,
                DPKVT_BYREF | DPKVT_UI1
            );
            debug_assert_eq!(
                (*pID).WMP.sDescMetadata.pvarCaption.VT.pwszVal.cast::<U8>(),
                (*pID).WMP.sDescMetadata.pvarCaption.VT.pbVal
            );
            debug_assert_eq!(
                *(*pID)
                    .WMP
                    .sDescMetadata
                    .pvarCaption
                    .VT
                    .pwszVal
                    .add(uCount as usize / std::mem::size_of::<U16>() - 1),
                0
            );
            *(*pID)
                .WMP
                .sDescMetadata
                .pvarCaption
                .VT
                .pwszVal
                .add(uCount as usize / std::mem::size_of::<U16>()) = 0;
            (*pID).WMP.sDescMetadata.pvarCaption.vt = DPKVT_LPWSTR;
        }
        WMP_tagDocumentName => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarDocumentName),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarDocumentName.vt, DPKVT_LPSTR);
        }
        WMP_tagPageName => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarPageName),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarPageName.vt, DPKVT_LPSTR);
        }
        WMP_tagPageNumber => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarPageNumber),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarPageNumber.vt, DPKVT_UI4);
        }
        WMP_tagHostComputer => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarHostComputer),
            );
            let _ = err_tmp;
            debug_assert_eq!((*pID).WMP.sDescMetadata.pvarHostComputer.vt, DPKVT_LPSTR);
        }
        _ => {}
    }

    err
}

/// Original function: `ParsePFD` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1760`.
pub unsafe fn parse_pfd(pID: *mut tagPKImageDecode, mut offPos: usize, cEntry: U16) -> ERR {
    let err = WMP_errSuccess;
    let p_ws = (*pID).pStream;
    let mut i: U16 = 0;

    while i < cEntry {
        let mut u_tag: U16 = 0;
        let mut u_type: U16 = 0;
        let mut u_count: U32 = 0;
        let mut u_value: U32 = 0;

        let mut e = get_u_short(p_ws, offPos, std::ptr::addr_of_mut!(u_tag));
        if e != WMP_errSuccess {
            return e;
        }
        offPos += 2;
        e = get_u_short(p_ws, offPos, std::ptr::addr_of_mut!(u_type));
        if e != WMP_errSuccess {
            return e;
        }
        offPos += 2;
        e = get_u_long(p_ws, offPos, std::ptr::addr_of_mut!(u_count));
        if e != WMP_errSuccess {
            return e;
        }
        offPos += 4;
        e = get_u_long(p_ws, offPos, std::ptr::addr_of_mut!(u_value));
        if e != WMP_errSuccess {
            return e;
        }
        offPos += 4;

        e = parse_pfd_entry(pID, u_tag, u_type, u_count, u_value);
        if e != WMP_errSuccess {
            return e;
        }

        i += 1;
    }

    (*pID).WMP.bHasAlpha = ((*pID).WMP.bHasAlpha != FALSE
        && (*pID).WMP.wmiDEMisc.uAlphaOffset != 0
        && (*pID).WMP.wmiDEMisc.uAlphaByteCount != 0) as Bool;

    err
}

/// Original function: `ReadContainer` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1790`.
pub unsafe fn read_container(pID: *mut tagPKImageDecode) -> ERR {
    let mut err: ERR;

    let p_ws = (*pID).pStream;
    let mut off_pos: usize = 0;

    let mut sz_sig = [0_i8; 2];
    let mut u_wmp_id: U16 = 0;
    let mut off_pfd: U32 = 0;
    let mut c_pfd_entry: U16 = 0;
    let b_version: U8;

    err = ((*p_ws).GetPos.unwrap_unchecked())(p_ws, std::ptr::addr_of_mut!(off_pos));
    if err != WMP_errSuccess {
        return err;
    }
    if off_pos != 0 {
        return WMP_errUnsupportedFormat;
    }

    err = ((*p_ws).Read.unwrap_unchecked())(
        p_ws,
        sz_sig.as_mut_ptr().cast::<libc::c_void>(),
        sz_sig.len(),
    );
    if err != WMP_errSuccess {
        return err;
    }
    off_pos += 2;
    if sz_sig[0] != b'I' as i8 || sz_sig[1] != b'I' as i8 {
        return WMP_errUnsupportedFormat;
    }

    err = get_u_short(p_ws, off_pos, std::ptr::addr_of_mut!(u_wmp_id));
    if err != WMP_errSuccess {
        return err;
    }
    off_pos += 2;
    if WMP_valWMPhotoID != (0x00ff & u_wmp_id) {
        return WMP_errUnsupportedFormat;
    }

    b_version = ((0xff00 & u_wmp_id) >> 8) as U8;
    if b_version != 0 && b_version != 1 {
        return WMP_errUnsupportedFormat;
    }

    err = get_u_long(p_ws, off_pos, std::ptr::addr_of_mut!(off_pfd));
    if err != WMP_errSuccess {
        return err;
    }

    off_pos = off_pfd as usize;
    err = get_u_short(p_ws, off_pos, std::ptr::addr_of_mut!(c_pfd_entry));
    if err != WMP_errSuccess {
        return err;
    }
    off_pos += 2;
    if c_pfd_entry == 0 || c_pfd_entry == U16::MAX {
        return WMP_errUnsupportedFormat;
    }
    err = parse_pfd(pID, off_pos, c_pfd_entry);
    if err != WMP_errSuccess {
        return err;
    }

    err = ((*p_ws).SetPos.unwrap_unchecked())(p_ws, (*pID).WMP.wmiDEMisc.uImageOffset as usize);
    if err != WMP_errSuccess {
        return err;
    }

    err
}

/// Original function: `PKImageDecode_Initialize_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1838`.
pub unsafe fn pk_image_decode_initialize_wmp(
    pID: *mut tagPKImageDecode,
    pWS: *mut WMPStream,
) -> ERR {
    let mut err = pk_image_decode_initialize(pID, pWS);
    if err != WMP_errSuccess {
        return err;
    }

    err = read_container(pID);
    if err != WMP_errSuccess {
        return err;
    }

    (*pID).WMP.wmiSCP.pWStream = pWS;
    (*pID).WMP.DecoderCurrMBRow = 0;
    (*pID).WMP.cLinesDecoded = 0;
    (*pID).WMP.cLinesCropped = 0;
    (*pID).WMP.fFirstNonZeroDecode = FALSE;

    if image_str_dec_get_info(
        std::ptr::addr_of_mut!((*pID).WMP.wmiI),
        std::ptr::addr_of_mut!((*pID).WMP.wmiSCP),
    ) != ICERR_OK
    {
        return WMP_errFail;
    }
    debug_assert!(Y_ONLY <= (*pID).WMP.wmiSCP.cfColorFormat);
    debug_assert!((*pID).WMP.wmiSCP.cfColorFormat < CFT_MAX);
    debug_assert!(
        BD_SHORT == (*pID).WMP.wmiSCP.bdBitDepth || BD_LONG == (*pID).WMP.wmiSCP.bdBitDepth
    );

    if (*pID).WMP.fOrientationFromContainer != FALSE {
        (*pID).WMP.wmiI.oOrientation = (*pID).WMP.oOrientationFromContainer;
    } else {
        (*pID).WMP.wmiI.oOrientation = O_NONE;
    }

    let p_ii = std::ptr::addr_of_mut!((*pID).WMP.wmiI);
    (*pID).uWidth = (*p_ii).cWidth as U32;
    (*pID).uHeight = (*p_ii).cHeight as U32;

    err
}

/// Original function: `PKImageDecode_GetSize_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1885`.
pub unsafe fn pk_image_decode_get_size_wmp(
    pID: *mut tagPKImageDecode,
    piWidth: *mut I32,
    piHeight: *mut I32,
) -> ERR {
    if (*pID).WMP.wmiI.oOrientation >= O_RCW {
        *piWidth = (*pID).uHeight as I32;
        *piHeight = (*pID).uWidth as I32;
    } else {
        *piWidth = (*pID).uWidth as I32;
        *piHeight = (*pID).uHeight as I32;
    }
    WMP_errSuccess
}

/// Original function: `PKImageDecode_GetRawStream_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1904`.
pub unsafe fn pk_image_decode_get_raw_stream_wmp(
    pID: *mut tagPKImageDecode,
    ppWS: *mut *mut WMPStream,
) -> ERR {
    let err;
    let pWS = (*pID).pStream;

    *ppWS = std::ptr::null_mut();
    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pID).WMP.wmiDEMisc.uImageOffset as usize);
    if err != WMP_errSuccess {
        return err;
    }
    *ppWS = pWS;

    err
}

/// Original function: `PKImageDecode_Copy_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1919`.
pub unsafe fn pk_image_decode_copy_wmp(
    pID: *mut tagPKImageDecode,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut err = WMP_errSuccess;
    let mut c_thumbnail_scale: U32;
    let _lines_per_mb_row: U32;
    let mut wmi_bi: tagCWMImageBufferInfo = std::mem::zeroed();
    let p_ws = (*pID).pStream;
    let temp_alpha_mode: U8;

    wmi_bi.pv = pb.cast::<libc::c_void>();
    wmi_bi.cLine = (*pRect).Height as usize;
    wmi_bi.cbStride = cbStride as usize;

    if (*pRect).X != 0 {
        return WMP_errInvalidParameter;
    }
    if (*pRect).Y != 0 {
        return WMP_errInvalidParameter;
    }

    c_thumbnail_scale = 1;
    if (*pID).WMP.wmiI.cThumbnailWidth > 0 {
        while (c_thumbnail_scale as usize) * (*pID).WMP.wmiI.cThumbnailWidth
            < (*pID).uWidth as usize
        {
            c_thumbnail_scale <<= 1;
        }
    }
    _lines_per_mb_row = 16 / c_thumbnail_scale;

    if 0 == ((pb as usize) % 128)
        && 0 == ((*pRect).Height % 16)
        && 0 == ((*pRect).Width % 16)
        && 0 == (cbStride % 128)
    {
        (*pID).WMP.wmiI.fPaddedUserBuffer = TRUE;
    }

    if (*pID).WMP.bHasAlpha == FALSE || (*pID).WMP.wmiSCP.uAlphaMode != 1 {
        if (*pID).WMP.bHasAlpha != FALSE {
            temp_alpha_mode = (*pID).WMP.wmiSCP.uAlphaMode;
            (*pID).WMP.wmiSCP.uAlphaMode = 0;
        } else {
            temp_alpha_mode = 0;
        }
        (*pID).WMP.wmiSCP.fMeasurePerf = TRUE;

        if image_str_dec_init(
            std::ptr::addr_of_mut!((*pID).WMP.wmiI),
            std::ptr::addr_of_mut!((*pID).WMP.wmiSCP),
            std::ptr::addr_of_mut!((*pID).WMP.ctxSC),
        ) != ICERR_OK
        {
            return WMP_errFail;
        }
        if image_str_dec_decode((*pID).WMP.ctxSC, std::ptr::addr_of!(wmi_bi)) != ICERR_OK {
            return WMP_errFail;
        }
        if image_str_dec_term((*pID).WMP.ctxSC) != ICERR_OK {
            return WMP_errFail;
        }

        if (*pID).WMP.bHasAlpha != FALSE {
            (*pID).WMP.wmiSCP.uAlphaMode = temp_alpha_mode;
        }
    }

    if (*pID).WMP.bHasAlpha != FALSE && (*pID).WMP.wmiSCP.uAlphaMode != 0 {
        (*pID).WMP.wmiI_Alpha = (*pID).WMP.wmiI;
        (*pID).WMP.wmiSCP_Alpha = (*pID).WMP.wmiSCP;

        (*pID).WMP.wmiI_Alpha.cfColorFormat = Y_ONLY;

        match (*pID).WMP.wmiI.bdBitDepth {
            BD_8 => {
                (*pID).WMP.wmiI_Alpha.cLeadingPadding += ((*pID).WMP.wmiI.cBitsPerUnit >> 3) - 1;
            }
            BD_16 | BD_16S | BD_16F => {
                (*pID).WMP.wmiI_Alpha.cLeadingPadding +=
                    ((*pID).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<U16>() - 1;
            }
            BD_32 | BD_32S | BD_32F => {
                (*pID).WMP.wmiI_Alpha.cLeadingPadding +=
                    ((*pID).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<libc::c_float>() - 1;
            }
            BD_5 | BD_10 | BD_565 => {}
            _ => {}
        }

        (*pID).WMP.wmiSCP_Alpha.fMeasurePerf = TRUE;
        err = ((*p_ws).SetPos.unwrap_unchecked())(p_ws, (*pID).WMP.wmiDEMisc.uAlphaOffset as usize);
        if err != WMP_errSuccess {
            return err;
        }

        if image_str_dec_init(
            std::ptr::addr_of_mut!((*pID).WMP.wmiI_Alpha),
            std::ptr::addr_of_mut!((*pID).WMP.wmiSCP_Alpha),
            std::ptr::addr_of_mut!((*pID).WMP.ctxSC_Alpha),
        ) != ICERR_OK
        {
            return WMP_errFail;
        }
        if image_str_dec_decode((*pID).WMP.ctxSC_Alpha, std::ptr::addr_of!(wmi_bi)) != ICERR_OK {
            return WMP_errFail;
        }
        if image_str_dec_term((*pID).WMP.ctxSC_Alpha) != ICERR_OK {
            return WMP_errFail;
        }
    }

    (*pID).idxCurrentLine = (*pID).idxCurrentLine.wrapping_add((*pRect).Height as U32);

    err
}

/// Original function: `PKImageDecode_GetMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2153`.
pub unsafe fn pk_image_decode_get_metadata_wmp(
    pID: *mut tagPKImageDecode,
    uOffset: U32,
    uByteCount: U32,
    pbGot: *mut U8,
    pcbGot: *mut U32,
) -> ERR {
    let mut err = WMP_errSuccess;

    if !pbGot.is_null() && uOffset != 0 {
        let pWS = (*pID).pStream;
        let mut iCurrPos = 0usize;

        if *pcbGot < uByteCount {
            err = WMP_errBufferOverflow;
        } else {
            err = ((*pWS).GetPos.unwrap_unchecked())(pWS, &mut iCurrPos);
            if err == WMP_errSuccess {
                err = ((*pWS).SetPos.unwrap_unchecked())(pWS, uOffset as usize);
            }
            if err == WMP_errSuccess {
                err = ((*pWS).Read.unwrap_unchecked())(
                    pWS,
                    pbGot.cast::<libc::c_void>(),
                    uByteCount as usize,
                );
            }
            if err == WMP_errSuccess {
                err = ((*pWS).SetPos.unwrap_unchecked())(pWS, iCurrPos);
            }
        }
    }

    if err < 0 {
        *pcbGot = 0;
    } else {
        *pcbGot = uByteCount;
    }

    err
}

/// Original function: `PKImageDecode_GetColorContext_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2180`.
pub unsafe fn pk_image_decode_get_color_context_wmp(
    pID: *mut tagPKImageDecode,
    pbColorContext: *mut U8,
    pcbColorContext: *mut U32,
) -> ERR {
    pk_image_decode_get_metadata_wmp(
        pID,
        (*pID).WMP.wmiDEMisc.uColorProfileOffset,
        (*pID).WMP.wmiDEMisc.uColorProfileByteCount,
        pbColorContext,
        pcbColorContext,
    )
}

/// Original function: `PKImageDecode_GetXMPMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2187`.
pub unsafe fn pk_image_decode_get_xmpmetadata_wmp(
    pID: *mut tagPKImageDecode,
    pbXMPMetadata: *mut U8,
    pcbXMPMetadata: *mut U32,
) -> ERR {
    pk_image_decode_get_metadata_wmp(
        pID,
        (*pID).WMP.wmiDEMisc.uXMPMetadataOffset,
        (*pID).WMP.wmiDEMisc.uXMPMetadataByteCount,
        pbXMPMetadata,
        pcbXMPMetadata,
    )
}

/// Original function: `PKImageDecode_GetEXIFMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2194`.
pub unsafe fn pk_image_decode_get_exifmetadata_wmp(
    pID: *mut tagPKImageDecode,
    pbEXIFMetadata: *mut U8,
    pcbEXIFMetadata: *mut U32,
) -> ERR {
    pk_image_decode_get_metadata_wmp(
        pID,
        (*pID).WMP.wmiDEMisc.uEXIFMetadataOffset,
        (*pID).WMP.wmiDEMisc.uEXIFMetadataByteCount,
        pbEXIFMetadata,
        pcbEXIFMetadata,
    )
}

/// Original function: `PKImageDecode_GetGPSInfoMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2201`.
pub unsafe fn pk_image_decode_get_gpsinfo_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pbGPSInfoMetadata: *mut U8,
    pcbGPSInfoMetadata: *mut U32,
) -> ERR {
    pk_image_decode_get_metadata_wmp(
        pID,
        (*pID).WMP.wmiDEMisc.uGPSInfoMetadataOffset,
        (*pID).WMP.wmiDEMisc.uGPSInfoMetadataByteCount,
        pbGPSInfoMetadata,
        pcbGPSInfoMetadata,
    )
}

/// Original function: `PKImageDecode_GetIPTCNAAMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2208`.
pub unsafe fn pk_image_decode_get_iptcna_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pbIPTCNAAMetadata: *mut U8,
    pcbIPTCNAAMetadata: *mut U32,
) -> ERR {
    pk_image_decode_get_metadata_wmp(
        pID,
        (*pID).WMP.wmiDEMisc.uIPTCNAAMetadataOffset,
        (*pID).WMP.wmiDEMisc.uIPTCNAAMetadataByteCount,
        pbIPTCNAAMetadata,
        pcbIPTCNAAMetadata,
    )
}

/// Original function: `PKImageDecode_GetPhotoshopMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2215`.
pub unsafe fn pk_image_decode_get_photoshop_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pbPhotoshopMetadata: *mut U8,
    pcbPhotoshopMetadata: *mut U32,
) -> ERR {
    pk_image_decode_get_metadata_wmp(
        pID,
        (*pID).WMP.wmiDEMisc.uPhotoshopMetadataOffset,
        (*pID).WMP.wmiDEMisc.uPhotoshopMetadataByteCount,
        pbPhotoshopMetadata,
        pcbPhotoshopMetadata,
    )
}

/// Original function: `PKImageDecode_GetDescriptiveMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2222`.
pub unsafe fn pk_image_decode_get_descriptive_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pDescMetadata: *mut DESCRIPTIVEMETADATA,
) -> ERR {
    let err = WMP_errSuccess;
    *pDescMetadata = (*pID).WMP.sDescMetadata;
    err
}

/// Original function: `PKImageDecode_Release_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2230`.
pub unsafe fn pk_image_decode_release_wmp(ppID: *mut *mut tagPKImageDecode) -> ERR {
    if ppID.is_null() {
        return WMP_errSuccess;
    }

    let pID = *ppID;

    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarImageDescription
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarCameraMake
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarCameraModel
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarSoftware
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarDateTime
    ));
    free_desc_metadata(std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarArtist));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarCopyright
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarRatingStars
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarRatingValue
    ));
    free_desc_metadata(std::ptr::addr_of_mut!((*pID).WMP.sDescMetadata.pvarCaption));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarDocumentName
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarPageName
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarPageNumber
    ));
    free_desc_metadata(std::ptr::addr_of_mut!(
        (*pID).WMP.sDescMetadata.pvarHostComputer
    ));

    let err = pk_image_decode_release(ppID);
    if err != WMP_errSuccess {
        return err;
    }

    WMP_errSuccess
}

/// Original function: `PKImageDecode_Create_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2265`.
pub unsafe fn pk_image_decode_create_wmp(ppID: *mut *mut tagPKImageDecode) -> ERR {
    let err = pk_image_decode_create(ppID);
    if err != WMP_errSuccess {
        return err;
    }

    let pID = *ppID;
    (*pID).Initialize = Some(pk_image_decode_initialize_wmp);
    (*pID).GetSize = Some(pk_image_decode_get_size_wmp);
    (*pID).GetRawStream = Some(pk_image_decode_get_raw_stream_wmp);
    (*pID).Copy = Some(pk_image_decode_copy_wmp);
    (*pID).GetColorContext = Some(pk_image_decode_get_color_context_wmp);
    (*pID).GetDescriptiveMetadata = Some(pk_image_decode_get_descriptive_metadata_wmp);
    (*pID).Release = Some(pk_image_decode_release_wmp);

    err
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::include::guiddef::GUID;
    use crate::image::sys::strcodec::{
        close_ws_memory, create_ws_memory, get_pos_ws_memory, set_pos_ws_memory,
    };
    use crate::jxrgluelib::jxrglue::{tagPKImageDecodeWMP, PKPixelFormatGUID};
    use crate::jxrgluelib::jxrmeta::{
        DPKPROPVARIANTVT, DPKVT_EMPTY, DPKVT_LPSTR, DPKVT_LPWSTR, DPKVT_UI2, DPKVT_UI4,
    };
    use crate::{Bool, CccOpaque, WMP_errSuccess};

    #[test]
    fn metadata_size_string_helpers_match_original_offset_thresholds() {
        let short_ascii = b"abc\0";
        let long_ascii = b"abcd\0";
        let short_wide: [U16; 2] = [0x41, 0];
        let long_wide: [U16; 3] = [0x41, 0x42, 0];
        let mut inactive = 7;
        let mut offset = 100;
        let mut count = 99;

        unsafe {
            calc_metadata_size_lpstr(
                DPKPROPVARIANT {
                    vt: DPKVT_LPSTR,
                    VT: DPKPROPVARIANTVT {
                        pszVal: short_ascii.as_ptr().cast_mut().cast(),
                    },
                },
                &mut inactive,
                &mut offset,
                &mut count,
            );
            assert_eq!(inactive, 7);
            assert_eq!(offset, 100);
            assert_eq!(count, 4);

            calc_metadata_size_lpstr(
                DPKPROPVARIANT {
                    vt: DPKVT_LPSTR,
                    VT: DPKPROPVARIANTVT {
                        pszVal: long_ascii.as_ptr().cast_mut().cast(),
                    },
                },
                &mut inactive,
                &mut offset,
                std::ptr::null_mut(),
            );
            assert_eq!(offset, 105);

            calc_metadata_size_lpwstr(
                DPKPROPVARIANT {
                    vt: DPKVT_LPWSTR,
                    VT: DPKPROPVARIANTVT {
                        pwszVal: short_wide.as_ptr().cast_mut(),
                    },
                },
                &mut inactive,
                &mut offset,
                &mut count,
            );
            assert_eq!(offset, 105);
            assert_eq!(count, 4);

            calc_metadata_size_lpwstr(
                DPKPROPVARIANT {
                    vt: DPKVT_LPWSTR,
                    VT: DPKPROPVARIANTVT {
                        pwszVal: long_wide.as_ptr().cast_mut(),
                    },
                },
                &mut inactive,
                &mut offset,
                &mut count,
            );
            assert_eq!(offset, 111);
            assert_eq!(count, 6);
        }
    }

    #[test]
    fn metadata_size_scalar_helpers_only_count_empty_entries() {
        let mut inactive = 3;
        let mut metadata_size = 77;

        unsafe {
            calc_metadata_size_ui2(
                DPKPROPVARIANT {
                    vt: DPKVT_UI2,
                    VT: DPKPROPVARIANTVT { uiVal: 5 },
                },
                &mut inactive,
                &mut metadata_size,
            );
            calc_metadata_size_ui4(
                DPKPROPVARIANT {
                    vt: DPKVT_UI4,
                    VT: DPKPROPVARIANTVT { ulVal: 9 },
                },
                &mut inactive,
                &mut metadata_size,
            );
            assert_eq!(inactive, 3);
            assert_eq!(metadata_size, 77);

            calc_metadata_size_lpstr(
                DPKPROPVARIANT {
                    vt: DPKVT_EMPTY,
                    VT: DPKPROPVARIANTVT { ulVal: 0 },
                },
                &mut inactive,
                &mut metadata_size,
                std::ptr::null_mut(),
            );
            calc_metadata_size_lpwstr(
                DPKPROPVARIANT {
                    vt: DPKVT_EMPTY,
                    VT: DPKPROPVARIANTVT { ulVal: 0 },
                },
                &mut inactive,
                &mut metadata_size,
                std::ptr::null_mut(),
            );
            calc_metadata_size_ui2(
                DPKPROPVARIANT {
                    vt: DPKVT_EMPTY,
                    VT: DPKPROPVARIANTVT { ulVal: 0 },
                },
                &mut inactive,
                &mut metadata_size,
            );
            calc_metadata_size_ui4(
                DPKPROPVARIANT {
                    vt: DPKVT_EMPTY,
                    VT: DPKPROPVARIANTVT { ulVal: 0 },
                },
                &mut inactive,
                &mut metadata_size,
            );
            assert_eq!(inactive, 7);
            assert_eq!(metadata_size, 77);
        }
    }

    #[test]
    fn desc_metadata_copy_and_free_match_variant_rules() {
        let ascii = b"camera\0";
        let wide: [U16; 4] = [0x41, 0x42, 0x43, 0];
        let mut dst = DPKPROPVARIANT {
            vt: DPKVT_UI4,
            VT: DPKPROPVARIANTVT { ulVal: 0xdeadbeef },
        };

        unsafe {
            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    DPKPROPVARIANT {
                        vt: DPKVT_LPSTR,
                        VT: DPKPROPVARIANTVT {
                            pszVal: ascii.as_ptr().cast_mut().cast(),
                        },
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DPKVT_LPSTR);
            assert_ne!(dst.VT.pszVal, ascii.as_ptr().cast_mut().cast());
            assert_eq!(
                std::slice::from_raw_parts(dst.VT.pszVal.cast::<u8>(), ascii.len()),
                ascii
            );
            free_desc_metadata(&mut dst);
            assert!(dst.VT.pszVal.is_null());

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    DPKPROPVARIANT {
                        vt: DPKVT_LPWSTR,
                        VT: DPKPROPVARIANTVT {
                            pwszVal: wide.as_ptr().cast_mut(),
                        },
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DPKVT_LPWSTR);
            assert_ne!(dst.VT.pwszVal, wide.as_ptr().cast_mut());
            assert_eq!(std::slice::from_raw_parts(dst.VT.pwszVal, wide.len()), wide);
            free_desc_metadata(&mut dst);
            assert!(dst.VT.pwszVal.is_null());

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    DPKPROPVARIANT {
                        vt: DPKVT_UI2,
                        VT: DPKPROPVARIANTVT { uiVal: 0x1234 },
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DPKVT_UI2);
            assert_eq!(dst.VT.uiVal, 0x1234);

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    DPKPROPVARIANT {
                        vt: DPKVT_UI4,
                        VT: DPKPROPVARIANTVT { ulVal: 0xabcdef01 },
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DPKVT_UI4);
            assert_eq!(dst.VT.ulVal, 0xabcdef01);

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    DPKPROPVARIANT {
                        vt: DPKVT_EMPTY,
                        VT: DPKPROPVARIANTVT { ulVal: 0xffffffff },
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DPKVT_EMPTY);
            assert_eq!(dst.VT.ulVal, 0);
        }
    }

    #[test]
    fn pk_image_decode_get_size_wmp_swaps_dimensions_for_rotated_orientation() {
        let mut decoder = tagPKImageDecode {
            Initialize: None,
            GetPixelFormat: None,
            GetSize: None,
            GetResolution: None,
            GetColorContext: None,
            GetDescriptiveMetadata: None,
            GetRawStream: None,
            Copy: None,
            GetFrameCount: None,
            SelectFrame: None,
            Release: None,
            pStream: std::ptr::null_mut(),
            fStreamOwner: 0 as Bool,
            offStart: 0,
            guidPixFormat: PKPixelFormatGUID {
                Data1: 0,
                Data2: 0,
                Data3: 0,
                Data4: [0; 8],
            } as GUID,
            uWidth: 640,
            uHeight: 480,
            idxCurrentLine: 0,
            fResX: 0.0,
            fResY: 0.0,
            cFrame: 0,
            WMP: tagPKImageDecodeWMP::default(),
        };
        let mut width = 0;
        let mut height = 0;

        unsafe {
            decoder.WMP.wmiI.oOrientation = O_RCW - 1;
            assert_eq!(
                pk_image_decode_get_size_wmp(&mut decoder, &mut width, &mut height),
                WMP_errSuccess
            );
            assert_eq!((width, height), (640, 480));

            decoder.WMP.wmiI.oOrientation = O_RCW;
            assert_eq!(
                pk_image_decode_get_size_wmp(&mut decoder, &mut width, &mut height),
                WMP_errSuccess
            );
            assert_eq!((width, height), (480, 640));
        }
    }

    #[test]
    fn pk_image_decode_get_raw_stream_wmp_seeks_to_image_offset_and_returns_stream() {
        let mut backing = [0_u8; 16];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut raw_stream: *mut WMPStream = std::ptr::dangling_mut();
        let mut decoder = tagPKImageDecode {
            Initialize: None,
            GetPixelFormat: None,
            GetSize: None,
            GetResolution: None,
            GetColorContext: None,
            GetDescriptiveMetadata: None,
            GetRawStream: None,
            Copy: None,
            GetFrameCount: None,
            SelectFrame: None,
            Release: None,
            pStream: std::ptr::null_mut(),
            fStreamOwner: 0 as Bool,
            offStart: 0,
            guidPixFormat: PKPixelFormatGUID {
                Data1: 0,
                Data2: 0,
                Data3: 0,
                Data4: [0; 8],
            } as GUID,
            uWidth: 0,
            uHeight: 0,
            idxCurrentLine: 0,
            fResX: 0.0,
            fResY: 0.0,
            cFrame: 0,
            WMP: tagPKImageDecodeWMP::default(),
        };
        let mut pos = 0;

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(set_pos_ws_memory(stream, 11), WMP_errSuccess);
            decoder.pStream = stream;
            decoder.WMP.wmiDEMisc.uImageOffset = 5;

            assert_eq!(
                pk_image_decode_get_raw_stream_wmp(&mut decoder, &mut raw_stream),
                WMP_errSuccess
            );
            assert_eq!(raw_stream, stream);
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 5);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }
}
