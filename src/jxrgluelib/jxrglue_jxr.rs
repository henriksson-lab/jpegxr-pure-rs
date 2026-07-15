// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::decode::jxrtranscode::wm_photo_transcode;
use crate::image::decode::strdec::{
    image_str_dec_decode, image_str_dec_get_info, image_str_dec_init, image_str_dec_term,
};
use crate::image::encode::strenc::{image_str_enc_encode, image_str_enc_init, image_str_enc_term};
use crate::image::sys::strcodec::CWMImageStrCodec;
use crate::image::sys::windowsmediaphoto::{
    tagCWMImageBufferInfo, tagCWMTranscodingParam, AlphaMode, BitDepthLayout, Orientation,
    WMPStream,
};
use crate::jxrgluelib::jxrglue::{
    pixel_format_lookup, pk_image_decode_create, pk_image_decode_initialize,
    pk_image_decode_release, pk_image_encode_create, tagPKImageDecode, tagPKImageEncode,
    tagPKPixelInfo, tagPKRect, BandedEncodeState, BitDepth, ColorFormat, PKPixelFormatGUID,
    PixelFormatFlags, LOOKUP_FORWARD,
};
use crate::jxrgluelib::jxrmeta::{
    buffer_copy_ifd, get_u_long, get_u_short, put_u_long, put_u_short, read_propvar,
    stream_calc_ifd_size, tagWmpDE, write_wmp_de, DpkPropVariantValue, DpkVarType,
    WMP_tagAlphaByteCount, WMP_tagAlphaDataDiscard, WMP_tagAlphaOffset, WMP_tagArtist,
    WMP_tagCameraMake, WMP_tagCameraModel, WMP_tagCaption, WMP_tagCompression, WMP_tagCopyright,
    WMP_tagDateTime, WMP_tagDocumentName, WMP_tagEXIFMetadata, WMP_tagGPSInfoMetadata,
    WMP_tagHeightResolution, WMP_tagHostComputer, WMP_tagIPTCNAAMetadata, WMP_tagIccProfile,
    WMP_tagImageByteCount, WMP_tagImageDataDiscard, WMP_tagImageDescription, WMP_tagImageHeight,
    WMP_tagImageOffset, WMP_tagImageType, WMP_tagImageWidth, WMP_tagPageName, WMP_tagPageNumber,
    WMP_tagPhotoshopMetadata, WMP_tagPixelFormat, WMP_tagRatingStars, WMP_tagRatingValue,
    WMP_tagSoftware, WMP_tagTransformation, WMP_tagWidthResolution, WMP_tagXMPMetadata,
    WMP_typASCII, WMP_typBYTE, WMP_typFLOAT, WMP_typLONG, WMP_typSHORT, WMP_typUNDEFINED,
    WMP_valWMPhotoID, DESCRIPTIVEMETADATA, DPKPROPVARIANT, SIZEOF_IFD_ENTRY, WMP_INTEL_ENDIAN,
};
use crate::{
    WMP_errAlphaModeCannotBeTranscoded, WMP_errBufferOverflow, WMP_errFail, WMP_errInvalidArgument,
    WMP_errInvalidParameter, WMP_errMustBeMultipleOf16LinesUntilLastCall, WMP_errNotYetImplemented,
    WMP_errOutOfMemory, WMP_errOutOfSequence, WMP_errPlanarAlphaBandedEncRequiresTempFile,
    WMP_errSuccess, WMP_errUnsupportedFormat, FALSE, ICERR_OK, TRUE,
};
use std::ptr::NonNull;
pub const TEMPFILE_COPYBUF_SIZE: usize = 8192;

/// Original union: `uf` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1544`.
#[derive(Debug, Clone, Default)]
pub struct uf {
    pub uVal: u32,
    pub fVal: f32,
}

/// Original function: `CalcMetadataSizeLPSTR` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:39`.
pub unsafe fn calc_metadata_size_lpstr(
    var: &DPKPROPVARIANT,
    inactive_metadata: &mut u16,
    offset_size: &mut u32,
    count: Option<&mut u32>,
) {
    if DpkVarType::Empty != var.vt {
        let DpkPropVariantValue::Bytes(data) = &var.value else {
            return;
        };
        let Some(first_null) = data.iter().position(|&byte| byte == 0) else {
            return;
        };
        let uiLenWithNull = (first_null + 1) as u32;
        debug_assert_eq!(DpkVarType::LpStr, var.vt);

        if uiLenWithNull > 4 {
            *offset_size = (*offset_size).wrapping_add(uiLenWithNull);
        }

        if let Some(count) = count {
            *count = uiLenWithNull;
        }
    } else {
        *inactive_metadata = (*inactive_metadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataSizeLPWSTR` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:60`.
pub unsafe fn calc_metadata_size_lpwstr(
    var: &DPKPROPVARIANT,
    inactive_metadata: &mut u16,
    offset_size: &mut u32,
    count: Option<&mut u32>,
) {
    if DpkVarType::Empty != var.vt {
        let DpkPropVariantValue::Wide(data) = &var.value else {
            return;
        };
        let Some(first_null) = data.iter().position(|&unit| unit == 0) else {
            return;
        };
        let cch = first_null as u32;
        let uiCBWithNull = std::mem::size_of::<u16>() as u32 * cch.wrapping_add(1);
        debug_assert_eq!(DpkVarType::LpWStr, var.vt);

        if uiCBWithNull > 4 {
            *offset_size = (*offset_size).wrapping_add(uiCBWithNull);
        }

        if let Some(count) = count {
            *count = uiCBWithNull;
        }
    } else {
        *inactive_metadata = (*inactive_metadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataSizeUI2` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:81`.
pub unsafe fn calc_metadata_size_ui2(
    var: &DPKPROPVARIANT,
    inactive_metadata: &mut u16,
    _metadata_size: &mut u32,
) {
    if DpkVarType::Empty != var.vt {
        debug_assert_eq!(DpkVarType::Ui2, var.vt);
    } else {
        *inactive_metadata = (*inactive_metadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataSizeUI4` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:95`.
pub unsafe fn calc_metadata_size_ui4(
    var: &DPKPROPVARIANT,
    inactive_metadata: &mut u16,
    _container_size: &mut u32,
) {
    if DpkVarType::Empty != var.vt {
        debug_assert_eq!(DpkVarType::Ui4, var.vt);
    } else {
        *inactive_metadata = (*inactive_metadata).wrapping_add(1);
    }
}

/// Original function: `CalcMetadataOffsetSize` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:109`.
pub unsafe fn calc_metadata_offset_size(
    p_ie: *mut tagPKImageEncode,
    inactive_metadata: &mut u16,
    metadata_size: &mut u32,
) -> i32 {
    let err = WMP_errSuccess;

    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarImageDescription,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarCameraMake,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarCameraModel,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarSoftware,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarDateTime,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarArtist,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarCopyright,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_ui2(
        &(*p_ie).sDescMetadata.pvarRatingStars,
        inactive_metadata,
        metadata_size,
    );
    calc_metadata_size_ui2(
        &(*p_ie).sDescMetadata.pvarRatingValue,
        inactive_metadata,
        metadata_size,
    );
    calc_metadata_size_lpwstr(
        &(*p_ie).sDescMetadata.pvarCaption,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarDocumentName,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarPageName,
        inactive_metadata,
        metadata_size,
        None,
    );
    calc_metadata_size_ui4(
        &(*p_ie).sDescMetadata.pvarPageNumber,
        inactive_metadata,
        metadata_size,
    );
    calc_metadata_size_lpstr(
        &(*p_ie).sDescMetadata.pvarHostComputer,
        inactive_metadata,
        metadata_size,
        None,
    );

    err
}

/// Original function: `CopyDescMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:134`.
pub unsafe fn copy_desc_metadata(dst_var: &mut DPKPROPVARIANT, varSrc: &DPKPROPVARIANT) -> i32 {
    dst_var.vt = varSrc.vt;
    match varSrc.vt {
        DpkVarType::LpStr => {
            let DpkPropVariantValue::Bytes(src) = &varSrc.value else {
                return WMP_errInvalidParameter;
            };
            if !src.iter().any(|&byte| byte == 0) {
                return WMP_errInvalidParameter;
            }
            let mut dst = Vec::new();
            if dst.try_reserve_exact(src.len()).is_err() {
                return WMP_errOutOfMemory;
            }
            dst.extend_from_slice(src);
            dst_var.vt = DpkVarType::LpStr;
            dst_var.value = DpkPropVariantValue::Bytes(dst);
        }
        DpkVarType::LpWStr => {
            let DpkPropVariantValue::Wide(src) = &varSrc.value else {
                return WMP_errInvalidParameter;
            };
            if !src.iter().any(|&unit| unit == 0) {
                return WMP_errInvalidParameter;
            }
            let mut dst = Vec::new();
            if dst.try_reserve_exact(src.len()).is_err() {
                return WMP_errOutOfMemory;
            }
            dst.extend_from_slice(src);
            dst_var.vt = DpkVarType::LpWStr;
            dst_var.value = DpkPropVariantValue::Wide(dst);
        }
        DpkVarType::Ui2 => {
            let DpkPropVariantValue::Ui2(value) = &varSrc.value else {
                return WMP_errInvalidParameter;
            };
            dst_var.value = DpkPropVariantValue::Ui2(*value);
        }
        DpkVarType::Ui4 => {
            let DpkPropVariantValue::Ui4(value) = &varSrc.value else {
                return WMP_errInvalidParameter;
            };
            dst_var.value = DpkPropVariantValue::Ui4(*value);
        }
        DpkVarType::Empty => {
            *dst_var = DPKPROPVARIANT::default();
            debug_assert_eq!(DpkVarType::Empty, dst_var.vt);
        }
        _ => {
            debug_assert!(false);
            return WMP_errNotYetImplemented;
        }
    }

    WMP_errSuccess
}

/// Original function: `FreeDescMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:182`.
pub unsafe fn free_desc_metadata(pvar: &mut DPKPROPVARIANT) {
    match pvar.vt {
        DpkVarType::LpStr => {
            pvar.value = DpkPropVariantValue::Empty;
        }
        DpkVarType::LpWStr => {
            pvar.value = DpkPropVariantValue::Empty;
        }
        DpkVarType::Empty | DpkVarType::Ui2 | DpkVarType::Ui4 => {}
        _ => {
            debug_assert!(false);
        }
    }
}

/// Original function: `WriteDescMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:206`.
pub unsafe fn write_desc_metadata(
    image_encode: &mut tagPKImageEncode,
    var: &DPKPROPVARIANT,
    wmp_de: &mut tagWmpDE,
    curr_desc_metadata_offset: &mut u32,
    off_pos: &mut usize,
) -> i32 {
    let p_de_misc = &mut image_encode.WMP.wmiDEMisc;
    let Some(p_ws) = image_encode.pStream else {
        return WMP_errInvalidParameter;
    };
    let p_ws = &mut *p_ws.as_ptr();
    let mut ui_metadata_offset_size = 0;
    let mut ui_count = 0;
    let mut ui_data_written_to_offset = 0;
    let mut ui_temp = 0;

    if p_de_misc.uDescMetadataOffset == 0 || p_de_misc.uDescMetadataByteCount == 0 {
        return WMP_errSuccess;
    }

    if *curr_desc_metadata_offset > p_de_misc.uDescMetadataByteCount {
        return WMP_errBufferOverflow;
    }

    match var.vt {
        DpkVarType::Empty => {}
        DpkVarType::LpStr => {
            let DpkPropVariantValue::Bytes(data) = &var.value else {
                return WMP_errInvalidParameter;
            };
            if !data.iter().any(|&byte| byte == 0) {
                return WMP_errInvalidParameter;
            }
            calc_metadata_size_lpstr(
                var,
                &mut ui_temp,
                &mut ui_metadata_offset_size,
                Some(&mut ui_count),
            );
            wmp_de.uCount = ui_count;
            let Some(value_or_offset) = p_de_misc
                .uDescMetadataOffset
                .checked_add(*curr_desc_metadata_offset)
            else {
                return WMP_errBufferOverflow;
            };
            wmp_de.uValueOrOffset = value_or_offset;
            let err = write_wmp_de(
                p_ws,
                off_pos,
                wmp_de,
                Some(data.as_slice()),
                Some(&mut ui_data_written_to_offset),
            );
            if err != WMP_errSuccess {
                return err;
            }
        }
        DpkVarType::LpWStr => {
            let DpkPropVariantValue::Wide(data) = &var.value else {
                return WMP_errInvalidParameter;
            };
            if !data.iter().any(|&unit| unit == 0) {
                return WMP_errInvalidParameter;
            }
            calc_metadata_size_lpwstr(
                var,
                &mut ui_temp,
                &mut ui_metadata_offset_size,
                Some(&mut ui_count),
            );
            wmp_de.uCount = ui_count;
            let Some(value_or_offset) = p_de_misc
                .uDescMetadataOffset
                .checked_add(*curr_desc_metadata_offset)
            else {
                return WMP_errBufferOverflow;
            };
            wmp_de.uValueOrOffset = value_or_offset;
            let Some(byte_count) = data.len().checked_mul(std::mem::size_of::<u16>()) else {
                return WMP_errBufferOverflow;
            };
            let data_bytes = std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), byte_count);
            let err = write_wmp_de(
                p_ws,
                off_pos,
                wmp_de,
                Some(data_bytes),
                Some(&mut ui_data_written_to_offset),
            );
            if err != WMP_errSuccess {
                return err;
            }
        }
        DpkVarType::Ui2 => {
            calc_metadata_size_ui2(var, &mut ui_temp, &mut ui_metadata_offset_size);
            wmp_de.uCount = 1;
            let DpkPropVariantValue::Ui2(value) = &var.value else {
                return WMP_errInvalidParameter;
            };
            wmp_de.uValueOrOffset = *value as u32;
            let err = write_wmp_de(p_ws, off_pos, wmp_de, None, None);
            if err != WMP_errSuccess {
                return err;
            }
        }
        DpkVarType::Ui4 => {
            calc_metadata_size_ui4(var, &mut ui_temp, &mut ui_metadata_offset_size);
            wmp_de.uCount = 1;
            let DpkPropVariantValue::Ui4(value) = &var.value else {
                return WMP_errInvalidParameter;
            };
            wmp_de.uValueOrOffset = *value;
            let err = write_wmp_de(p_ws, off_pos, wmp_de, None, None);
            if err != WMP_errSuccess {
                return err;
            }
        }
        _ => {
            debug_assert!(false);
            return WMP_errNotYetImplemented;
        }
    }

    let Some(next_offset) = curr_desc_metadata_offset.checked_add(ui_data_written_to_offset) else {
        return WMP_errBufferOverflow;
    };
    if next_offset > p_de_misc.uDescMetadataByteCount {
        return WMP_errBufferOverflow;
    }
    *curr_desc_metadata_offset = next_offset;

    WMP_errSuccess
}

/// Original function: `WriteContainerPre` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:279`.
pub unsafe fn write_container_pre(pIE: *mut tagPKImageEncode) -> i32 {
    let mut err = WMP_errSuccess;
    let _ = err;
    const OFFSET_OF_PFD: u32 = 0x20;
    let Some(pWS) = (*pIE).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let Some(get_pos) = (*pWS).GetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(set_pos) = (*pWS).SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(write) = (*pWS).Write else {
        return WMP_errInvalidParameter;
    };
    let pDEMisc = std::ptr::addr_of_mut!((*pIE).WMP.wmiDEMisc);
    let mut pi = tagPKPixelInfo::default();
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
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageDescription,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCameraMake,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCameraModel,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPageName,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPageNumber,
            uType: WMP_typSHORT,
            uCount: 2,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagSoftware,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagDateTime,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagArtist,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagHostComputer,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagRatingStars,
            uType: WMP_typSHORT,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagRatingValue,
            uType: WMP_typSHORT,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCopyright,
            uType: WMP_typASCII,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagCaption,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagXMPMetadata,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagIPTCNAAMetadata,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPhotoshopMetadata,
            uType: WMP_typBYTE,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagEXIFMetadata,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagIccProfile,
            uType: WMP_typUNDEFINED,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagGPSInfoMetadata,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagPixelFormat,
            uType: WMP_typBYTE,
            uCount: 16,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagTransformation,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageWidth,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageHeight,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagWidthResolution,
            uType: WMP_typFLOAT,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagHeightResolution,
            uType: WMP_typFLOAT,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageOffset,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagImageByteCount,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagAlphaOffset,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
        tagWmpDE {
            uTag: WMP_tagAlphaByteCount,
            uType: WMP_typLONG,
            uCount: 1,
            uValueOrOffset: u32::MAX,
        },
    ];
    let mut cWmpDEs = wmpDEs.len() as u16;
    let mut i = 0usize;
    let zero_len = (SIZEOF_IFD_ENTRY as usize) * wmpDEs.len() + std::mem::size_of::<u32>();
    let zero = vec![0_u8; zero_len];
    debug_assert!(zero_len > 0x20);

    'cleanup: loop {
        err = get_pos(&mut *pWS, &mut offPos);
        if err < 0 {
            break 'cleanup;
        }
        if offPos != 0 {
            err = WMP_errUnsupportedFormat;
            break 'cleanup;
        }

        err = write(&mut *pWS, &iimm);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_short(&mut *pWS, offPos, 0x01bc);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_long(&mut *pWS, offPos, OFFSET_OF_PFD);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 4;

        (*pDEMisc).uOffPixelFormat = offPos as u32;
        pi.pGUIDPixFmt = Some((*pIE).guidPixFormat);
        err = pixel_format_lookup(&mut pi, LOOKUP_FORWARD);
        if err < 0 {
            break 'cleanup;
        }

        let guid = &(*pIE).guidPixFormat;
        err = put_u_long(&mut *pWS, offPos, guid.data1);
        if err < 0 {
            break 'cleanup;
        }
        err = put_u_short(&mut *pWS, offPos + 4, guid.data2);
        if err < 0 {
            break 'cleanup;
        }
        err = put_u_short(&mut *pWS, offPos + 6, guid.data3);
        if err < 0 {
            break 'cleanup;
        }
        err = write(&mut *pWS, &guid.data4);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 16;

        err = calc_metadata_offset_size(pIE, &mut cInactiveMetadata, &mut cbMetadataOffsetSize);
        if err < 0 {
            break 'cleanup;
        }
        cWmpDEs = cWmpDEs.wrapping_sub(cInactiveMetadata);

        debug_assert!(offPos <= OFFSET_OF_PFD as usize);
        if offPos < OFFSET_OF_PFD as usize {
            err = write(&mut *pWS, &zero[..OFFSET_OF_PFD as usize - offPos]);
            if err < 0 {
                break 'cleanup;
            }
        }
        offPos = OFFSET_OF_PFD as usize;

        if !(*pIE).WMP.bHasAlpha
            || AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) != Some(AlphaMode::Planar)
        {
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
            + std::mem::size_of::<u16>()
            + SIZEOF_IFD_ENTRY as usize * cWmpDEs as usize
            + std::mem::size_of::<u32>()) as u32;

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

        err = put_u_short(&mut *pWS, offPos, cWmpDEs);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        let zero_fill_len =
            SIZEOF_IFD_ENTRY as usize * cWmpDEs as usize + std::mem::size_of::<u32>();
        err = write(&mut *pWS, &zero[..zero_fill_len]);
        if err < 0 {
            break 'cleanup;
        }

        let desc = [
            &(*pIE).sDescMetadata.pvarDocumentName,
            &(*pIE).sDescMetadata.pvarImageDescription,
            &(*pIE).sDescMetadata.pvarCameraMake,
            &(*pIE).sDescMetadata.pvarCameraModel,
            &(*pIE).sDescMetadata.pvarPageName,
            &(*pIE).sDescMetadata.pvarPageNumber,
            &(*pIE).sDescMetadata.pvarSoftware,
            &(*pIE).sDescMetadata.pvarDateTime,
            &(*pIE).sDescMetadata.pvarArtist,
            &(*pIE).sDescMetadata.pvarHostComputer,
            &(*pIE).sDescMetadata.pvarRatingStars,
            &(*pIE).sDescMetadata.pvarRatingValue,
            &(*pIE).sDescMetadata.pvarCopyright,
            &(*pIE).sDescMetadata.pvarCaption,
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
        for (desc_var, desc_tag) in desc.into_iter().zip(desc_tags) {
            let mut wmpDE = wmpDEs[i].clone();
            i += 1;
            debug_assert_eq!(desc_tag, wmpDE.uTag);
            err = write_desc_metadata(
                &mut *pIE,
                desc_var,
                &mut wmpDE,
                &mut uiCurrDescMetadataOffset,
                &mut offPos,
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        let mut wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagXMPMetadata, wmpDE.uTag);
        if (*pIE).cbXMPMetadataByteCount > 0 {
            let Some(metadata) = (*pIE).xmpMetadataMemory.as_ref() else {
                err = WMP_errInvalidParameter;
                break 'cleanup;
            };
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbXMPMetadataByteCount;
            wmpDE.uValueOrOffset = (*pDEMisc).uXMPMetadataOffset;
            err = write_wmp_de(
                &mut *pWS,
                &mut offPos,
                &wmpDE,
                Some(metadata.as_ref()),
                Some(&mut uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagIPTCNAAMetadata, wmpDE.uTag);
        if (*pIE).cbIPTCNAAMetadataByteCount > 0 {
            let Some(metadata) = (*pIE).iptcNAAMetadataMemory.as_ref() else {
                err = WMP_errInvalidParameter;
                break 'cleanup;
            };
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbIPTCNAAMetadataByteCount;
            wmpDE.uValueOrOffset = (*pDEMisc).uIPTCNAAMetadataOffset;
            err = write_wmp_de(
                &mut *pWS,
                &mut offPos,
                &wmpDE,
                Some(metadata.as_ref()),
                Some(&mut uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagPhotoshopMetadata, wmpDE.uTag);
        if (*pIE).cbPhotoshopMetadataByteCount > 0 {
            let Some(metadata) = (*pIE).photoshopMetadataMemory.as_ref() else {
                err = WMP_errInvalidParameter;
                break 'cleanup;
            };
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbPhotoshopMetadataByteCount;
            wmpDE.uValueOrOffset = (*pDEMisc).uPhotoshopMetadataOffset;
            err = write_wmp_de(
                &mut *pWS,
                &mut offPos,
                &wmpDE,
                Some(metadata.as_ref()),
                Some(&mut uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagEXIFMetadata, wmpDE.uTag);
        if (*pIE).cbEXIFMetadataByteCount > 0 {
            let Some(metadata) = (*pIE).exifMetadataMemory.as_ref() else {
                err = WMP_errInvalidParameter;
                break 'cleanup;
            };
            let mut uiTemp: u32;
            if ((*pDEMisc).uEXIFMetadataOffset & 1) != 0 {
                err = set_pos(&mut *pWS, (*pDEMisc).uEXIFMetadataOffset as usize);
                if err < 0 {
                    break 'cleanup;
                }
                err = write(&mut *pWS, &zero[..1]);
                if err < 0 {
                    break 'cleanup;
                }
            }
            (*pDEMisc).uEXIFMetadataOffset = (*pDEMisc)
                .uEXIFMetadataOffset
                .wrapping_add((*pDEMisc).uEXIFMetadataOffset & 1);
            wmpDE.uValueOrOffset = (*pDEMisc).uEXIFMetadataOffset;
            err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
            if err < 0 {
                break 'cleanup;
            }
            let Some(exif_temp_len) = (*pDEMisc)
                .uEXIFMetadataOffset
                .checked_add((*pIE).cbEXIFMetadataByteCount)
            else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            let mut exif_metadata = Vec::new();
            if exif_metadata
                .try_reserve_exact(exif_temp_len as usize)
                .is_err()
            {
                err = WMP_errOutOfMemory;
                break 'cleanup;
            }
            exif_metadata.resize(exif_temp_len as usize, 0);
            uiTemp = (*pDEMisc).uEXIFMetadataOffset;
            let exif_byte_count = (*pIE).cbEXIFMetadataByteCount as usize;
            if metadata.len() < exif_byte_count {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            }
            err = buffer_copy_ifd(
                Some(&metadata[..exif_byte_count]),
                0,
                WMP_INTEL_ENDIAN,
                Some(exif_metadata.as_mut_slice()),
                Some(&mut uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_pos(&mut *pWS, (*pDEMisc).uEXIFMetadataOffset as usize);
            if err < 0 {
                break 'cleanup;
            }
            let exif_offset = (*pDEMisc).uEXIFMetadataOffset as usize;
            err = write(
                &mut *pWS,
                &exif_metadata[exif_offset..exif_offset + exif_byte_count],
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagIccProfile, wmpDE.uTag);
        if (*pIE).cbColorContext > 0 {
            let Some(metadata) = (*pIE).colorContextMemory.as_ref() else {
                err = WMP_errInvalidParameter;
                break 'cleanup;
            };
            let mut uiTemp = 0_u32;
            wmpDE.uCount = (*pIE).cbColorContext;
            wmpDE.uValueOrOffset = (*pDEMisc).uColorProfileOffset;
            err = write_wmp_de(
                &mut *pWS,
                &mut offPos,
                &wmpDE,
                Some(metadata.as_ref()),
                Some(&mut uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagGPSInfoMetadata, wmpDE.uTag);
        if (*pIE).cbGPSInfoMetadataByteCount > 0 {
            let Some(metadata) = (*pIE).gpsInfoMetadataMemory.as_ref() else {
                err = WMP_errInvalidParameter;
                break 'cleanup;
            };
            let mut uiTemp: u32;
            if ((*pDEMisc).uGPSInfoMetadataOffset & 1) != 0 {
                err = set_pos(&mut *pWS, (*pDEMisc).uGPSInfoMetadataOffset as usize);
                if err < 0 {
                    break 'cleanup;
                }
                err = write(&mut *pWS, &zero[..1]);
                if err < 0 {
                    break 'cleanup;
                }
            }
            (*pDEMisc).uGPSInfoMetadataOffset = (*pDEMisc)
                .uGPSInfoMetadataOffset
                .wrapping_add((*pDEMisc).uGPSInfoMetadataOffset & 1);
            wmpDE.uValueOrOffset = (*pDEMisc).uGPSInfoMetadataOffset;
            err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
            if err < 0 {
                break 'cleanup;
            }
            let Some(gps_temp_len) = (*pDEMisc)
                .uGPSInfoMetadataOffset
                .checked_add((*pIE).cbGPSInfoMetadataByteCount)
            else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            let mut gps_info_metadata = Vec::new();
            if gps_info_metadata
                .try_reserve_exact(gps_temp_len as usize)
                .is_err()
            {
                err = WMP_errOutOfMemory;
                break 'cleanup;
            }
            gps_info_metadata.resize(gps_temp_len as usize, 0);
            uiTemp = (*pDEMisc).uGPSInfoMetadataOffset;
            let gps_byte_count = (*pIE).cbGPSInfoMetadataByteCount as usize;
            if metadata.len() < gps_byte_count {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            }
            err = buffer_copy_ifd(
                Some(&metadata[..gps_byte_count]),
                0,
                WMP_INTEL_ENDIAN,
                Some(gps_info_metadata.as_mut_slice()),
                Some(&mut uiTemp),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_pos(&mut *pWS, (*pDEMisc).uGPSInfoMetadataOffset as usize);
            if err < 0 {
                break 'cleanup;
            }
            let gps_offset = (*pDEMisc).uGPSInfoMetadataOffset as usize;
            err = write(
                &mut *pWS,
                &gps_info_metadata[gps_offset..gps_offset + gps_byte_count],
            );
            if err < 0 {
                break 'cleanup;
            }
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagPixelFormat, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pDEMisc).uOffPixelFormat;
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagTransformation, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).WMP.oOrientation as u32;
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageWidth, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).uWidth;
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageHeight, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).uHeight;
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagWidthResolution, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).fResX.to_bits();
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagHeightResolution, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pIE).fResY.to_bits();
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageOffset, wmpDE.uTag);
        wmpDE.uValueOrOffset = (*pDEMisc).uImageOffset;
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        wmpDE = wmpDEs[i].clone();
        i += 1;
        debug_assert_eq!(WMP_tagImageByteCount, wmpDE.uTag);
        (*pDEMisc).uOffImageByteCount = offPos as u32;
        wmpDE.uValueOrOffset = 0;
        err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
        if err < 0 {
            break 'cleanup;
        }

        if (*pIE).WMP.bHasAlpha
            && AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) == Some(AlphaMode::Planar)
        {
            wmpDE = wmpDEs[i].clone();
            i += 1;
            debug_assert_eq!(WMP_tagAlphaOffset, wmpDE.uTag);
            (*pDEMisc).uOffAlphaOffset = offPos as u32;
            wmpDE.uValueOrOffset = 0;
            err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
            if err < 0 {
                break 'cleanup;
            }

            wmpDE = wmpDEs[i].clone();
            debug_assert_eq!(WMP_tagAlphaByteCount, wmpDE.uTag);
            (*pDEMisc).uOffAlphaByteCount = offPos as u32;
            wmpDE.uValueOrOffset = 0;
            err = write_wmp_de(&mut *pWS, &mut offPos, &wmpDE, None, None);
            if err < 0 {
                break 'cleanup;
            }
        }

        err = put_u_long(&mut *pWS, offPos, 0);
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
                (*pDEMisc).uColorProfileOffset == offPos as u32
                    || (*pDEMisc).uDescMetadataOffset == offPos as u32
                    || (*pDEMisc).uXMPMetadataOffset == offPos as u32
                    || (*pDEMisc).uIPTCNAAMetadataOffset == offPos as u32
                    || (*pDEMisc).uPhotoshopMetadataOffset == offPos as u32
                    || (*pDEMisc).uEXIFMetadataOffset == offPos as u32
                    || (*pDEMisc).uGPSInfoMetadataOffset == offPos as u32
            );
            err = set_pos(&mut *pWS, (*pDEMisc).uImageOffset as usize);
            if err < 0 {
                break 'cleanup;
            }
            offPos = (*pDEMisc).uImageOffset as usize;
        }
        debug_assert_eq!((*pDEMisc).uImageOffset as usize, offPos);
        break 'cleanup;
    }

    err
}

/// Original function: `WriteContainerPost` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:704`.
pub unsafe fn write_container_post(pIE: *mut tagPKImageEncode) -> i32 {
    let Some(pWS) = (*pIE).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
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

    deImageByteCount.uValueOrOffset = (*pIE).WMP.nCbImage as u32;
    offPos = (*pDEMisc).uOffImageByteCount as usize;
    let mut err = write_wmp_de(&mut *pWS, &mut offPos, &deImageByteCount, None, None);
    if err != WMP_errSuccess {
        return err;
    }

    if (*pIE).WMP.bHasAlpha
        && AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) == Some(AlphaMode::Planar)
    {
        deAlphaOffset.uValueOrOffset = (*pIE).WMP.nOffAlpha as u32;
        offPos = (*pDEMisc).uOffAlphaOffset as usize;
        err = write_wmp_de(&mut *pWS, &mut offPos, &deAlphaOffset, None, None);
        if err != WMP_errSuccess {
            return err;
        }

        deAlphaByteCount.uValueOrOffset = ((*pIE).WMP.nCbAlpha + (*pIE).WMP.nOffAlpha) as u32;
        offPos = (*pDEMisc).uOffAlphaByteCount as usize;
        err = write_wmp_de(&mut *pWS, &mut offPos, &deAlphaByteCount, None, None);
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
    param: Option<&crate::jxrgluelib::jxrglue::tagWmpStrCodecParam>,
    cbParam: usize,
) -> i32 {
    if std::mem::size_of_val(&(*pIE).WMP.wmiSCP) != cbParam {
        return WMP_errInvalidArgument;
    }
    let Some(param) = param else {
        return WMP_errInvalidArgument;
    };

    (*pIE).WMP.wmiSCP = *param;
    (*pIE).WMP.wmiSCP_Alpha = *param;
    (*pIE).pStream = NonNull::new(pStream);

    (*pIE).WMP.wmiSCP.pWStream = NonNull::new(pStream);
    (*pIE).WMP.wmiSCP_Alpha.pWStream = NonNull::new(pStream);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_Terminate_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:760`.
pub unsafe fn pk_image_encode_terminate_wmp(_pIE: *mut tagPKImageEncode) -> i32 {
    let err = WMP_errSuccess;
    err
}

/// Original function: `PKImageEncode_EncodeContent_Init` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:769`.
pub unsafe fn pk_image_encode_encode_content_init(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    cLine: u32,
    pbPixels: *mut u8,
    cbStride: u32,
) -> i32 {
    (*pIE).WMP.wmiI.cWidth = (*pIE).uWidth as usize;
    (*pIE).WMP.wmiI.cHeight = (*pIE).uHeight as usize;
    (*pIE).WMP.wmiI.bdBitDepth = PI.bdBitDepth;
    (*pIE).WMP.wmiI.cBitsPerUnit = PI.cbitUnit as usize;
    (*pIE).WMP.wmiI.bRGB = ((PI.grBit & PixelFormatFlags::BGR) == PixelFormatFlags::NONE) as i32;
    (*pIE).WMP.wmiI.cfColorFormat = PI.cfColorFormat;
    (*pIE).WMP.wmiI.oOrientation = (*pIE).WMP.oOrientation;

    if 0 == (pbPixels as usize % 128)
        && 0 == ((*pIE).uWidth % 16)
        && 0 == (cLine % 16)
        && 0 == (cbStride % 128)
    {
        (*pIE).WMP.wmiI.fPaddedUserBuffer = crate::TRUE;
    }

    if PI.cfColorFormat == ColorFormat::NComponent
        && (PI.grBit & PixelFormatFlags::HAS_ALPHA) == PixelFormatFlags::NONE
    {
        (*pIE).WMP.wmiSCP.cChannel = PI.cChannel;
    } else {
        (*pIE).WMP.wmiSCP.cChannel = PI.cChannel - 1;
    }

    (*pIE).idxCurrentLine = 0;

    (*pIE).WMP.wmiSCP.fMeasurePerf = crate::TRUE;
    let mut ctx_sc = None;
    if image_str_enc_init(
        std::ptr::addr_of_mut!((*pIE).WMP.wmiI),
        std::ptr::addr_of_mut!((*pIE).WMP.wmiSCP),
        &mut ctx_sc,
    ) != crate::ICERR_OK
    {
        return WMP_errFail;
    }
    let Some(ctx_sc) = ctx_sc else {
        return WMP_errFail;
    };
    (*pIE).WMP.ctxSC = Some(ctx_sc);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeContent_Encode` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:819`.
pub unsafe fn pk_image_encode_encode_content_encode(
    pIE: *mut tagPKImageEncode,
    cLine: u32,
    pbPixels: *mut u8,
    cbStride: u32,
) -> i32 {
    let mut i: u32 = 0;

    while i < cLine {
        let f420 = (*pIE).WMP.wmiI.cfColorFormat == ColorFormat::Yuv420
            || ((*pIE).WMP.wmiSCP.bYUVData != 0
                && (*pIE).WMP.wmiSCP.cfColorFormat == ColorFormat::Yuv420);
        let wmiBI = tagCWMImageBufferInfo {
            pv: NonNull::new(
                pbPixels.add((cbStride as usize * i as usize) / if f420 { 2 } else { 1 }),
            ),
            cLine: std::cmp::min(16, cLine - i) as usize,
            cbStride: cbStride as usize,
        };
        let Some(ctx_sc) = (*pIE).WMP.ctxSC.as_mut() else {
            return WMP_errFail;
        };
        if image_str_enc_encode(ctx_sc.as_mut(), std::ptr::addr_of!(wmiBI)) != crate::ICERR_OK {
            return WMP_errFail;
        }
        i += 16;
    }
    (*pIE).idxCurrentLine = (*pIE).idxCurrentLine.wrapping_add(cLine);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeContent_Term` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:845`.
pub unsafe fn pk_image_encode_encode_content_term(pIE: *mut tagPKImageEncode) -> i32 {
    let Some(ctx_sc) = (*pIE).WMP.ctxSC.take() else {
        return WMP_errFail;
    };
    if image_str_enc_term(ctx_sc) != crate::ICERR_OK {
        return WMP_errFail;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeContent` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:855`.
pub unsafe fn pk_image_encode_encode_content(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    cLine: u32,
    pbPixels: *mut u8,
    cbStride: u32,
) -> i32 {
    let mut offPos: usize = 0;
    let Some(p_stream) = (*pIE).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let Some(get_pos) = (*p_stream).GetPos else {
        return WMP_errInvalidParameter;
    };

    let mut err = get_pos(&mut *p_stream, &mut offPos);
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

    err = get_pos(&mut *p_stream, &mut offPos);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbImage = offPos as i64 - (*pIE).WMP.nOffImage;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha_Init` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:880`.
pub unsafe fn pk_image_encode_encode_alpha_init(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    _cLine: u32,
    _pbPixels: *mut u8,
    _cbStride: u32,
) -> i32 {
    (*pIE).WMP.wmiI_Alpha = (*pIE).WMP.wmiI;

    (*pIE).WMP.wmiI_Alpha.cWidth = (*pIE).uWidth as usize;
    (*pIE).WMP.wmiI_Alpha.cHeight = (*pIE).uHeight as usize;
    (*pIE).WMP.wmiI_Alpha.bdBitDepth = PI.bdBitDepth;
    (*pIE).WMP.wmiI_Alpha.cBitsPerUnit = PI.cbitUnit as usize;
    (*pIE).WMP.wmiI_Alpha.bRGB =
        ((PI.grBit & PixelFormatFlags::BGR) == PixelFormatFlags::NONE) as i32;
    (*pIE).WMP.wmiI.oOrientation = (*pIE).WMP.oOrientation;

    match (*pIE).WMP.wmiI.bdBitDepth {
        BitDepth::Eight => {
            (*pIE).WMP.wmiI_Alpha.cLeadingPadding += ((*pIE).WMP.wmiI.cBitsPerUnit >> 3) - 1;
        }
        BitDepth::Sixteen | BitDepth::SixteenS | BitDepth::SixteenF => {
            (*pIE).WMP.wmiI_Alpha.cLeadingPadding +=
                ((*pIE).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<u16>() - 1;
        }
        BitDepth::ThirtyTwo | BitDepth::ThirtyTwoS | BitDepth::ThirtyTwoF => {
            (*pIE).WMP.wmiI_Alpha.cLeadingPadding +=
                ((*pIE).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<f32>() - 1;
        }
        BitDepth::Five | BitDepth::Ten | BitDepth::FiveSixFive => {}
        _ => {}
    }

    (*pIE).WMP.wmiI_Alpha.cfColorFormat = ColorFormat::YOnly;

    (*pIE).WMP.wmiSCP_Alpha.cfColorFormat = ColorFormat::YOnly;

    (*pIE).idxCurrentLine = 0;
    (*pIE).WMP.wmiSCP_Alpha.fMeasurePerf = crate::TRUE;
    let mut ctx_sc_alpha = None;
    if image_str_enc_init(
        std::ptr::addr_of_mut!((*pIE).WMP.wmiI_Alpha),
        std::ptr::addr_of_mut!((*pIE).WMP.wmiSCP_Alpha),
        &mut ctx_sc_alpha,
    ) != crate::ICERR_OK
    {
        return WMP_errFail;
    }
    let Some(ctx_sc_alpha) = ctx_sc_alpha else {
        return WMP_errFail;
    };
    (*pIE).WMP.ctxSC_Alpha = Some(ctx_sc_alpha);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha_Encode` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:945`.
pub unsafe fn pk_image_encode_encode_alpha_encode(
    pIE: *mut tagPKImageEncode,
    cLine: u32,
    pbPixels: *mut u8,
    cbStride: u32,
) -> i32 {
    let mut i: u32 = 0;

    while i < cLine {
        let wmiBI = tagCWMImageBufferInfo {
            pv: NonNull::new(pbPixels.add(cbStride as usize * i as usize)),
            cLine: std::cmp::min(16, cLine - i) as usize,
            cbStride: cbStride as usize,
        };
        let Some(ctx_sc_alpha) = (*pIE).WMP.ctxSC_Alpha.as_mut() else {
            return WMP_errFail;
        };
        if image_str_enc_encode(ctx_sc_alpha.as_mut(), std::ptr::addr_of!(wmiBI)) != crate::ICERR_OK
        {
            return WMP_errFail;
        }
        i += 16;
    }
    (*pIE).idxCurrentLine = (*pIE).idxCurrentLine.wrapping_add(cLine);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha_Term` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:969`.
pub unsafe fn pk_image_encode_encode_alpha_term(pIE: *mut tagPKImageEncode) -> i32 {
    let Some(ctx_sc_alpha) = (*pIE).WMP.ctxSC_Alpha.take() else {
        return WMP_errFail;
    };
    if image_str_enc_term(ctx_sc_alpha) != crate::ICERR_OK {
        return WMP_errFail;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_EncodeAlpha` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:979`.
pub unsafe fn pk_image_encode_encode_alpha(
    pIE: *mut tagPKImageEncode,
    PI: tagPKPixelInfo,
    cLine: u32,
    pbPixels: *mut u8,
    cbStride: u32,
) -> i32 {
    let mut offPos: usize = 0;
    let Some(p_stream) = (*pIE).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let Some(get_pos) = (*p_stream).GetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(write) = (*p_stream).Write else {
        return WMP_errInvalidParameter;
    };

    let mut err = get_pos(&mut *p_stream, &mut offPos);
    if err != WMP_errSuccess {
        return err;
    }
    if (offPos & 1) != 0 {
        let zero = 0_u8;
        err = write(&mut *p_stream, &[zero]);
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

    err = get_pos(&mut *p_stream, &mut offPos);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbAlpha = offPos as i64 - (*pIE).WMP.nOffAlpha;

    WMP_errSuccess
}

/// Original function: `SetMetadata` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1012`.
pub unsafe fn set_metadata(
    pIE: *mut tagPKImageEncode,
    metadata: Option<&[u8]>,
    pcb_set: &mut u32,
    owner: &mut Option<Box<[u8]>>,
) -> i32 {
    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };
    let Some(metadata) = metadata else {
        return WMP_errInvalidParameter;
    };
    let Ok(metadata_len) = u32::try_from(metadata.len()) else {
        return WMP_errBufferOverflow;
    };

    if image_encode.fHeaderDone {
        return WMP_errOutOfSequence;
    }

    *owner = None;
    *pcb_set = 0;

    let mut owned = Vec::new();
    if owned.try_reserve_exact(metadata.len()).is_err() {
        return WMP_errOutOfMemory;
    }
    owned.extend_from_slice(metadata);

    *owner = Some(owned.into_boxed_slice());
    *pcb_set = metadata_len;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_SetColorContext_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1038`.
pub unsafe fn pk_image_encode_set_color_context_wmp(
    pIE: *mut tagPKImageEncode,
    colorContext: Option<&[u8]>,
) -> i32 {
    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };
    let Some(color_context) = colorContext else {
        return WMP_errInvalidParameter;
    };

    set_metadata(
        pIE,
        Some(color_context),
        &mut image_encode.cbColorContext,
        &mut image_encode.colorContextMemory,
    )
}

/// Original function: `PKImageEncode_SetXMPMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1047`.
pub unsafe fn pk_image_encode_set_xmpmetadata_wmp(
    pIE: *mut tagPKImageEncode,
    xmp_metadata: Option<&[u8]>,
) -> i32 {
    let cbTemp: u32;
    let open_tag = b"<dc:format>";
    let close_tag = b"</dc:format>";
    let hd_photo_format = b"<dc:format>image/vnd.ms-photo</dc:format>";

    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };

    if image_encode.fHeaderDone {
        return WMP_errOutOfSequence;
    }
    let Some(xmp_metadata) = xmp_metadata else {
        return WMP_errInvalidParameter;
    };
    let Ok(mut cbXMPMetadata) = u32::try_from(xmp_metadata.len()) else {
        return WMP_errBufferOverflow;
    };

    image_encode.xmpMetadataMemory = None;
    image_encode.cbXMPMetadataByteCount = 0;

    let Some(cb_buffer) = cbXMPMetadata
        .checked_add(1)
        .and_then(|cb| cb.checked_add(open_tag.len() as u32))
        .and_then(|cb| cb.checked_add(close_tag.len() as u32))
        .and_then(|cb| cb.checked_add(hd_photo_format.len() as u32))
        .map(|cb| cb as usize)
    else {
        image_encode.cbXMPMetadataByteCount = 0;
        return WMP_errBufferOverflow;
    };
    let mut temp = Vec::new();
    if temp.try_reserve_exact(cb_buffer).is_err() {
        image_encode.cbXMPMetadataByteCount = 0;
        return WMP_errOutOfMemory;
    };
    temp.extend_from_slice(xmp_metadata);
    temp.push(0);
    temp.resize(cb_buffer, 0);

    let mut metadata_len = 0usize;
    while metadata_len < cbXMPMetadata as usize && temp[metadata_len] != 0 {
        metadata_len += 1;
    }
    cbXMPMetadata = metadata_len as u32;

    let mut format_begin = None;
    let mut i = 0usize;
    while i + open_tag.len() <= metadata_len {
        if &temp[i..i + open_tag.len()] == open_tag {
            format_begin = Some(i);
            break;
        }
        i += 1;
    }

    if let Some(format_begin) = format_begin {
        let mut format_end = None;
        i = format_begin;
        while i + close_tag.len() <= metadata_len {
            if &temp[i..i + close_tag.len()] == close_tag {
                format_end = Some(i);
                break;
            }
            i += 1;
        }
        let Some(mut format_end) = format_end else {
            image_encode.cbXMPMetadataByteCount = 0;
            return WMP_errFail;
        };

        let mut less_than = None;
        i = format_begin + open_tag.len();
        while i < metadata_len {
            if temp[i] == b'<' {
                less_than = Some(i);
                break;
            }
            i += 1;
        }
        if less_than != Some(format_end) {
            image_encode.cbXMPMetadataByteCount = 0;
            return WMP_errFail;
        }
        format_end += close_tag.len();

        let format_span = (format_end - format_begin) as u32;
        cbTemp = cbXMPMetadata - format_span + hd_photo_format.len() as u32;
        debug_assert!(cbTemp as usize <= cb_buffer);
        if format_begin + hd_photo_format.len() > cb_buffer {
            image_encode.cbXMPMetadataByteCount = 0;
            return WMP_errBufferOverflow;
        }
        temp.copy_within(
            format_end..cbXMPMetadata as usize,
            format_begin + hd_photo_format.len(),
        );
        temp[format_begin..format_begin + hd_photo_format.len()].copy_from_slice(hd_photo_format);
    } else {
        cbTemp = cbXMPMetadata;
    }

    let mut metadata = Vec::new();
    if metadata.try_reserve_exact(cbTemp as usize).is_err() {
        image_encode.cbXMPMetadataByteCount = 0;
        return WMP_errOutOfMemory;
    }
    metadata.extend_from_slice(&temp[..cbTemp as usize]);
    image_encode.xmpMetadataMemory = Some(metadata.into_boxed_slice());
    image_encode.cbXMPMetadataByteCount = cbTemp;
    WMP_errSuccess
}

/// Original function: `PKImageEncode_SetEXIFMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1112`.
pub unsafe fn pk_image_encode_set_exifmetadata_wmp(
    pIE: *mut tagPKImageEncode,
    exif_metadata: Option<&[u8]>,
) -> i32 {
    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };

    set_metadata(
        pIE,
        exif_metadata,
        &mut image_encode.cbEXIFMetadataByteCount,
        &mut image_encode.exifMetadataMemory,
    )
}

/// Original function: `PKImageEncode_SetGPSInfoMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1120`.
pub unsafe fn pk_image_encode_set_gpsinfo_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    gps_info_metadata: Option<&[u8]>,
) -> i32 {
    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };

    set_metadata(
        pIE,
        gps_info_metadata,
        &mut image_encode.cbGPSInfoMetadataByteCount,
        &mut image_encode.gpsInfoMetadataMemory,
    )
}

/// Original function: `PKImageEncode_SetIPTCNAAMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1128`.
pub unsafe fn pk_image_encode_set_iptcna_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    iptc_naa_metadata: Option<&[u8]>,
) -> i32 {
    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };

    set_metadata(
        pIE,
        iptc_naa_metadata,
        &mut image_encode.cbIPTCNAAMetadataByteCount,
        &mut image_encode.iptcNAAMetadataMemory,
    )
}

/// Original function: `PKImageEncode_SetPhotoshopMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1136`.
pub unsafe fn pk_image_encode_set_photoshop_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    photoshop_metadata: Option<&[u8]>,
) -> i32 {
    let Some(image_encode) = pIE.as_mut() else {
        return WMP_errInvalidParameter;
    };

    set_metadata(
        pIE,
        photoshop_metadata,
        &mut image_encode.cbPhotoshopMetadataByteCount,
        &mut image_encode.photoshopMetadataMemory,
    )
}

/// Original function: `PKImageEncode_SetDescriptiveMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1144`.
pub unsafe fn pk_image_encode_set_descriptive_metadata_wmp(
    pIE: *mut tagPKImageEncode,
    pSrcMeta: Option<&DESCRIPTIVEMETADATA>,
) -> i32 {
    let Some(src_meta) = pSrcMeta else {
        return WMP_errInvalidParameter;
    };
    let dst_meta = &mut (*pIE).sDescMetadata;

    if (*pIE).fHeaderDone {
        return WMP_errOutOfSequence;
    }

    for (dst, src) in [
        (
            &mut dst_meta.pvarImageDescription,
            &src_meta.pvarImageDescription,
        ),
        (&mut dst_meta.pvarCameraMake, &src_meta.pvarCameraMake),
        (&mut dst_meta.pvarCameraModel, &src_meta.pvarCameraModel),
        (&mut dst_meta.pvarSoftware, &src_meta.pvarSoftware),
        (&mut dst_meta.pvarDateTime, &src_meta.pvarDateTime),
        (&mut dst_meta.pvarArtist, &src_meta.pvarArtist),
        (&mut dst_meta.pvarCopyright, &src_meta.pvarCopyright),
        (&mut dst_meta.pvarRatingStars, &src_meta.pvarRatingStars),
        (&mut dst_meta.pvarRatingValue, &src_meta.pvarRatingValue),
        (&mut dst_meta.pvarCaption, &src_meta.pvarCaption),
        (&mut dst_meta.pvarDocumentName, &src_meta.pvarDocumentName),
        (&mut dst_meta.pvarPageName, &src_meta.pvarPageName),
        (&mut dst_meta.pvarPageNumber, &src_meta.pvarPageNumber),
        (&mut dst_meta.pvarHostComputer, &src_meta.pvarHostComputer),
    ] {
        let err = copy_desc_metadata(dst, src);
        if err != WMP_errSuccess {
            return err;
        }
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_WritePixels_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1178`.
pub unsafe fn pk_image_encode_write_pixels_wmp(
    pIE: *mut tagPKImageEncode,
    cLine: u32,
    pbPixels: &[u8],
    cbStride: u32,
) -> i32 {
    let mut PI = tagPKPixelInfo::default();

    debug_assert!(BandedEncodeState::Uninitialized == (*pIE).WMP.eBandedEncState);
    (*pIE).WMP.eBandedEncState = BandedEncodeState::NonBandedEncode;

    PI.pGUIDPixFmt = Some((*pIE).guidPixFormat);
    let mut err = pixel_format_lookup(&mut PI, LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.bHasAlpha = (PI.grBit & PixelFormatFlags::HAS_ALPHA) != PixelFormatFlags::NONE;

    if !(*pIE).fHeaderDone {
        err = write_container_pre(pIE);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).fHeaderDone = true;
    }

    let pb_pixels = pbPixels.as_ptr().cast_mut();
    err = pk_image_encode_encode_content(pIE, PI, cLine, pb_pixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    if (*pIE).WMP.bHasAlpha
        && AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) == Some(AlphaMode::Planar)
    {
        err = pk_image_encode_encode_alpha(pIE, PI, cLine, pb_pixels, cbStride);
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
) -> i32 {
    debug_assert!(BandedEncodeState::Uninitialized == (*pIE).WMP.eBandedEncState);
    (*pIE).WMP.eBandedEncState = BandedEncodeState::Init;
    (*pIE).WMP.pPATempFile = NonNull::new(pPATempFile);

    WMP_errSuccess
}

/// Original function: `PKImageEncode_WritePixelsBanded_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1235`.
pub unsafe fn pk_image_encode_write_pixels_banded_wmp(
    pIE: *mut tagPKImageEncode,
    cLine: u32,
    pbPixels: *mut u8,
    cbStride: u32,
    fLastCall: i32,
) -> i32 {
    let mut PI = tagPKPixelInfo::default();
    let mut fPI = FALSE;
    let eEncStateOrig = (*pIE).WMP.eBandedEncState;
    let pPATempFile = (*pIE).WMP.pPATempFile;

    if fLastCall == FALSE && 0 != cLine % 16 {
        return WMP_errMustBeMultipleOf16LinesUntilLastCall;
    }

    if !(*pIE).fHeaderDone || BandedEncodeState::Init == (*pIE).WMP.eBandedEncState {
        PI.pGUIDPixFmt = Some((*pIE).guidPixFormat);
        let err = pixel_format_lookup(&mut PI, LOOKUP_FORWARD);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.bHasAlpha = (PI.grBit & PixelFormatFlags::HAS_ALPHA) != PixelFormatFlags::NONE;
        fPI = TRUE;

        if (*pIE).WMP.bHasAlpha
            && AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) == Some(AlphaMode::Planar)
            && pPATempFile.is_none()
        {
            return WMP_errPlanarAlphaBandedEncRequiresTempFile;
        }
    }

    if !(*pIE).fHeaderDone {
        debug_assert!(fPI != FALSE);
        let err = write_container_pre(pIE);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).fHeaderDone = true;
    }

    if BandedEncodeState::Init == (*pIE).WMP.eBandedEncState {
        let mut offPos: usize = 0;
        let Some(p_stream) = (*pIE).pStream.map(NonNull::as_ptr) else {
            return WMP_errInvalidParameter;
        };
        let Some(get_pos) = (*p_stream).GetPos else {
            return WMP_errInvalidParameter;
        };
        let err = get_pos(&mut *p_stream, &mut offPos);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.nOffImage = offPos as _;

        debug_assert!(fPI != FALSE);
        let err = pk_image_encode_encode_content_init(pIE, PI, cLine, pbPixels, cbStride);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.eBandedEncState = BandedEncodeState::Encoding;
    }

    let mut err = pk_image_encode_encode_content_encode(pIE, cLine, pbPixels, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    if (*pIE).WMP.bHasAlpha
        && AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) == Some(AlphaMode::Planar)
    {
        if BandedEncodeState::Init == eEncStateOrig {
            let mut offStart: usize = 0;
            let Some(p_temp_file) = pPATempFile else {
                return WMP_errInvalidParameter;
            };
            let p_temp_file = p_temp_file.as_ptr();
            let Some(get_pos) = (*p_temp_file).GetPos else {
                return WMP_errInvalidParameter;
            };

            err = get_pos(&mut *p_temp_file, &mut offStart);
            if err != WMP_errSuccess {
                return err;
            }
            debug_assert_eq!(0, offStart);
            debug_assert_eq!((*pIE).WMP.wmiSCP_Alpha.pWStream, (*pIE).WMP.wmiSCP.pWStream);

            (*pIE).WMP.wmiSCP_Alpha.pWStream = NonNull::new(p_temp_file);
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
pub unsafe fn pk_image_encode_write_pixels_banded_end_wmp(pIE: *mut tagPKImageEncode) -> i32 {
    let Some(pMainStream) = (*pIE).WMP.wmiSCP.pWStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let mut offAlpha: usize = 0;
    let Some(main_get_pos) = (*pMainStream).GetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(main_write) = (*pMainStream).Write else {
        return WMP_errInvalidParameter;
    };

    debug_assert!(BandedEncodeState::Encoding == (*pIE).WMP.eBandedEncState);

    let mut err = pk_image_encode_encode_content_term(pIE);
    if err != WMP_errSuccess {
        return err;
    }
    err = main_get_pos(&mut *pMainStream, &mut offAlpha);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbImage = offAlpha as i64 - (*pIE).WMP.nOffImage;

    if (*pIE).WMP.bHasAlpha
        && AlphaMode::from_u8((*pIE).WMP.wmiSCP.uAlphaMode) == Some(AlphaMode::Planar)
    {
        let mut cbAlpha: usize = 0;
        let mut cbBytesCopied: usize;
        let Some(pAlphaStream) = (*pIE).WMP.wmiSCP_Alpha.pWStream.map(NonNull::as_ptr) else {
            return WMP_errInvalidParameter;
        };
        let Some(alpha_get_pos) = (*pAlphaStream).GetPos else {
            return WMP_errInvalidParameter;
        };
        let Some(alpha_set_pos) = (*pAlphaStream).SetPos else {
            return WMP_errInvalidParameter;
        };
        let Some(alpha_read) = (*pAlphaStream).Read else {
            return WMP_errInvalidParameter;
        };

        debug_assert!(pAlphaStream != pMainStream);

        err = pk_image_encode_encode_alpha_term(pIE);
        if err != WMP_errSuccess {
            return err;
        }

        err = alpha_get_pos(&mut *pAlphaStream, &mut cbAlpha);
        if err != WMP_errSuccess {
            return err;
        }

        cbBytesCopied = 0;
        err = alpha_set_pos(&mut *pAlphaStream, 0);
        if err != WMP_errSuccess {
            return err;
        }
        while cbBytesCopied < cbAlpha {
            let mut rgbBuf = [0_u8; TEMPFILE_COPYBUF_SIZE];
            let cbCopy = std::cmp::min(rgbBuf.len(), cbAlpha - cbBytesCopied);

            err = alpha_read(&mut *pAlphaStream, &mut rgbBuf[..cbCopy]);
            if err != WMP_errSuccess {
                return err;
            }
            err = main_write(&mut *pMainStream, &rgbBuf[..cbCopy]);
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
) -> i32 {
    let mut fResX: f32 = 0.0;
    let mut fResY: f32 = 0.0;
    let mut pixGUID = PKPixelFormatGUID::default();
    let mut tcParamAlpha = tagCWMTranscodingParam::default();
    let mut offPos: usize = 0;
    let fPlanarAlpha: i32;
    let mut PI = tagPKPixelInfo::default();

    let Some(get_pixel_format) = (*pID).GetPixelFormat else {
        return WMP_errInvalidParameter;
    };
    let Some(set_pixel_format) = (*pIE).SetPixelFormat else {
        return WMP_errInvalidParameter;
    };
    let Some(set_size) = (*pIE).SetSize else {
        return WMP_errInvalidParameter;
    };
    let Some(get_resolution) = (*pID).GetResolution else {
        return WMP_errInvalidParameter;
    };
    let Some(set_resolution) = (*pIE).SetResolution else {
        return WMP_errInvalidParameter;
    };
    let Some(get_raw_stream) = (*pID).GetRawStream else {
        return WMP_errInvalidParameter;
    };
    let Some(p_ws_enc) = (*pIE).pStream else {
        return WMP_errInvalidParameter;
    };
    let pWSEnc = p_ws_enc.as_ptr();
    let Some(enc_get_pos) = (*pWSEnc).GetPos else {
        return WMP_errInvalidParameter;
    };

    let mut err = get_pixel_format(pID, Some(&mut pixGUID));
    if err != WMP_errSuccess {
        return err;
    }
    err = set_pixel_format(pIE, pixGUID);
    if err != WMP_errSuccess {
        return err;
    }

    err = set_size(pIE, (*pParam).cWidth as i32, (*pParam).cHeight as i32);
    if err != WMP_errSuccess {
        return err;
    }

    err = get_resolution(pID, Some(&mut fResX), Some(&mut fResY));
    if err != WMP_errSuccess {
        return err;
    }
    err = set_resolution(pIE, fResX, fResY);
    if err != WMP_errSuccess {
        return err;
    }

    PI.pGUIDPixFmt = Some((*pIE).guidPixFormat);
    err = pixel_format_lookup(&mut PI, LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        return err;
    }
    let Some(alpha_mode) = AlphaMode::from_u8((*pParam).uAlphaMode) else {
        return WMP_errAlphaModeCannotBeTranscoded;
    };
    (*pIE).WMP.bHasAlpha = ((PI.grBit & PixelFormatFlags::HAS_ALPHA) != PixelFormatFlags::NONE)
        && alpha_mode == AlphaMode::Planar;
    debug_assert!(!(*pIE).WMP.bHasAlpha || alpha_mode == AlphaMode::Planar);

    PI.pGUIDPixFmt = Some(pixGUID);
    err = pixel_format_lookup(&mut PI, LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        return err;
    }
    if (PI.grBit & PixelFormatFlags::HAS_ALPHA) == PixelFormatFlags::NONE && alpha_mode.is_any() {
        return WMP_errAlphaModeCannotBeTranscoded;
    }
    if (PI.grBit & PixelFormatFlags::HAS_ALPHA) != PixelFormatFlags::NONE
        && alpha_mode == AlphaMode::Planar
        && !(*pID).WMP.bHasAlpha
    {
        return WMP_errAlphaModeCannotBeTranscoded;
    }
    if (PI.grBit & PixelFormatFlags::HAS_ALPHA) != PixelFormatFlags::NONE
        && alpha_mode == AlphaMode::Only
        && (*pID).WMP.bHasAlpha
    {
        return WMP_errAlphaModeCannotBeTranscoded;
    }

    fPlanarAlpha = ((*pIE).WMP.bHasAlpha && alpha_mode == AlphaMode::Planar) as i32;

    err = write_container_pre(pIE);
    if err != WMP_errSuccess {
        return err;
    }

    if fPlanarAlpha != FALSE {
        tcParamAlpha = (*pParam).clone();
    }

    let mut p_ws_dec_raw: *mut WMPStream = std::ptr::null_mut();
    err = get_raw_stream(pID, Some(&mut p_ws_dec_raw));
    if err != WMP_errSuccess {
        return err;
    }
    let Some(p_ws_dec) = NonNull::new(p_ws_dec_raw) else {
        return WMP_errInvalidParameter;
    };
    let pWSDec = p_ws_dec.as_ptr();
    let Some(dec_set_pos) = (*pWSDec).SetPos else {
        return WMP_errInvalidParameter;
    };

    if wm_photo_transcode(pWSDec, pWSEnc, pParam) != ICERR_OK {
        return WMP_errFail;
    }
    err = enc_get_pos(&mut *pWSEnc, &mut offPos);
    if err != WMP_errSuccess {
        return err;
    }
    (*pIE).WMP.nCbImage = offPos as i64 - (*pIE).WMP.nOffImage;

    if fPlanarAlpha != FALSE {
        (*pIE).WMP.nOffAlpha = offPos as _;

        debug_assert!((*pID).WMP.wmiDEMisc.uAlphaOffset > 0);
        err = dec_set_pos(&mut *pWSDec, (*pID).WMP.wmiDEMisc.uAlphaOffset as usize);
        if err != WMP_errSuccess {
            return err;
        }

        if wm_photo_transcode(pWSDec, pWSEnc, std::ptr::addr_of_mut!(tcParamAlpha)) != ICERR_OK {
            return WMP_errFail;
        }
        err = enc_get_pos(&mut *pWSEnc, &mut offPos);
        if err != WMP_errSuccess {
            return err;
        }
        (*pIE).WMP.nCbAlpha = offPos as i64 - (*pIE).WMP.nOffAlpha;
    }

    write_container_post(pIE)
}

/// Original function: `PKImageEncode_CreateNewFrame_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1438`.
pub unsafe fn pk_image_encode_create_new_frame_wmp(_pIE: *mut tagPKImageEncode) -> i32 {
    let err;

    err = WMP_errNotYetImplemented;

    err
}

/// Original function: `PKImageEncode_Release_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1455`.
pub unsafe fn pk_image_encode_release_wmp(ppIE: &mut *mut tagPKImageEncode) -> i32 {
    let Some(p_ie) = NonNull::new(*ppIE) else {
        return WMP_errSuccess;
    };
    let pIE = p_ie.as_ptr();
    if let Some(stream) = (*pIE).pStream {
        let Some(close) = (*stream.as_ptr()).Close else {
            return WMP_errInvalidParameter;
        };
        let mut p_stream = stream.as_ptr();
        close(&mut p_stream);
        (*pIE).pStream = NonNull::new(p_stream);
    }

    let image_encode = &mut *pIE;
    for (byte_count, owner) in [
        (
            &mut image_encode.cbColorContext,
            &mut image_encode.colorContextMemory,
        ),
        (
            &mut image_encode.cbXMPMetadataByteCount,
            &mut image_encode.xmpMetadataMemory,
        ),
        (
            &mut image_encode.cbEXIFMetadataByteCount,
            &mut image_encode.exifMetadataMemory,
        ),
        (
            &mut image_encode.cbGPSInfoMetadataByteCount,
            &mut image_encode.gpsInfoMetadataMemory,
        ),
        (
            &mut image_encode.cbIPTCNAAMetadataByteCount,
            &mut image_encode.iptcNAAMetadataMemory,
        ),
        (
            &mut image_encode.cbPhotoshopMetadataByteCount,
            &mut image_encode.photoshopMetadataMemory,
        ),
    ] {
        *owner = None;
        *byte_count = 0;
    }

    let desc_metadata = &mut (*pIE).sDescMetadata;
    free_desc_metadata(&mut desc_metadata.pvarImageDescription);
    free_desc_metadata(&mut desc_metadata.pvarCameraMake);
    free_desc_metadata(&mut desc_metadata.pvarCameraModel);
    free_desc_metadata(&mut desc_metadata.pvarSoftware);
    free_desc_metadata(&mut desc_metadata.pvarDateTime);
    free_desc_metadata(&mut desc_metadata.pvarArtist);
    free_desc_metadata(&mut desc_metadata.pvarCopyright);
    free_desc_metadata(&mut desc_metadata.pvarRatingStars);
    free_desc_metadata(&mut desc_metadata.pvarRatingValue);
    free_desc_metadata(&mut desc_metadata.pvarCaption);
    free_desc_metadata(&mut desc_metadata.pvarDocumentName);
    free_desc_metadata(&mut desc_metadata.pvarPageName);
    free_desc_metadata(&mut desc_metadata.pvarPageNumber);
    free_desc_metadata(&mut desc_metadata.pvarHostComputer);

    let image_encode = std::mem::take(ppIE);
    if !image_encode.is_null() {
        drop(Box::from_raw(image_encode));
    }
    WMP_errSuccess
}

/// Original function: `PKImageEncode_Create_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1499`.
pub unsafe fn pk_image_encode_create_wmp(ppIE: &mut *mut tagPKImageEncode) -> i32 {
    *ppIE = std::ptr::null_mut();
    let err = pk_image_encode_create(ppIE);
    if err != WMP_errSuccess {
        return err;
    }

    let Some(p_ie) = NonNull::new(*ppIE) else {
        return WMP_errOutOfMemory;
    };
    let pIE = p_ie.as_ptr();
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
    (*pIE).bWMP = true;

    err
}

/// Original function: `ParsePFDEntry` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1531`.
pub unsafe fn parse_pfd_entry(
    pID: *mut tagPKImageDecode,
    uTag: u16,
    uType: u16,
    uCount: u32,
    uValue: u32,
) -> i32 {
    let err = WMP_errSuccess;
    let mut err_tmp: i32;
    let mut pi = tagPKPixelInfo::default();
    let id = &mut *pID;
    let Some(p_ws) = id.pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };

    match uTag {
        WMP_tagPixelFormat => {
            let Some(read) = (*p_ws).Read else {
                return WMP_errInvalidParameter;
            };
            let guid = &mut id.guidPixFormat;
            err_tmp = get_u_long(&mut *p_ws, uValue as usize, Some(&mut guid.data1));
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }
            err_tmp = get_u_short(&mut *p_ws, uValue as usize + 4, Some(&mut guid.data2));
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }
            err_tmp = get_u_short(&mut *p_ws, uValue as usize + 6, Some(&mut guid.data3));
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }
            err_tmp = read(&mut *p_ws, &mut guid.data4);
            if err_tmp != WMP_errSuccess {
                return err_tmp;
            }

            pi.pGUIDPixFmt = Some(id.guidPixFormat);
            pixel_format_lookup(&mut pi, LOOKUP_FORWARD);

            id.WMP.bHasAlpha = (pi.grBit & PixelFormatFlags::HAS_ALPHA) != PixelFormatFlags::NONE;
            id.WMP.wmiI.cBitsPerUnit = pi.cbitUnit as usize;
            id.WMP.wmiI.bRGB =
                ((pi.grBit & PixelFormatFlags::BGR) == PixelFormatFlags::NONE) as i32;
        }
        WMP_tagTransformation => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            let o_orientation = match uValue {
                0 => Orientation::None,
                1 => Orientation::FlipV,
                2 => Orientation::FlipH,
                3 => Orientation::FlipVH,
                4 => Orientation::RotateCw,
                5 => Orientation::RotateCwFlipV,
                6 => Orientation::RotateCwFlipH,
                7 => Orientation::RotateCwFlipVH,
                _ => return WMP_errUnsupportedFormat,
            };
            id.WMP.fOrientationFromContainer = true;
            id.WMP.oOrientationFromContainer = o_orientation;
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
            id.WMP.wmiDEMisc.uImageOffset = uValue;
        }
        WMP_tagImageByteCount => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            id.WMP.wmiDEMisc.uImageByteCount = uValue;
        }
        WMP_tagAlphaOffset => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            id.WMP.wmiDEMisc.uAlphaOffset = uValue;
        }
        WMP_tagAlphaByteCount => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            id.WMP.wmiDEMisc.uAlphaByteCount = uValue;
        }
        WMP_tagWidthResolution => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            id.fResX = f32::from_bits(uValue);
        }
        WMP_tagHeightResolution => {
            if uCount != 1 {
                return WMP_errUnsupportedFormat;
            }
            id.fResY = f32::from_bits(uValue);
        }
        WMP_tagIccProfile => {
            id.WMP.wmiDEMisc.uColorProfileByteCount = uCount;
            id.WMP.wmiDEMisc.uColorProfileOffset = uValue;
        }
        WMP_tagXMPMetadata => {
            id.WMP.wmiDEMisc.uXMPMetadataByteCount = uCount;
            id.WMP.wmiDEMisc.uXMPMetadataOffset = uValue;
        }
        WMP_tagEXIFMetadata => {
            id.WMP.wmiDEMisc.uEXIFMetadataOffset = uValue;
            err_tmp = stream_calc_ifd_size(
                p_ws,
                uValue,
                Some(&mut id.WMP.wmiDEMisc.uEXIFMetadataByteCount),
            );
            let _ = err_tmp;
        }
        WMP_tagGPSInfoMetadata => {
            id.WMP.wmiDEMisc.uGPSInfoMetadataOffset = uValue;
            err_tmp = stream_calc_ifd_size(
                p_ws,
                uValue,
                Some(&mut id.WMP.wmiDEMisc.uGPSInfoMetadataByteCount),
            );
            let _ = err_tmp;
        }
        WMP_tagIPTCNAAMetadata => {
            id.WMP.wmiDEMisc.uIPTCNAAMetadataByteCount = uCount;
            id.WMP.wmiDEMisc.uIPTCNAAMetadataOffset = uValue;
        }
        WMP_tagPhotoshopMetadata => {
            id.WMP.wmiDEMisc.uPhotoshopMetadataByteCount = uCount;
            id.WMP.wmiDEMisc.uPhotoshopMetadataOffset = uValue;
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
                &mut id.WMP.sDescMetadata.pvarImageDescription,
            );
            let _ = err_tmp;
            debug_assert_eq!(
                id.WMP.sDescMetadata.pvarImageDescription.vt,
                DpkVarType::LpStr
            );
        }
        WMP_tagCameraMake => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarCameraMake,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarCameraMake.vt, DpkVarType::LpStr);
        }
        WMP_tagCameraModel => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarCameraModel,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarCameraModel.vt, DpkVarType::LpStr);
        }
        WMP_tagSoftware => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarSoftware,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarSoftware.vt, DpkVarType::LpStr);
        }
        WMP_tagDateTime => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarDateTime,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarDateTime.vt, DpkVarType::LpStr);
        }
        WMP_tagArtist => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarArtist,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarArtist.vt, DpkVarType::LpStr);
        }
        WMP_tagCopyright => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarCopyright,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarCopyright.vt, DpkVarType::LpStr);
        }
        WMP_tagRatingStars => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarRatingStars,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarRatingStars.vt, DpkVarType::Ui2);
        }
        WMP_tagRatingValue => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarRatingValue,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarRatingValue.vt, DpkVarType::Ui2);
        }
        WMP_tagCaption => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarCaption,
            );
            let _ = err_tmp;
            let caption = &mut id.WMP.sDescMetadata.pvarCaption;
            debug_assert_eq!(caption.vt, DpkVarType::ByRefUi1);
            let DpkPropVariantValue::Bytes(bytes) = &caption.value else {
                return WMP_errInvalidParameter;
            };
            if bytes.len() < uCount as usize || uCount as usize % std::mem::size_of::<u16>() != 0 {
                return WMP_errInvalidParameter;
            }
            let cch = uCount as usize / std::mem::size_of::<u16>();
            let mut wide = Vec::new();
            if wide.try_reserve_exact(cch + 1).is_err() {
                return WMP_errOutOfMemory;
            }
            for bytes in bytes[..uCount as usize].chunks_exact(std::mem::size_of::<u16>()) {
                wide.push(u16::from_ne_bytes([bytes[0], bytes[1]]));
            }
            debug_assert_eq!(wide[cch - 1], 0);
            wide.push(0);
            caption.vt = DpkVarType::LpWStr;
            caption.value = DpkPropVariantValue::Wide(wide);
        }
        WMP_tagDocumentName => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarDocumentName,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarDocumentName.vt, DpkVarType::LpStr);
        }
        WMP_tagPageName => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarPageName,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarPageName.vt, DpkVarType::LpStr);
        }
        WMP_tagPageNumber => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarPageNumber,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarPageNumber.vt, DpkVarType::Ui4);
        }
        WMP_tagHostComputer => {
            err_tmp = read_propvar(
                p_ws,
                uType,
                uCount,
                uValue,
                &mut id.WMP.sDescMetadata.pvarHostComputer,
            );
            let _ = err_tmp;
            debug_assert_eq!(id.WMP.sDescMetadata.pvarHostComputer.vt, DpkVarType::LpStr);
        }
        _ => {}
    }

    err
}

/// Original function: `ParsePFD` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1760`.
pub unsafe fn parse_pfd(pID: *mut tagPKImageDecode, mut offPos: usize, cEntry: u16) -> i32 {
    let err = WMP_errSuccess;
    let id = &mut *pID;
    let Some(p_ws) = id.pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };

    for _ in 0..cEntry {
        let mut u_tag: u16 = 0;
        let mut u_type: u16 = 0;
        let mut u_count: u32 = 0;
        let mut u_value: u32 = 0;

        let mut e = get_u_short(&mut *p_ws, offPos, Some(&mut u_tag));
        if e != WMP_errSuccess {
            return e;
        }
        let Some(next_off) = offPos.checked_add(2) else {
            return WMP_errBufferOverflow;
        };
        offPos = next_off;
        e = get_u_short(&mut *p_ws, offPos, Some(&mut u_type));
        if e != WMP_errSuccess {
            return e;
        }
        let Some(next_off) = offPos.checked_add(2) else {
            return WMP_errBufferOverflow;
        };
        offPos = next_off;
        e = get_u_long(&mut *p_ws, offPos, Some(&mut u_count));
        if e != WMP_errSuccess {
            return e;
        }
        let Some(next_off) = offPos.checked_add(4) else {
            return WMP_errBufferOverflow;
        };
        offPos = next_off;
        e = get_u_long(&mut *p_ws, offPos, Some(&mut u_value));
        if e != WMP_errSuccess {
            return e;
        }
        let Some(next_off) = offPos.checked_add(4) else {
            return WMP_errBufferOverflow;
        };
        offPos = next_off;

        e = parse_pfd_entry(pID, u_tag, u_type, u_count, u_value);
        if e != WMP_errSuccess {
            return e;
        }
    }

    id.WMP.bHasAlpha = id.WMP.bHasAlpha
        && id.WMP.wmiDEMisc.uAlphaOffset != 0
        && id.WMP.wmiDEMisc.uAlphaByteCount != 0;

    err
}

/// Original function: `ReadContainer` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1790`.
pub unsafe fn read_container(pID: *mut tagPKImageDecode) -> i32 {
    let mut err: i32;

    let Some(p_ws) = (*pID).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let Some(get_pos) = (*p_ws).GetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(read) = (*p_ws).Read else {
        return WMP_errInvalidParameter;
    };
    let Some(set_pos) = (*p_ws).SetPos else {
        return WMP_errInvalidParameter;
    };
    let mut off_pos: usize = 0;

    let mut sz_sig = [0_u8; 2];
    let mut u_wmp_id: u16 = 0;
    let mut off_pfd: u32 = 0;
    let mut c_pfd_entry: u16 = 0;
    let b_version: u8;

    err = get_pos(&mut *p_ws, &mut off_pos);
    if err != WMP_errSuccess {
        return err;
    }
    if off_pos != 0 {
        return WMP_errUnsupportedFormat;
    }

    err = read(&mut *p_ws, &mut sz_sig);
    if err != WMP_errSuccess {
        return err;
    }
    off_pos += 2;
    if sz_sig[0] != b'I' || sz_sig[1] != b'I' {
        return WMP_errUnsupportedFormat;
    }

    err = get_u_short(&mut *p_ws, off_pos, Some(&mut u_wmp_id));
    if err != WMP_errSuccess {
        return err;
    }
    off_pos += 2;
    if WMP_valWMPhotoID != (0x00ff & u_wmp_id) {
        return WMP_errUnsupportedFormat;
    }

    b_version = ((0xff00 & u_wmp_id) >> 8) as u8;
    if b_version != 0 && b_version != 1 {
        return WMP_errUnsupportedFormat;
    }

    err = get_u_long(&mut *p_ws, off_pos, Some(&mut off_pfd));
    if err != WMP_errSuccess {
        return err;
    }

    off_pos = off_pfd as usize;
    err = get_u_short(&mut *p_ws, off_pos, Some(&mut c_pfd_entry));
    if err != WMP_errSuccess {
        return err;
    }
    off_pos += 2;
    if c_pfd_entry == 0 || c_pfd_entry == u16::MAX {
        return WMP_errUnsupportedFormat;
    }
    err = parse_pfd(pID, off_pos, c_pfd_entry);
    if err != WMP_errSuccess {
        return err;
    }

    err = set_pos(&mut *p_ws, (*pID).WMP.wmiDEMisc.uImageOffset as usize);
    if err != WMP_errSuccess {
        return err;
    }

    err
}

/// Original function: `PKImageDecode_Initialize_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1838`.
pub unsafe fn pk_image_decode_initialize_wmp(
    pID: *mut tagPKImageDecode,
    pWS: *mut WMPStream,
) -> i32 {
    let mut err = pk_image_decode_initialize(pID, pWS);
    if err != WMP_errSuccess {
        return err;
    }

    err = read_container(pID);
    if err != WMP_errSuccess {
        return err;
    }

    (*pID).WMP.wmiSCP.pWStream = NonNull::new(pWS);
    (*pID).WMP.DecoderCurrMBRow = 0;
    (*pID).WMP.cLinesDecoded = 0;
    (*pID).WMP.cLinesCropped = 0;
    (*pID).WMP.fFirstNonZeroDecode = false;

    if image_str_dec_get_info(
        std::ptr::addr_of_mut!((*pID).WMP.wmiI),
        std::ptr::addr_of_mut!((*pID).WMP.wmiSCP),
    ) != ICERR_OK
    {
        return WMP_errFail;
    }
    debug_assert!(ColorFormat::YOnly <= (*pID).WMP.wmiSCP.cfColorFormat);
    debug_assert!((*pID).WMP.wmiSCP.cfColorFormat < ColorFormat::Max);
    debug_assert!(
        (*pID).WMP.wmiSCP.bdBitDepth == BitDepthLayout::Short
            || (*pID).WMP.wmiSCP.bdBitDepth == BitDepthLayout::Long
    );

    if (*pID).WMP.fOrientationFromContainer {
        (*pID).WMP.wmiI.oOrientation = (*pID).WMP.oOrientationFromContainer;
    } else {
        (*pID).WMP.wmiI.oOrientation = Orientation::None;
    }

    let p_ii = std::ptr::addr_of_mut!((*pID).WMP.wmiI);
    (*pID).uWidth = (*p_ii).cWidth as u32;
    (*pID).uHeight = (*p_ii).cHeight as u32;

    err
}

/// Original function: `PKImageDecode_GetSize_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1885`.
pub unsafe fn pk_image_decode_get_size_wmp(
    pID: *mut tagPKImageDecode,
    piWidth: Option<&mut i32>,
    piHeight: Option<&mut i32>,
) -> i32 {
    let Some(width) = piWidth else {
        return WMP_errInvalidParameter;
    };
    let Some(height) = piHeight else {
        return WMP_errInvalidParameter;
    };
    if (*pID).WMP.wmiI.oOrientation >= Orientation::RotateCw {
        *width = (*pID).uHeight as i32;
        *height = (*pID).uWidth as i32;
    } else {
        *width = (*pID).uWidth as i32;
        *height = (*pID).uHeight as i32;
    }
    WMP_errSuccess
}

/// Original function: `PKImageDecode_GetRawStream_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1904`.
pub unsafe fn pk_image_decode_get_raw_stream_wmp(
    pID: *mut tagPKImageDecode,
    ppWS: Option<&mut *mut WMPStream>,
) -> i32 {
    let err;
    let Some(out) = ppWS else {
        return WMP_errInvalidParameter;
    };
    *out = std::ptr::null_mut();
    let Some(pWS) = (*pID).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let Some(set_pos) = (*pWS).SetPos else {
        return WMP_errInvalidParameter;
    };
    err = set_pos(&mut *pWS, (*pID).WMP.wmiDEMisc.uImageOffset as usize);
    if err != WMP_errSuccess {
        return err;
    }
    *out = pWS;

    err
}

/// Original function: `PKImageDecode_Copy_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:1919`.
pub unsafe fn pk_image_decode_copy_wmp(
    pID: *mut tagPKImageDecode,
    pRect: Option<&tagPKRect>,
    pb: &mut [u8],
    cbStride: u32,
) -> i32 {
    let mut err = WMP_errSuccess;
    let mut c_thumbnail_scale: u32;
    let _lines_per_mb_row: u32;
    let mut wmi_bi = tagCWMImageBufferInfo::default();
    let Some(p_ws) = (*pID).pStream.map(NonNull::as_ptr) else {
        return WMP_errInvalidParameter;
    };
    let temp_alpha_mode: u8;
    let Some(set_pos) = (*p_ws).SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(rect) = pRect else {
        return WMP_errInvalidParameter;
    };

    wmi_bi.pv = NonNull::new(pb.as_mut_ptr());
    wmi_bi.cLine = rect.Height as usize;
    wmi_bi.cbStride = cbStride as usize;

    if rect.X != 0 {
        return WMP_errInvalidParameter;
    }
    if rect.Y != 0 {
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

    if 0 == ((pb.as_ptr() as usize) % 128)
        && 0 == (rect.Height % 16)
        && 0 == (rect.Width % 16)
        && 0 == (cbStride % 128)
    {
        (*pID).WMP.wmiI.fPaddedUserBuffer = TRUE;
    }

    if !(*pID).WMP.bHasAlpha
        || AlphaMode::from_u8((*pID).WMP.wmiSCP.uAlphaMode) != Some(AlphaMode::Interleaved)
    {
        if (*pID).WMP.bHasAlpha {
            temp_alpha_mode = (*pID).WMP.wmiSCP.uAlphaMode;
            (*pID).WMP.wmiSCP.uAlphaMode = AlphaMode::None as u8;
        } else {
            temp_alpha_mode = AlphaMode::None as u8;
        }
        (*pID).WMP.wmiSCP.fMeasurePerf = TRUE;

        let mut ctx_sc = None;
        if image_str_dec_init(
            std::ptr::addr_of_mut!((*pID).WMP.wmiI),
            std::ptr::addr_of_mut!((*pID).WMP.wmiSCP),
            &mut ctx_sc,
        ) != ICERR_OK
        {
            return WMP_errFail;
        }
        let Some(ctx_sc) = ctx_sc else {
            return WMP_errFail;
        };
        (*pID).WMP.ctxSC = Some(ctx_sc);
        let Some(ctx_sc) = (*pID).WMP.ctxSC.as_mut() else {
            return WMP_errFail;
        };
        if image_str_dec_decode(ctx_sc.as_mut(), std::ptr::addr_of!(wmi_bi)) != ICERR_OK {
            return WMP_errFail;
        }
        let Some(ctx_sc) = (*pID).WMP.ctxSC.take() else {
            return WMP_errFail;
        };
        if image_str_dec_term(ctx_sc) != ICERR_OK {
            return WMP_errFail;
        }

        if (*pID).WMP.bHasAlpha {
            (*pID).WMP.wmiSCP.uAlphaMode = temp_alpha_mode;
        }
    }

    if (*pID).WMP.bHasAlpha
        && AlphaMode::from_u8((*pID).WMP.wmiSCP.uAlphaMode) != Some(AlphaMode::None)
    {
        (*pID).WMP.wmiI_Alpha = (*pID).WMP.wmiI;
        (*pID).WMP.wmiSCP_Alpha = (*pID).WMP.wmiSCP;

        (*pID).WMP.wmiI_Alpha.cfColorFormat = ColorFormat::YOnly;

        match (*pID).WMP.wmiI.bdBitDepth {
            BitDepth::Eight => {
                (*pID).WMP.wmiI_Alpha.cLeadingPadding += ((*pID).WMP.wmiI.cBitsPerUnit >> 3) - 1;
            }
            BitDepth::Sixteen | BitDepth::SixteenS | BitDepth::SixteenF => {
                (*pID).WMP.wmiI_Alpha.cLeadingPadding +=
                    ((*pID).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<u16>() - 1;
            }
            BitDepth::ThirtyTwo | BitDepth::ThirtyTwoS | BitDepth::ThirtyTwoF => {
                (*pID).WMP.wmiI_Alpha.cLeadingPadding +=
                    ((*pID).WMP.wmiI.cBitsPerUnit >> 3) / std::mem::size_of::<f32>() - 1;
            }
            BitDepth::Five | BitDepth::Ten | BitDepth::FiveSixFive => {}
            _ => {}
        }

        (*pID).WMP.wmiSCP_Alpha.fMeasurePerf = TRUE;
        err = set_pos(&mut *p_ws, (*pID).WMP.wmiDEMisc.uAlphaOffset as usize);
        if err != WMP_errSuccess {
            return err;
        }

        let mut ctx_sc_alpha = None;
        if image_str_dec_init(
            std::ptr::addr_of_mut!((*pID).WMP.wmiI_Alpha),
            std::ptr::addr_of_mut!((*pID).WMP.wmiSCP_Alpha),
            &mut ctx_sc_alpha,
        ) != ICERR_OK
        {
            return WMP_errFail;
        }
        let Some(ctx_sc_alpha) = ctx_sc_alpha else {
            return WMP_errFail;
        };
        (*pID).WMP.ctxSC_Alpha = Some(ctx_sc_alpha);
        let Some(ctx_sc_alpha) = (*pID).WMP.ctxSC_Alpha.as_mut() else {
            return WMP_errFail;
        };
        if image_str_dec_decode(ctx_sc_alpha.as_mut(), std::ptr::addr_of!(wmi_bi)) != ICERR_OK {
            return WMP_errFail;
        }
        let Some(ctx_sc_alpha) = (*pID).WMP.ctxSC_Alpha.take() else {
            return WMP_errFail;
        };
        if image_str_dec_term(ctx_sc_alpha) != ICERR_OK {
            return WMP_errFail;
        }
    }

    (*pID).idxCurrentLine = (*pID).idxCurrentLine.wrapping_add(rect.Height as u32);

    err
}

/// Original function: `PKImageDecode_GetMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2153`.
pub unsafe fn pk_image_decode_get_metadata_wmp(
    pID: *mut tagPKImageDecode,
    uOffset: u32,
    uByteCount: u32,
    pbGot: Option<&mut [u8]>,
    pcbGot: Option<&mut u32>,
) -> i32 {
    let mut err = WMP_errSuccess;
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };
    let Some(got_count) = pcbGot else {
        return WMP_errInvalidParameter;
    };

    if let Some(got) = pbGot.filter(|_| uOffset != 0) {
        let Some(pWS) = image_decode.pStream.map(NonNull::as_ptr) else {
            return WMP_errInvalidParameter;
        };
        let mut iCurrPos = 0usize;
        let Some(get_pos) = (*pWS).GetPos else {
            return WMP_errInvalidParameter;
        };
        let Some(set_pos) = (*pWS).SetPos else {
            return WMP_errInvalidParameter;
        };
        let Some(read) = (*pWS).Read else {
            return WMP_errInvalidParameter;
        };

        if *got_count < uByteCount || got.len() < uByteCount as usize {
            err = WMP_errBufferOverflow;
        } else {
            err = get_pos(&mut *pWS, &mut iCurrPos);
            if err == WMP_errSuccess {
                err = set_pos(&mut *pWS, uOffset as usize);
            }
            if err == WMP_errSuccess {
                err = read(&mut *pWS, &mut got[..uByteCount as usize]);
            }
            if err == WMP_errSuccess {
                err = set_pos(&mut *pWS, iCurrPos);
            }
        }
    }

    if err < 0 {
        *got_count = 0;
    } else {
        *got_count = uByteCount;
    }

    err
}

/// Original function: `PKImageDecode_GetColorContext_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2180`.
pub unsafe fn pk_image_decode_get_color_context_wmp(
    pID: *mut tagPKImageDecode,
    pbColorContext: Option<&mut [u8]>,
    pcbColorContext: Option<&mut u32>,
) -> i32 {
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };

    pk_image_decode_get_metadata_wmp(
        pID,
        image_decode.WMP.wmiDEMisc.uColorProfileOffset,
        image_decode.WMP.wmiDEMisc.uColorProfileByteCount,
        pbColorContext,
        pcbColorContext,
    )
}

/// Original function: `PKImageDecode_GetXMPMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2187`.
pub unsafe fn pk_image_decode_get_xmpmetadata_wmp(
    pID: *mut tagPKImageDecode,
    pbXMPMetadata: Option<&mut [u8]>,
    pcbXMPMetadata: Option<&mut u32>,
) -> i32 {
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };

    pk_image_decode_get_metadata_wmp(
        pID,
        image_decode.WMP.wmiDEMisc.uXMPMetadataOffset,
        image_decode.WMP.wmiDEMisc.uXMPMetadataByteCount,
        pbXMPMetadata,
        pcbXMPMetadata,
    )
}

/// Original function: `PKImageDecode_GetEXIFMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2194`.
pub unsafe fn pk_image_decode_get_exifmetadata_wmp(
    pID: *mut tagPKImageDecode,
    pbEXIFMetadata: Option<&mut [u8]>,
    pcbEXIFMetadata: Option<&mut u32>,
) -> i32 {
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };

    pk_image_decode_get_metadata_wmp(
        pID,
        image_decode.WMP.wmiDEMisc.uEXIFMetadataOffset,
        image_decode.WMP.wmiDEMisc.uEXIFMetadataByteCount,
        pbEXIFMetadata,
        pcbEXIFMetadata,
    )
}

/// Original function: `PKImageDecode_GetGPSInfoMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2201`.
pub unsafe fn pk_image_decode_get_gpsinfo_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pbGPSInfoMetadata: Option<&mut [u8]>,
    pcbGPSInfoMetadata: Option<&mut u32>,
) -> i32 {
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };

    pk_image_decode_get_metadata_wmp(
        pID,
        image_decode.WMP.wmiDEMisc.uGPSInfoMetadataOffset,
        image_decode.WMP.wmiDEMisc.uGPSInfoMetadataByteCount,
        pbGPSInfoMetadata,
        pcbGPSInfoMetadata,
    )
}

/// Original function: `PKImageDecode_GetIPTCNAAMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2208`.
pub unsafe fn pk_image_decode_get_iptcna_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pbIPTCNAAMetadata: Option<&mut [u8]>,
    pcbIPTCNAAMetadata: Option<&mut u32>,
) -> i32 {
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };

    pk_image_decode_get_metadata_wmp(
        pID,
        image_decode.WMP.wmiDEMisc.uIPTCNAAMetadataOffset,
        image_decode.WMP.wmiDEMisc.uIPTCNAAMetadataByteCount,
        pbIPTCNAAMetadata,
        pcbIPTCNAAMetadata,
    )
}

/// Original function: `PKImageDecode_GetPhotoshopMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2215`.
pub unsafe fn pk_image_decode_get_photoshop_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pbPhotoshopMetadata: Option<&mut [u8]>,
    pcbPhotoshopMetadata: Option<&mut u32>,
) -> i32 {
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };

    pk_image_decode_get_metadata_wmp(
        pID,
        image_decode.WMP.wmiDEMisc.uPhotoshopMetadataOffset,
        image_decode.WMP.wmiDEMisc.uPhotoshopMetadataByteCount,
        pbPhotoshopMetadata,
        pcbPhotoshopMetadata,
    )
}

/// Original function: `PKImageDecode_GetDescriptiveMetadata_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2222`.
pub unsafe fn pk_image_decode_get_descriptive_metadata_wmp(
    pID: *mut tagPKImageDecode,
    pDescMetadata: Option<&mut DESCRIPTIVEMETADATA>,
) -> i32 {
    let err = WMP_errSuccess;
    let Some(image_decode) = pID.as_ref() else {
        return WMP_errInvalidParameter;
    };
    let Some(desc_metadata) = pDescMetadata else {
        return WMP_errInvalidParameter;
    };

    *desc_metadata = image_decode.WMP.sDescMetadata.clone();
    err
}

/// Original function: `PKImageDecode_Release_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2230`.
pub unsafe fn pk_image_decode_release_wmp(ppID: &mut *mut tagPKImageDecode) -> i32 {
    let Some(p_id) = NonNull::new(*ppID) else {
        return WMP_errSuccess;
    };
    let pID = p_id.as_ptr();

    let desc_metadata = &mut (*pID).WMP.sDescMetadata;
    free_desc_metadata(&mut desc_metadata.pvarImageDescription);
    free_desc_metadata(&mut desc_metadata.pvarCameraMake);
    free_desc_metadata(&mut desc_metadata.pvarCameraModel);
    free_desc_metadata(&mut desc_metadata.pvarSoftware);
    free_desc_metadata(&mut desc_metadata.pvarDateTime);
    free_desc_metadata(&mut desc_metadata.pvarArtist);
    free_desc_metadata(&mut desc_metadata.pvarCopyright);
    free_desc_metadata(&mut desc_metadata.pvarRatingStars);
    free_desc_metadata(&mut desc_metadata.pvarRatingValue);
    free_desc_metadata(&mut desc_metadata.pvarCaption);
    free_desc_metadata(&mut desc_metadata.pvarDocumentName);
    free_desc_metadata(&mut desc_metadata.pvarPageName);
    free_desc_metadata(&mut desc_metadata.pvarPageNumber);
    free_desc_metadata(&mut desc_metadata.pvarHostComputer);

    let err = pk_image_decode_release(ppID);
    if err != WMP_errSuccess {
        return err;
    }

    WMP_errSuccess
}

/// Original function: `PKImageDecode_Create_WMP` at `original/jxrlib/jxrgluelib/JXRGlueJxr.c:2265`.
pub unsafe fn pk_image_decode_create_wmp(ppID: &mut *mut tagPKImageDecode) -> i32 {
    *ppID = std::ptr::null_mut();
    let err = pk_image_decode_create(ppID);
    if err != WMP_errSuccess {
        return err;
    }

    let Some(p_id) = NonNull::new(*ppID) else {
        return WMP_errOutOfMemory;
    };
    let pID = p_id.as_ptr();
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
    use crate::jxrgluelib::jxrmeta::{DpkPropVariantValue, DpkVarType};
    use crate::WMP_errSuccess;

    #[test]
    fn metadata_size_string_helpers_match_original_offset_thresholds() {
        let short_ascii = b"abc\0";
        let long_ascii = b"abcd\0";
        let short_wide: [u16; 2] = [0x41, 0];
        let long_wide: [u16; 3] = [0x41, 0x42, 0];
        let mut inactive = 7;
        let mut offset = 100;
        let mut count = 99;

        unsafe {
            calc_metadata_size_lpstr(
                &DPKPROPVARIANT {
                    vt: DpkVarType::LpStr,
                    value: DpkPropVariantValue::Bytes(short_ascii.to_vec()),
                },
                &mut inactive,
                &mut offset,
                Some(&mut count),
            );
            assert_eq!(inactive, 7);
            assert_eq!(offset, 100);
            assert_eq!(count, 4);

            calc_metadata_size_lpstr(
                &DPKPROPVARIANT {
                    vt: DpkVarType::LpStr,
                    value: DpkPropVariantValue::Bytes(long_ascii.to_vec()),
                },
                &mut inactive,
                &mut offset,
                None,
            );
            assert_eq!(offset, 105);

            calc_metadata_size_lpwstr(
                &DPKPROPVARIANT {
                    vt: DpkVarType::LpWStr,
                    value: DpkPropVariantValue::Wide(short_wide.to_vec()),
                },
                &mut inactive,
                &mut offset,
                Some(&mut count),
            );
            assert_eq!(offset, 105);
            assert_eq!(count, 4);

            calc_metadata_size_lpwstr(
                &DPKPROPVARIANT {
                    vt: DpkVarType::LpWStr,
                    value: DpkPropVariantValue::Wide(long_wide.to_vec()),
                },
                &mut inactive,
                &mut offset,
                Some(&mut count),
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
                &DPKPROPVARIANT {
                    vt: DpkVarType::Ui2,
                    value: DpkPropVariantValue::Ui2(5),
                },
                &mut inactive,
                &mut metadata_size,
            );
            calc_metadata_size_ui4(
                &DPKPROPVARIANT {
                    vt: DpkVarType::Ui4,
                    value: DpkPropVariantValue::Ui4(9),
                },
                &mut inactive,
                &mut metadata_size,
            );
            assert_eq!(inactive, 3);
            assert_eq!(metadata_size, 77);

            calc_metadata_size_lpstr(
                &DPKPROPVARIANT {
                    vt: DpkVarType::Empty,
                    value: DpkPropVariantValue::Empty,
                },
                &mut inactive,
                &mut metadata_size,
                None,
            );
            calc_metadata_size_lpwstr(
                &DPKPROPVARIANT {
                    vt: DpkVarType::Empty,
                    value: DpkPropVariantValue::Empty,
                },
                &mut inactive,
                &mut metadata_size,
                None,
            );
            calc_metadata_size_ui2(
                &DPKPROPVARIANT {
                    vt: DpkVarType::Empty,
                    value: DpkPropVariantValue::Empty,
                },
                &mut inactive,
                &mut metadata_size,
            );
            calc_metadata_size_ui4(
                &DPKPROPVARIANT {
                    vt: DpkVarType::Empty,
                    value: DpkPropVariantValue::Empty,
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
        let wide: [u16; 4] = [0x41, 0x42, 0x43, 0];
        let mut dst = DPKPROPVARIANT {
            vt: DpkVarType::Ui4,
            value: DpkPropVariantValue::Ui4(0xdeadbeef),
        };

        unsafe {
            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    &DPKPROPVARIANT {
                        vt: DpkVarType::LpStr,
                        value: DpkPropVariantValue::Bytes(ascii.to_vec()),
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DpkVarType::LpStr);
            let DpkPropVariantValue::Bytes(dst_bytes) = &dst.value else {
                panic!("missing copied byte metadata")
            };
            assert_eq!(dst_bytes, ascii);
            free_desc_metadata(&mut dst);
            assert_eq!(dst.value, DpkPropVariantValue::Empty);

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    &DPKPROPVARIANT {
                        vt: DpkVarType::LpWStr,
                        value: DpkPropVariantValue::Wide(wide.to_vec()),
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DpkVarType::LpWStr);
            let DpkPropVariantValue::Wide(dst_wide) = &dst.value else {
                panic!("missing copied wide metadata")
            };
            assert_eq!(dst_wide, &wide);
            free_desc_metadata(&mut dst);
            assert_eq!(dst.value, DpkPropVariantValue::Empty);

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    &DPKPROPVARIANT {
                        vt: DpkVarType::Ui2,
                        value: DpkPropVariantValue::Ui2(0x1234),
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DpkVarType::Ui2);
            assert_eq!(dst.value, DpkPropVariantValue::Ui2(0x1234));

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    &DPKPROPVARIANT {
                        vt: DpkVarType::Ui4,
                        value: DpkPropVariantValue::Ui4(0xabcdef01),
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DpkVarType::Ui4);
            assert_eq!(dst.value, DpkPropVariantValue::Ui4(0xabcdef01));

            assert_eq!(
                copy_desc_metadata(
                    &mut dst,
                    &DPKPROPVARIANT {
                        vt: DpkVarType::Empty,
                        value: DpkPropVariantValue::Empty,
                    },
                ),
                WMP_errSuccess
            );
            assert_eq!(dst.vt, DpkVarType::Empty);
            assert_eq!(dst.value, DpkPropVariantValue::Empty);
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
            pStream: None,
            fStreamOwner: false,
            offStart: 0,
            guidPixFormat: PKPixelFormatGUID {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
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
            decoder.WMP.wmiI.oOrientation = Orientation::FlipVH;
            assert_eq!(
                pk_image_decode_get_size_wmp(&mut decoder, Some(&mut width), Some(&mut height)),
                WMP_errSuccess
            );
            assert_eq!((width, height), (640, 480));

            decoder.WMP.wmiI.oOrientation = Orientation::RotateCw;
            assert_eq!(
                pk_image_decode_get_size_wmp(&mut decoder, Some(&mut width), Some(&mut height)),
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
            pStream: None,
            fStreamOwner: false,
            offStart: 0,
            guidPixFormat: PKPixelFormatGUID {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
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
                create_ws_memory(&mut stream, Some(&mut backing)),
                WMP_errSuccess
            );
            assert_eq!(set_pos_ws_memory(&mut *stream, 11), WMP_errSuccess);
            decoder.pStream = NonNull::new(stream);
            decoder.WMP.wmiDEMisc.uImageOffset = 5;

            assert_eq!(
                pk_image_decode_get_raw_stream_wmp(&mut decoder, Some(&mut raw_stream)),
                WMP_errSuccess
            );
            assert_eq!(raw_stream, stream);
            assert_eq!(get_pos_ws_memory(&mut *stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 5);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }
}
