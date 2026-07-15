// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::windowsmediaphoto::WMPStream;
use crate::{
    WMP_errBufferOverflow, WMP_errFail, WMP_errInvalidParameter, WMP_errNotYetImplemented,
    WMP_errOutOfMemory, WMP_errSuccess,
};
use std::ptr::NonNull;

pub const WMP_INTEL_ENDIAN: u8 = b'I';
pub const SIZEOF_IFD_ENTRY: u32 = 12;
pub const IFD_ENTRY_TYPE_SIZES: [u32; 13] = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8];

pub const WMP_tagEXIFMetadata: u16 = 0x8769;
pub const WMP_tagGPSInfoMetadata: u16 = 0x8825;
pub const WMP_tagInteroperabilityIFD: u16 = 0xa005;
pub const WMP_tagDocumentName: u16 = 0x010d;
pub const WMP_tagImageDescription: u16 = 0x010e;
pub const WMP_tagCameraMake: u16 = 0x010f;
pub const WMP_tagCameraModel: u16 = 0x0110;
pub const WMP_tagPageName: u16 = 0x011d;
pub const WMP_tagPageNumber: u16 = 0x0129;
pub const WMP_tagSoftware: u16 = 0x0131;
pub const WMP_tagDateTime: u16 = 0x0132;
pub const WMP_tagArtist: u16 = 0x013b;
pub const WMP_tagHostComputer: u16 = 0x013c;
pub const WMP_tagXMPMetadata: u16 = 0x02bc;
pub const WMP_tagRatingStars: u16 = 0x4746;
pub const WMP_tagRatingValue: u16 = 0x4749;
pub const WMP_tagCopyright: u16 = 0x8298;
pub const WMP_tagIPTCNAAMetadata: u16 = 0x83bb;
pub const WMP_tagPhotoshopMetadata: u16 = 0x8649;
pub const WMP_tagIccProfile: u16 = 0x8773;
pub const WMP_tagCaption: u16 = 0x9c9b;
pub const WMP_tagPixelFormat: u16 = 0xbc01;
pub const WMP_tagTransformation: u16 = 0xbc02;
pub const WMP_tagCompression: u16 = 0xbc03;
pub const WMP_tagImageType: u16 = 0xbc04;
pub const WMP_tagImageWidth: u16 = 0xbc80;
pub const WMP_tagImageHeight: u16 = 0xbc81;
pub const WMP_tagWidthResolution: u16 = 0xbc82;
pub const WMP_tagHeightResolution: u16 = 0xbc83;
pub const WMP_tagImageOffset: u16 = 0xbcc0;
pub const WMP_tagImageByteCount: u16 = 0xbcc1;
pub const WMP_tagAlphaOffset: u16 = 0xbcc2;
pub const WMP_tagAlphaByteCount: u16 = 0xbcc3;
pub const WMP_tagImageDataDiscard: u16 = 0xbcc4;
pub const WMP_tagAlphaDataDiscard: u16 = 0xbcc5;
pub const WMP_valCompression: u16 = 0xbc;
pub const WMP_valWMPhotoID: u16 = WMP_valCompression;

pub const WMP_typBYTE: u16 = 1;
pub const WMP_typASCII: u16 = 2;
pub const WMP_typSHORT: u16 = 3;
pub const WMP_typLONG: u16 = 4;
pub const WMP_typRATIONAL: u16 = 5;
pub const WMP_typSBYTE: u16 = 6;
pub const WMP_typUNDEFINED: u16 = 7;
pub const WMP_typSSHORT: u16 = 8;
pub const WMP_typSLONG: u16 = 9;
pub const WMP_typSRATIONAL: u16 = 10;
pub const WMP_typFLOAT: u16 = 11;
pub const WMP_typDOUBLE: u16 = 12;

#[repr(i32)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum DpkVarType {
    #[default]
    Empty = 0,
    Ui2 = 18,
    Ui4 = 19,
    LpStr = 30,
    LpWStr = 31,
    ByRefUi1 = 0x4011,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DpkPropVariantValue {
    Empty,
    Ui2(u16),
    Ui4(u32),
    Bytes(Vec<u8>),
    Wide(Vec<u16>),
}

impl Default for DpkPropVariantValue {
    fn default() -> Self {
        Self::Empty
    }
}

/// Original struct: `DPKPROPVARIANT` at `original/jxrlib/jxrgluelib/JXRMeta.h:128`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DPKPROPVARIANT {
    pub vt: DpkVarType,
    pub value: DpkPropVariantValue,
}

/// Original struct: `DESCRIPTIVEMETADATA` at `original/jxrlib/jxrgluelib/JXRMeta.h:142`.
#[derive(Debug, Clone, Default)]
pub struct DESCRIPTIVEMETADATA {
    pub pvarImageDescription: DPKPROPVARIANT,
    pub pvarCameraMake: DPKPROPVARIANT,
    pub pvarCameraModel: DPKPROPVARIANT,
    pub pvarSoftware: DPKPROPVARIANT,
    pub pvarDateTime: DPKPROPVARIANT,
    pub pvarArtist: DPKPROPVARIANT,
    pub pvarCopyright: DPKPROPVARIANT,
    pub pvarRatingStars: DPKPROPVARIANT,
    pub pvarRatingValue: DPKPROPVARIANT,
    pub pvarCaption: DPKPROPVARIANT,
    pub pvarDocumentName: DPKPROPVARIANT,
    pub pvarPageName: DPKPROPVARIANT,
    pub pvarPageNumber: DPKPROPVARIANT,
    pub pvarHostComputer: DPKPROPVARIANT,
}

/// Original struct: `tagWmpDE` at `original/jxrlib/jxrgluelib/JXRMeta.h:160`.
#[derive(Debug, Clone, Default)]
pub struct tagWmpDE {
    pub uTag: u16,
    pub uType: u16,
    pub uCount: u32,
    pub uValueOrOffset: u32,
}

/// Original struct: `tagWmpDEMisc` at `original/jxrlib/jxrgluelib/JXRMeta.h:168`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagWmpDEMisc {
    pub uImageOffset: u32,
    pub uImageByteCount: u32,
    pub uAlphaOffset: u32,
    pub uAlphaByteCount: u32,
    pub uOffPixelFormat: u32,
    pub uOffImageByteCount: u32,
    pub uOffAlphaOffset: u32,
    pub uOffAlphaByteCount: u32,
    pub uColorProfileOffset: u32,
    pub uColorProfileByteCount: u32,
    pub uXMPMetadataOffset: u32,
    pub uXMPMetadataByteCount: u32,
    pub uEXIFMetadataOffset: u32,
    pub uEXIFMetadataByteCount: u32,
    pub uGPSInfoMetadataOffset: u32,
    pub uGPSInfoMetadataByteCount: u32,
    pub uIPTCNAAMetadataOffset: u32,
    pub uIPTCNAAMetadataByteCount: u32,
    pub uPhotoshopMetadataOffset: u32,
    pub uPhotoshopMetadataByteCount: u32,
    pub uDescMetadataOffset: u32,
    pub uDescMetadataByteCount: u32,
}

/// Original function: `getbfcpy` at `original/jxrlib/jxrgluelib/JXRMeta.c:38`.
pub unsafe fn get_bf_cpy(pbdest: Option<&mut [u8]>, pb: Option<&[u8]>, ofs: usize, n: u32) -> i32 {
    let err = WMP_errSuccess;
    let Some(end) = ofs.checked_add(n as usize) else {
        return WMP_errBufferOverflow;
    };
    let Some(src_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(dst_buf) = pbdest else {
        return WMP_errInvalidParameter;
    };
    if dst_buf.len() < n as usize {
        return WMP_errBufferOverflow;
    };
    let Some(src) = src_buf.get(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    dst_buf[..n as usize].copy_from_slice(src);
    err
}

/// Original function: `getbfw` at `original/jxrlib/jxrgluelib/JXRMeta.c:49`.
pub unsafe fn get_bf_w(pb: Option<&[u8]>, ofs: usize, pw: Option<&mut u16>) -> i32 {
    let err = WMP_errSuccess;
    let Some(pw) = pw else {
        return WMP_errInvalidParameter;
    };
    let Some(end) = ofs.checked_add(2) else {
        return WMP_errBufferOverflow;
    };
    let Some(src_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(bytes) = src_buf.get(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    let Ok(bytes) = bytes.try_into() else {
        return WMP_errBufferOverflow;
    };
    *pw = u16::from_le_bytes(bytes);
    err
}

/// Original function: `getbfdw` at `original/jxrlib/jxrgluelib/JXRMeta.c:60`.
pub unsafe fn get_bf_dw(pb: Option<&[u8]>, ofs: usize, pdw: Option<&mut u32>) -> i32 {
    let err = WMP_errSuccess;
    let Some(pdw) = pdw else {
        return WMP_errInvalidParameter;
    };
    let Some(end) = ofs.checked_add(4) else {
        return WMP_errBufferOverflow;
    };
    let Some(src_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(bytes) = src_buf.get(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    let Ok(bytes) = bytes.try_into() else {
        return WMP_errBufferOverflow;
    };
    *pdw = u32::from_le_bytes(bytes);
    err
}

/// Original function: `getbfwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:71`.
pub unsafe fn get_bf_w_big(pb: Option<&[u8]>, ofs: usize, pw: Option<&mut u16>) -> i32 {
    let err = WMP_errSuccess;
    let Some(pw) = pw else {
        return WMP_errInvalidParameter;
    };
    let Some(end) = ofs.checked_add(2) else {
        return WMP_errBufferOverflow;
    };
    let Some(src_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(bytes) = src_buf.get(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    let Ok(bytes) = bytes.try_into() else {
        return WMP_errBufferOverflow;
    };
    *pw = u16::from_be_bytes(bytes);
    err
}

/// Original function: `getbfdwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:82`.
pub unsafe fn get_bf_dw_big(pb: Option<&[u8]>, ofs: usize, pdw: Option<&mut u32>) -> i32 {
    let err = WMP_errSuccess;
    let Some(pdw) = pdw else {
        return WMP_errInvalidParameter;
    };
    let Some(end) = ofs.checked_add(4) else {
        return WMP_errBufferOverflow;
    };
    let Some(src_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(bytes) = src_buf.get(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    let Ok(bytes) = bytes.try_into() else {
        return WMP_errBufferOverflow;
    };
    *pdw = u32::from_be_bytes(bytes);
    err
}

/// Original function: `getbfwe` at `original/jxrlib/jxrgluelib/JXRMeta.c:93`.
pub unsafe fn get_bf_w_e(pb: Option<&[u8]>, ofs: usize, pw: Option<&mut u16>, endian: u8) -> i32 {
    if endian == WMP_INTEL_ENDIAN {
        get_bf_w(pb, ofs, pw)
    } else {
        get_bf_w_big(pb, ofs, pw)
    }
}

/// Original function: `getbfdwe` at `original/jxrlib/jxrgluelib/JXRMeta.c:103`.
pub unsafe fn get_bf_dw_e(pb: Option<&[u8]>, ofs: usize, pdw: Option<&mut u32>, endian: u8) -> i32 {
    if endian == WMP_INTEL_ENDIAN {
        get_bf_dw(pb, ofs, pdw)
    } else {
        get_bf_dw_big(pb, ofs, pdw)
    }
}

/// Original function: `setbfcpy` at `original/jxrlib/jxrgluelib/JXRMeta.c:113`.
pub unsafe fn set_bf_cpy(pb: Option<&mut [u8]>, ofs: usize, pbset: Option<&[u8]>) -> i32 {
    let err = WMP_errSuccess;
    let Some(dst_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(src_buf) = pbset else {
        return WMP_errInvalidParameter;
    };
    let Some(end) = ofs.checked_add(src_buf.len()) else {
        return WMP_errBufferOverflow;
    };
    let Some(dst) = dst_buf.get_mut(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    dst.copy_from_slice(src_buf);
    err
}

/// Original function: `setbfw` at `original/jxrlib/jxrgluelib/JXRMeta.c:124`.
pub unsafe fn set_bf_w(pb: Option<&mut [u8]>, ofs: usize, dw: u16) -> i32 {
    let err = WMP_errSuccess;
    let Some(end) = ofs.checked_add(2) else {
        return WMP_errBufferOverflow;
    };
    let Some(dst_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(dst) = dst_buf.get_mut(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    dst.copy_from_slice(&dw.to_le_bytes());
    err
}

/// Original function: `setbfdw` at `original/jxrlib/jxrgluelib/JXRMeta.c:136`.
pub unsafe fn set_bf_dw(pb: Option<&mut [u8]>, ofs: usize, dw: u32) -> i32 {
    let err = WMP_errSuccess;
    let Some(end) = ofs.checked_add(4) else {
        return WMP_errBufferOverflow;
    };
    let Some(dst_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(dst) = dst_buf.get_mut(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    dst.copy_from_slice(&dw.to_le_bytes());
    err
}

/// Original function: `setbfwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:150`.
pub unsafe fn set_bf_w_big(pb: Option<&mut [u8]>, ofs: usize, dw: u16) -> i32 {
    let err = WMP_errSuccess;
    let Some(end) = ofs.checked_add(2) else {
        return WMP_errBufferOverflow;
    };
    let Some(dst_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(dst) = dst_buf.get_mut(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    dst.copy_from_slice(&dw.to_be_bytes());
    err
}

/// Original function: `setbfdwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:162`.
pub unsafe fn set_bf_dw_big(pb: Option<&mut [u8]>, ofs: usize, dw: u32) -> i32 {
    let err = WMP_errSuccess;
    let Some(end) = ofs.checked_add(4) else {
        return WMP_errBufferOverflow;
    };
    let Some(dst_buf) = pb else {
        return WMP_errInvalidParameter;
    };
    let Some(dst) = dst_buf.get_mut(ofs..end) else {
        return WMP_errBufferOverflow;
    };
    dst.copy_from_slice(&dw.to_be_bytes());
    err
}

/// Original function: `BufferCalcIFDSize` at `original/jxrlib/jxrgluelib/JXRMeta.c:186`.
pub unsafe fn buffer_calc_ifd_size(
    pbdata: Option<&[u8]>,
    ofsifd: u32,
    endian: u8,
    pcbifd: Option<&mut u32>,
) -> i32 {
    let Some(pcbifd) = pcbifd else {
        return WMP_errInvalidParameter;
    };
    let Some(src_buf) = pbdata else {
        return WMP_errInvalidParameter;
    };
    let mut cDir: u16 = 0;
    let mut cbEXIFIFD: u32 = 0;
    let mut cbGPSInfoIFD: u32 = 0;
    let mut cbInteroperabilityIFD: u32 = 0;

    *pcbifd = 0;
    let mut err = get_bf_w_e(Some(src_buf), ofsifd as usize, Some(&mut cDir), endian);
    if err < 0 {
        return err;
    }

    let Some(mut cbifd) = (cDir as u32)
        .checked_mul(SIZEOF_IFD_ENTRY)
        .and_then(|dir_bytes| (std::mem::size_of::<u16>() as u32).checked_add(dir_bytes))
        .and_then(|cb| cb.checked_add(std::mem::size_of::<u32>() as u32))
    else {
        return WMP_errBufferOverflow;
    };
    let Some(mut ofsdir) = ofsifd.checked_add(std::mem::size_of::<u16>() as u32) else {
        return WMP_errBufferOverflow;
    };
    for _ in 0..cDir {
        let mut tag: u16 = 0;
        let mut type_: u16 = 0;
        let mut count: u32 = 0;
        let mut value: u32 = 0;

        err = get_bf_w_e(Some(src_buf), ofsdir as usize, Some(&mut tag), endian);
        if err < 0 {
            return err;
        }
        err = get_bf_w_e(
            Some(src_buf),
            match ofsdir.checked_add(std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            Some(&mut type_),
            endian,
        );
        if err < 0 {
            return err;
        }
        err = get_bf_dw_e(
            Some(src_buf),
            match ofsdir.checked_add(2 * std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            Some(&mut count),
            endian,
        );
        if err < 0 {
            return err;
        }
        err = get_bf_dw_e(
            Some(src_buf),
            match ofsdir
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            Some(&mut value),
            endian,
        );
        if err < 0 {
            return err;
        }
        if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
            return WMP_errFail;
        }

        if tag == WMP_tagEXIFMetadata {
            err = buffer_calc_ifd_size(Some(src_buf), value, endian, Some(&mut cbEXIFIFD));
            if err < 0 {
                return err;
            }
        } else if tag == WMP_tagGPSInfoMetadata {
            err = buffer_calc_ifd_size(Some(src_buf), value, endian, Some(&mut cbGPSInfoIFD));
            if err < 0 {
                return err;
            }
        } else if tag == WMP_tagInteroperabilityIFD {
            err = buffer_calc_ifd_size(
                Some(src_buf),
                value,
                endian,
                Some(&mut cbInteroperabilityIFD),
            );
            if err < 0 {
                return err;
            }
        } else {
            let Some(datasize) = IFD_ENTRY_TYPE_SIZES[type_ as usize].checked_mul(count) else {
                return WMP_errBufferOverflow;
            };
            if datasize > 4 {
                let Some(next_cbifd) = cbifd.checked_add(datasize) else {
                    return WMP_errBufferOverflow;
                };
                cbifd = next_cbifd;
            }
        }
        let Some(next_ofsdir) = ofsdir.checked_add(SIZEOF_IFD_ENTRY) else {
            return WMP_errBufferOverflow;
        };
        ofsdir = next_ofsdir;
    }
    if cbEXIFIFD != 0 {
        let Some(next_cbifd) = cbifd
            .checked_add(cbifd & 1)
            .and_then(|cb| cb.checked_add(cbEXIFIFD))
        else {
            return WMP_errBufferOverflow;
        };
        cbifd = next_cbifd;
    }
    if cbGPSInfoIFD != 0 {
        let Some(next_cbifd) = cbifd
            .checked_add(cbifd & 1)
            .and_then(|cb| cb.checked_add(cbGPSInfoIFD))
        else {
            return WMP_errBufferOverflow;
        };
        cbifd = next_cbifd;
    }
    if cbInteroperabilityIFD != 0 {
        let Some(next_cbifd) = cbifd
            .checked_add(cbifd & 1)
            .and_then(|cb| cb.checked_add(cbInteroperabilityIFD))
        else {
            return WMP_errBufferOverflow;
        };
        cbifd = next_cbifd;
    }

    *pcbifd = cbifd;
    err
}

/// Original function: `StreamCalcIFDSize` at `original/jxrlib/jxrgluelib/JXRMeta.c:249`.
pub unsafe fn stream_calc_ifd_size(
    pWS: *mut WMPStream,
    uIFDOfs: u32,
    pcbifd: Option<&mut u32>,
) -> i32 {
    let Some(ws) = pWS.as_mut() else {
        return WMP_errInvalidParameter;
    };
    let Some(pcbifd) = pcbifd else {
        return WMP_errInvalidParameter;
    };
    let mut offCurPos: usize = 0;
    let mut err: i32;
    let mut cDir: u16 = 0;
    let mut cbEXIFIFD: u32 = 0;
    let mut cbGPSInfoIFD: u32 = 0;
    let mut cbInteroperabilityIFD: u32 = 0;
    let Some(get_pos) = ws.GetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };

    *pcbifd = 0;
    err = get_pos(ws, &mut offCurPos);
    if err < 0 {
        return err;
    }

    err = get_u_short(ws, uIFDOfs as usize, Some(&mut cDir));
    if err < 0 {
        err = set_pos(ws, offCurPos);
        return err;
    }
    let Some(mut cbifd) = (cDir as u32)
        .checked_mul(SIZEOF_IFD_ENTRY)
        .and_then(|dir_bytes| (std::mem::size_of::<u16>() as u32).checked_add(dir_bytes))
        .and_then(|cb| cb.checked_add(std::mem::size_of::<u32>() as u32))
    else {
        let restore_err = set_pos(ws, offCurPos);
        return if restore_err < 0 {
            restore_err
        } else {
            WMP_errBufferOverflow
        };
    };
    let Some(mut ofsdir) = uIFDOfs.checked_add(std::mem::size_of::<u16>() as u32) else {
        let restore_err = set_pos(ws, offCurPos);
        return if restore_err < 0 {
            restore_err
        } else {
            WMP_errBufferOverflow
        };
    };
    for _ in 0..cDir {
        let mut tag: u16 = 0;
        let mut type_: u16 = 0;
        let mut count: u32 = 0;
        let mut value: u32 = 0;

        err = get_u_short(ws, ofsdir as usize, Some(&mut tag));
        if err < 0 {
            err = set_pos(ws, offCurPos);
            return err;
        }
        err = get_u_short(
            ws,
            match ofsdir.checked_add(std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => {
                    let restore_err = set_pos(ws, offCurPos);
                    return if restore_err < 0 {
                        restore_err
                    } else {
                        WMP_errBufferOverflow
                    };
                }
            },
            Some(&mut type_),
        );
        if err < 0 {
            err = set_pos(ws, offCurPos);
            return err;
        }
        err = get_u_long(
            ws,
            match ofsdir.checked_add(2 * std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => {
                    let restore_err = set_pos(ws, offCurPos);
                    return if restore_err < 0 {
                        restore_err
                    } else {
                        WMP_errBufferOverflow
                    };
                }
            },
            Some(&mut count),
        );
        if err < 0 {
            err = set_pos(ws, offCurPos);
            return err;
        }
        err = get_u_long(
            ws,
            match ofsdir
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => {
                    let restore_err = set_pos(ws, offCurPos);
                    return if restore_err < 0 {
                        restore_err
                    } else {
                        WMP_errBufferOverflow
                    };
                }
            },
            Some(&mut value),
        );
        if err < 0 {
            err = set_pos(ws, offCurPos);
            return err;
        }
        if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
            err = set_pos(ws, offCurPos);
            return err;
        }

        if tag == WMP_tagEXIFMetadata {
            err = stream_calc_ifd_size(pWS, value, Some(&mut cbEXIFIFD));
            if err < 0 {
                err = set_pos(ws, offCurPos);
                return err;
            }
        } else if tag == WMP_tagGPSInfoMetadata {
            err = stream_calc_ifd_size(pWS, value, Some(&mut cbGPSInfoIFD));
            if err < 0 {
                err = set_pos(ws, offCurPos);
                return err;
            }
        } else if tag == WMP_tagInteroperabilityIFD {
            err = stream_calc_ifd_size(pWS, value, Some(&mut cbInteroperabilityIFD));
            if err < 0 {
                err = set_pos(ws, offCurPos);
                return err;
            }
        } else {
            let Some(datasize) = IFD_ENTRY_TYPE_SIZES[type_ as usize].checked_mul(count) else {
                err = set_pos(ws, offCurPos);
                return if err < 0 { err } else { WMP_errBufferOverflow };
            };
            if datasize > 4 {
                let Some(next_cbifd) = cbifd.checked_add(datasize) else {
                    let restore_err = set_pos(ws, offCurPos);
                    return if restore_err < 0 {
                        restore_err
                    } else {
                        WMP_errBufferOverflow
                    };
                };
                cbifd = next_cbifd;
            }
        }
        let Some(next_ofsdir) = ofsdir.checked_add(SIZEOF_IFD_ENTRY) else {
            let restore_err = set_pos(ws, offCurPos);
            return if restore_err < 0 {
                restore_err
            } else {
                WMP_errBufferOverflow
            };
        };
        ofsdir = next_ofsdir;
    }
    if cbEXIFIFD != 0 {
        let Some(next_cbifd) = cbifd
            .checked_add(cbifd & 1)
            .and_then(|cb| cb.checked_add(cbEXIFIFD))
        else {
            let restore_err = set_pos(ws, offCurPos);
            return if restore_err < 0 {
                restore_err
            } else {
                WMP_errBufferOverflow
            };
        };
        cbifd = next_cbifd;
    }
    if cbGPSInfoIFD != 0 {
        let Some(next_cbifd) = cbifd
            .checked_add(cbifd & 1)
            .and_then(|cb| cb.checked_add(cbGPSInfoIFD))
        else {
            let restore_err = set_pos(ws, offCurPos);
            return if restore_err < 0 {
                restore_err
            } else {
                WMP_errBufferOverflow
            };
        };
        cbifd = next_cbifd;
    }
    if cbInteroperabilityIFD != 0 {
        let Some(next_cbifd) = cbifd
            .checked_add(cbifd & 1)
            .and_then(|cb| cb.checked_add(cbInteroperabilityIFD))
        else {
            let restore_err = set_pos(ws, offCurPos);
            return if restore_err < 0 {
                restore_err
            } else {
                WMP_errBufferOverflow
            };
        };
        cbifd = next_cbifd;
    }
    *pcbifd = cbifd;

    let restore_err = set_pos(ws, offCurPos);
    if restore_err < 0 {
        restore_err
    } else {
        err
    }
}

/// Original function: `BufferCopyIFD` at `original/jxrlib/jxrgluelib/JXRMeta.c:322`.
pub unsafe fn buffer_copy_ifd(
    pbsrc: Option<&[u8]>,
    ofssrc: u32,
    endian: u8,
    pbdst: Option<&mut [u8]>,
    pofsdst: Option<&mut u32>,
) -> i32 {
    let Some(src_buf) = pbsrc else {
        return WMP_errInvalidParameter;
    };
    let Some(dst_buf) = pbdst else {
        return WMP_errInvalidParameter;
    };
    let Some(pofsdst) = pofsdst else {
        return WMP_errInvalidParameter;
    };
    if src_buf.len() > u32::MAX as usize || dst_buf.len() > u32::MAX as usize {
        return WMP_errBufferOverflow;
    }
    let cbsrc = src_buf.len() as u32;
    let cbdst = dst_buf.len() as u32;
    let mut err: i32;
    let mut cDir: u16 = 0;
    let mut ofsEXIFIFDEntry: u16 = 0;
    let mut ofsGPSInfoIFDEntry: u16 = 0;
    let mut ofsInteroperabilityIFDEntry: u16 = 0;
    let mut ofsEXIFIFD: u32 = 0;
    let mut ofsGPSInfoIFD: u32 = 0;
    let mut ofsInteroperabilityIFD: u32 = 0;
    let ofsdst = *pofsdst;

    err = get_bf_w_e(Some(src_buf), ofssrc as usize, Some(&mut cDir), endian);
    if err < 0 {
        return err;
    }
    err = set_bf_w(Some(&mut *dst_buf), ofsdst as usize, cDir);
    if err < 0 {
        return err;
    }
    let Some(dir_bytes) = SIZEOF_IFD_ENTRY.checked_mul(cDir as u32) else {
        return WMP_errBufferOverflow;
    };
    let Some(ofsnextifd) = ofsdst
        .checked_add(std::mem::size_of::<u16>() as u32)
        .and_then(|ofs| ofs.checked_add(dir_bytes))
    else {
        return WMP_errBufferOverflow;
    };
    let Some(mut ofsdstnextdata) = ofsnextifd.checked_add(std::mem::size_of::<u32>() as u32) else {
        return WMP_errBufferOverflow;
    };

    let Some(mut ofssrcdir) = ofssrc.checked_add(std::mem::size_of::<u16>() as u32) else {
        return WMP_errBufferOverflow;
    };
    let Some(mut ofsdstdir) = ofsdst.checked_add(std::mem::size_of::<u16>() as u32) else {
        return WMP_errBufferOverflow;
    };
    for _ in 0..cDir {
        let mut tag: u16 = 0;
        let mut type_: u16 = 0;
        let mut count: u32 = 0;
        let mut value: u32 = 0;

        err = get_bf_w_e(Some(src_buf), ofssrcdir as usize, Some(&mut tag), endian);
        if err < 0 {
            return err;
        }
        err = set_bf_w(Some(&mut *dst_buf), ofsdstdir as usize, tag);
        if err < 0 {
            return err;
        }

        err = get_bf_w_e(
            Some(src_buf),
            match ofssrcdir.checked_add(std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            Some(&mut type_),
            endian,
        );
        if err < 0 {
            return err;
        }
        err = set_bf_w(
            Some(&mut *dst_buf),
            match ofsdstdir.checked_add(std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            type_,
        );
        if err < 0 {
            return err;
        }

        err = get_bf_dw_e(
            Some(src_buf),
            match ofssrcdir.checked_add(2 * std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            Some(&mut count),
            endian,
        );
        if err < 0 {
            return err;
        }
        err = set_bf_dw(
            Some(&mut *dst_buf),
            match ofsdstdir.checked_add(2 * std::mem::size_of::<u16>() as u32) {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            count,
        );
        if err < 0 {
            return err;
        }

        err = get_bf_dw_e(
            Some(src_buf),
            match ofssrcdir
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            Some(&mut value),
            endian,
        );
        if err < 0 {
            return err;
        }
        err = set_bf_dw(
            Some(&mut *dst_buf),
            match ofsdstdir
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            0,
        );
        if err < 0 {
            return err;
        }

        if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
            return WMP_errFail;
        }
        if tag == WMP_tagEXIFMetadata {
            ofsEXIFIFDEntry = ofsdstdir as u16;
            ofsEXIFIFD = value;
        } else if tag == WMP_tagGPSInfoMetadata {
            ofsGPSInfoIFDEntry = ofsdstdir as u16;
            ofsGPSInfoIFD = value;
        } else if tag == WMP_tagInteroperabilityIFD {
            ofsInteroperabilityIFDEntry = ofsdstdir as u16;
            ofsInteroperabilityIFD = value;
        } else {
            let Some(mut ofsdstdata) = ofsdstdir
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            else {
                return WMP_errBufferOverflow;
            };
            let Some(mut ofssrcdata) = ofssrcdir
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            else {
                return WMP_errBufferOverflow;
            };
            let Some(size) = count.checked_mul(IFD_ENTRY_TYPE_SIZES[type_ as usize]) else {
                return WMP_errBufferOverflow;
            };
            if size > 4 {
                ofssrcdata = value;
                err = set_bf_dw(Some(&mut *dst_buf), ofsdstdata as usize, ofsdstnextdata);
                if err < 0 {
                    return err;
                }
                ofsdstdata = ofsdstnextdata;
                let Some(next_data) = ofsdstnextdata.checked_add(size) else {
                    return WMP_errBufferOverflow;
                };
                ofsdstnextdata = next_data;
            }
            let Some(ofssrcend) = ofssrcdata.checked_add(size) else {
                return WMP_errBufferOverflow;
            };
            let Some(ofsdstend) = ofsdstdata.checked_add(size) else {
                return WMP_errBufferOverflow;
            };
            if ofssrcend > cbsrc || ofsdstend > cbdst {
                return WMP_errBufferOverflow;
            }
            let Some(src) = src_buf.get(ofssrcdata as usize..ofssrcend as usize) else {
                return WMP_errBufferOverflow;
            };
            let Some(dst) = dst_buf.get_mut(ofsdstdata as usize..ofsdstend as usize) else {
                return WMP_errBufferOverflow;
            };
            if size == count || endian == WMP_INTEL_ENDIAN {
                dst.copy_from_slice(src);
            } else {
                match IFD_ENTRY_TYPE_SIZES[type_ as usize] {
                    2 => {
                        for (src, dst) in src.chunks_exact(2).zip(dst.chunks_exact_mut(2)) {
                            let bytes = [src[0], src[1]];
                            dst.copy_from_slice(&u16::from_be_bytes(bytes).to_le_bytes());
                        }
                    }
                    8 => {
                        if type_ == WMP_typDOUBLE {
                            for (src, dst) in src.chunks_exact(8).zip(dst.chunks_exact_mut(8)) {
                                let dwhi = u32::from_be_bytes([src[0], src[1], src[2], src[3]]);
                                let dwlo = u32::from_be_bytes([src[4], src[5], src[6], src[7]]);
                                dst[..4].copy_from_slice(&dwlo.to_le_bytes());
                                dst[4..].copy_from_slice(&dwhi.to_le_bytes());
                            }
                        } else {
                            for (src, dst) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                                let bytes = [src[0], src[1], src[2], src[3]];
                                dst.copy_from_slice(&u32::from_be_bytes(bytes).to_le_bytes());
                            }
                        }
                    }
                    4 => {
                        for (src, dst) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                            let bytes = [src[0], src[1], src[2], src[3]];
                            dst.copy_from_slice(&u32::from_be_bytes(bytes).to_le_bytes());
                        }
                    }
                    _ => {}
                }
            }
        }
        let Some(next_ofssrcdir) = ofssrcdir.checked_add(SIZEOF_IFD_ENTRY) else {
            return WMP_errBufferOverflow;
        };
        let Some(next_ofsdstdir) = ofsdstdir.checked_add(SIZEOF_IFD_ENTRY) else {
            return WMP_errBufferOverflow;
        };
        ofssrcdir = next_ofssrcdir;
        ofsdstdir = next_ofsdstdir;
    }
    err = set_bf_dw(Some(&mut *dst_buf), ofsnextifd as usize, 0);
    if err < 0 {
        return err;
    }

    if ofsEXIFIFDEntry != 0 {
        let Some(aligned_next_data) = ofsdstnextdata.checked_add(ofsdstnextdata & 1) else {
            return WMP_errBufferOverflow;
        };
        ofsdstnextdata = aligned_next_data;
        err = set_bf_dw(
            Some(&mut *dst_buf),
            match (ofsEXIFIFDEntry as u32)
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
        err = buffer_copy_ifd(
            Some(src_buf),
            ofsEXIFIFD,
            endian,
            Some(&mut *dst_buf),
            Some(&mut ofsdstnextdata),
        );
        if err < 0 {
            return err;
        }
    }
    if ofsGPSInfoIFDEntry != 0 {
        let Some(aligned_next_data) = ofsdstnextdata.checked_add(ofsdstnextdata & 1) else {
            return WMP_errBufferOverflow;
        };
        ofsdstnextdata = aligned_next_data;
        err = set_bf_dw(
            Some(&mut *dst_buf),
            match (ofsGPSInfoIFDEntry as u32)
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
        err = buffer_copy_ifd(
            Some(src_buf),
            ofsGPSInfoIFD,
            endian,
            Some(&mut *dst_buf),
            Some(&mut ofsdstnextdata),
        );
        if err < 0 {
            return err;
        }
    }
    if ofsInteroperabilityIFDEntry != 0 {
        let Some(aligned_next_data) = ofsdstnextdata.checked_add(ofsdstnextdata & 1) else {
            return WMP_errBufferOverflow;
        };
        ofsdstnextdata = aligned_next_data;
        err = set_bf_dw(
            Some(&mut *dst_buf),
            match (ofsInteroperabilityIFDEntry as u32)
                .checked_add(2 * std::mem::size_of::<u16>() as u32)
                .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
            {
                Some(ofs) => ofs as usize,
                None => return WMP_errBufferOverflow,
            },
            ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
        err = buffer_copy_ifd(
            Some(src_buf),
            ofsInteroperabilityIFD,
            endian,
            Some(&mut *dst_buf),
            Some(&mut ofsdstnextdata),
        );
        if err < 0 {
            return err;
        }
    }
    *pofsdst = ofsdstnextdata;
    err
}

/// Original function: `StreamCopyIFD` at `original/jxrlib/jxrgluelib/JXRMeta.c:474`.
pub unsafe fn stream_copy_ifd(
    pWS: *mut WMPStream,
    ofssrc: u32,
    pbdst: Option<&mut [u8]>,
    pofsdst: Option<&mut u32>,
) -> i32 {
    let Some(ws) = pWS.as_mut() else {
        return WMP_errInvalidParameter;
    };
    let Some(pofsdst) = pofsdst else {
        return WMP_errInvalidParameter;
    };
    let Some(dst_buf) = pbdst else {
        return WMP_errInvalidParameter;
    };
    let mut offCurPos: usize = 0;
    let mut err: i32;
    let mut cDir: u16 = 0;
    let mut ofsEXIFIFDEntry: u16 = 0;
    let mut ofsGPSInfoIFDEntry: u16 = 0;
    let mut ofsInteroperabilityIFDEntry: u16 = 0;
    let mut ofsEXIFIFD: u32 = 0;
    let mut ofsGPSInfoIFD: u32 = 0;
    let mut ofsInteroperabilityIFD: u32 = 0;
    let ofsdst = *pofsdst;
    let Some(get_pos) = ws.GetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(read) = ws.Read else {
        return WMP_errInvalidParameter;
    };

    err = get_pos(ws, &mut offCurPos);
    if err < 0 {
        return err;
    }

    'cleanup: loop {
        err = get_u_short(ws, ofssrc as usize, Some(&mut cDir));
        if err < 0 {
            break 'cleanup;
        }
        err = set_bf_w(Some(&mut *dst_buf), ofsdst as usize, cDir);
        if err < 0 {
            break 'cleanup;
        }

        let Some(dir_bytes) = SIZEOF_IFD_ENTRY.checked_mul(cDir as u32) else {
            err = WMP_errBufferOverflow;
            break 'cleanup;
        };
        let Some(ofsnextifd) = ofsdst
            .checked_add(std::mem::size_of::<u16>() as u32)
            .and_then(|ofs| ofs.checked_add(dir_bytes))
        else {
            err = WMP_errBufferOverflow;
            break 'cleanup;
        };
        let Some(mut ofsdstnextdata) = ofsnextifd.checked_add(std::mem::size_of::<u32>() as u32)
        else {
            err = WMP_errBufferOverflow;
            break 'cleanup;
        };

        let Some(mut ofssrcdir) = ofssrc.checked_add(std::mem::size_of::<u16>() as u32) else {
            err = WMP_errBufferOverflow;
            break 'cleanup;
        };
        let Some(mut ofsdstdir) = ofsdst.checked_add(std::mem::size_of::<u16>() as u32) else {
            err = WMP_errBufferOverflow;
            break 'cleanup;
        };
        for _ in 0..cDir {
            let mut tag: u16 = 0;
            let mut type_: u16 = 0;
            let mut count: u32 = 0;
            let mut value: u32 = 0;

            err = get_u_short(ws, ofssrcdir as usize, Some(&mut tag));
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_w(Some(&mut *dst_buf), ofsdstdir as usize, tag);
            if err < 0 {
                break 'cleanup;
            }

            err = get_u_short(
                ws,
                match ofssrcdir.checked_add(std::mem::size_of::<u16>() as u32) {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                Some(&mut type_),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_w(
                Some(&mut *dst_buf),
                match ofsdstdir.checked_add(std::mem::size_of::<u16>() as u32) {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                type_,
            );
            if err < 0 {
                break 'cleanup;
            }

            err = get_u_long(
                ws,
                match ofssrcdir.checked_add(2 * std::mem::size_of::<u16>() as u32) {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                Some(&mut count),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_dw(
                Some(&mut *dst_buf),
                match ofsdstdir.checked_add(2 * std::mem::size_of::<u16>() as u32) {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                count,
            );
            if err < 0 {
                break 'cleanup;
            }

            err = get_u_long(
                ws,
                match ofssrcdir
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                Some(&mut value),
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_dw(
                Some(&mut *dst_buf),
                match ofsdstdir
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                0,
            );
            if err < 0 {
                break 'cleanup;
            }

            if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
                err = WMP_errFail;
                break 'cleanup;
            }
            if tag == WMP_tagEXIFMetadata {
                ofsEXIFIFDEntry = ofsdstdir as u16;
                ofsEXIFIFD = value;
            } else if tag == WMP_tagGPSInfoMetadata {
                ofsGPSInfoIFDEntry = ofsdstdir as u16;
                ofsGPSInfoIFD = value;
            } else if tag == WMP_tagInteroperabilityIFD {
                ofsInteroperabilityIFDEntry = ofsdstdir as u16;
                ofsInteroperabilityIFD = value;
            } else {
                let Some(mut ofsdstdata) = ofsdstdir
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                else {
                    err = WMP_errBufferOverflow;
                    break 'cleanup;
                };
                let Some(mut ofssrcdata) = ofssrcdir
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                else {
                    err = WMP_errBufferOverflow;
                    break 'cleanup;
                };
                let Some(size) = count.checked_mul(IFD_ENTRY_TYPE_SIZES[type_ as usize]) else {
                    err = WMP_errBufferOverflow;
                    break 'cleanup;
                };
                if size > 4 {
                    ofssrcdata = value;
                    err = set_bf_dw(Some(&mut *dst_buf), ofsdstdata as usize, ofsdstnextdata);
                    if err < 0 {
                        break 'cleanup;
                    }
                    ofsdstdata = ofsdstnextdata;
                    let Some(next_data) = ofsdstnextdata.checked_add(size) else {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    };
                    ofsdstnextdata = next_data;
                }
                let Some(ofsdstend) = ofsdstdata.checked_add(size) else {
                    err = WMP_errBufferOverflow;
                    break 'cleanup;
                };
                if ofsdstend as usize > dst_buf.len() {
                    err = WMP_errBufferOverflow;
                    break 'cleanup;
                }
                let Some(dst) = dst_buf.get_mut(ofsdstdata as usize..ofsdstend as usize) else {
                    err = WMP_errBufferOverflow;
                    break 'cleanup;
                };
                err = set_pos(ws, ofssrcdata as usize);
                if err < 0 {
                    break 'cleanup;
                }
                err = read(ws, dst);
                if err < 0 {
                    break 'cleanup;
                }
            }
            let Some(next_ofssrcdir) = ofssrcdir.checked_add(SIZEOF_IFD_ENTRY) else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            let Some(next_ofsdstdir) = ofsdstdir.checked_add(SIZEOF_IFD_ENTRY) else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            ofssrcdir = next_ofssrcdir;
            ofsdstdir = next_ofsdstdir;
        }
        err = set_bf_dw(Some(&mut *dst_buf), ofsnextifd as usize, 0);
        if err < 0 {
            break 'cleanup;
        }

        if ofsEXIFIFDEntry != 0 {
            let Some(aligned_next_data) = ofsdstnextdata.checked_add(ofsdstnextdata & 1) else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            ofsdstnextdata = aligned_next_data;
            err = set_bf_dw(
                Some(&mut *dst_buf),
                match (ofsEXIFIFDEntry as u32)
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = stream_copy_ifd(
                pWS,
                ofsEXIFIFD,
                Some(&mut *dst_buf),
                Some(&mut ofsdstnextdata),
            );
            if err < 0 {
                break 'cleanup;
            }
        }
        if ofsGPSInfoIFDEntry != 0 {
            let Some(aligned_next_data) = ofsdstnextdata.checked_add(ofsdstnextdata & 1) else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            ofsdstnextdata = aligned_next_data;
            err = set_bf_dw(
                Some(&mut *dst_buf),
                match (ofsGPSInfoIFDEntry as u32)
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = stream_copy_ifd(
                pWS,
                ofsGPSInfoIFD,
                Some(&mut *dst_buf),
                Some(&mut ofsdstnextdata),
            );
            if err < 0 {
                break 'cleanup;
            }
        }
        if ofsInteroperabilityIFDEntry != 0 {
            let Some(aligned_next_data) = ofsdstnextdata.checked_add(ofsdstnextdata & 1) else {
                err = WMP_errBufferOverflow;
                break 'cleanup;
            };
            ofsdstnextdata = aligned_next_data;
            err = set_bf_dw(
                Some(&mut *dst_buf),
                match (ofsInteroperabilityIFDEntry as u32)
                    .checked_add(2 * std::mem::size_of::<u16>() as u32)
                    .and_then(|ofs| ofs.checked_add(std::mem::size_of::<u32>() as u32))
                {
                    Some(ofs) => ofs as usize,
                    None => {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    }
                },
                ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = stream_copy_ifd(
                pWS,
                ofsInteroperabilityIFD,
                Some(&mut *dst_buf),
                Some(&mut ofsdstnextdata),
            );
            if err < 0 {
                break 'cleanup;
            }
        }
        *pofsdst = ofsdstnextdata;
        break 'cleanup;
    }

    let restore_err = set_pos(ws, offCurPos);
    if restore_err < 0 {
        restore_err
    } else {
        err
    }
}

/// Original function: `GetUShort` at `original/jxrlib/jxrgluelib/JXRMeta.c:590`.
pub unsafe fn get_u_short(ws: &mut WMPStream, offPos: usize, puValue: Option<&mut u16>) -> i32 {
    let Some(pu_value) = puValue else {
        return WMP_errInvalidParameter;
    };
    let mut err: i32;
    let mut bytes = [0_u8; std::mem::size_of::<u16>()];
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(read) = ws.Read else {
        return WMP_errInvalidParameter;
    };

    err = set_pos(ws, offPos);
    if err < 0 {
        return err;
    }
    err = read(ws, &mut bytes);
    if err < 0 {
        return err;
    }
    *pu_value = u16::from_le_bytes(bytes);

    err
}

/// Original function: `GetULong` at `original/jxrlib/jxrgluelib/JXRMeta.c:625`.
pub unsafe fn get_u_long(ws: &mut WMPStream, offPos: usize, puValue: Option<&mut u32>) -> i32 {
    let Some(pu_value) = puValue else {
        return WMP_errInvalidParameter;
    };
    let mut err: i32;
    let mut bytes = [0_u8; std::mem::size_of::<u32>()];
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(read) = ws.Read else {
        return WMP_errInvalidParameter;
    };

    err = set_pos(ws, offPos);
    if err < 0 {
        return err;
    }
    err = read(ws, &mut bytes);
    if err < 0 {
        return err;
    }
    *pu_value = u32::from_le_bytes(bytes);

    err
}

/// Original function: `PutUShort` at `original/jxrlib/jxrgluelib/JXRMeta.c:608`.
pub unsafe fn put_u_short(ws: &mut WMPStream, offPos: usize, uValue: u16) -> i32 {
    let mut err: i32;
    let bytes = uValue.to_le_bytes();
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(write) = ws.Write else {
        return WMP_errInvalidParameter;
    };

    err = set_pos(ws, offPos);
    if err < 0 {
        return err;
    }
    err = write(ws, &bytes);

    err
}

/// Original function: `PutULong` at `original/jxrlib/jxrgluelib/JXRMeta.c:647`.
pub unsafe fn put_u_long(ws: &mut WMPStream, offPos: usize, uValue: u32) -> i32 {
    let mut err: i32;
    let bytes = uValue.to_le_bytes();
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(write) = ws.Write else {
        return WMP_errInvalidParameter;
    };

    err = set_pos(ws, offPos);
    if err < 0 {
        return err;
    }
    err = write(ws, &bytes);

    err
}

/// Original function: `ReadBinaryData` at `original/jxrlib/jxrgluelib/JXRMeta.c:669`.
pub unsafe fn read_binary_data(
    pWS: *mut WMPStream,
    uCount: u32,
    uValue: u32,
    data: &mut Vec<u8>,
) -> i32 {
    let Some(data_len) = (uCount as usize).checked_add(2) else {
        return WMP_errBufferOverflow;
    };

    data.clear();
    if data.try_reserve_exact(data_len).is_err() {
        return WMP_errOutOfMemory;
    }
    data.resize(data_len, 0);

    let mut err = WMP_errSuccess;
    loop {
        if uCount <= 4 {
            let value_bytes = uValue.to_le_bytes();
            let Some(dst) = data.as_mut_slice().get_mut(..uCount as usize) else {
                err = WMP_errBufferOverflow;
                break;
            };
            dst.copy_from_slice(&value_bytes[..uCount as usize]);
            break;
        }

        let mut offPosPrev: usize = 0;
        let Some(ws) = pWS.as_mut() else {
            err = WMP_errInvalidParameter;
            break;
        };
        let Some(get_pos) = ws.GetPos else {
            err = WMP_errInvalidParameter;
            break;
        };
        let Some(set_pos) = ws.SetPos else {
            err = WMP_errInvalidParameter;
            break;
        };
        let Some(read) = ws.Read else {
            err = WMP_errInvalidParameter;
            break;
        };

        err = get_pos(ws, &mut offPosPrev);
        if err < 0 {
            break;
        }
        err = set_pos(ws, uValue as usize);
        if err < 0 {
            break;
        }
        let Some(dst) = data.as_mut_slice().get_mut(..uCount as usize) else {
            err = WMP_errBufferOverflow;
            break;
        };
        err = read(ws, dst);
        if err < 0 {
            break;
        }
        err = set_pos(ws, offPosPrev);
        break;
    }

    if err < 0 {
        return err;
    }

    err
}

/// Original function: `ReadPropvar` at `original/jxrlib/jxrgluelib/JXRMeta.c:706`.
pub unsafe fn read_propvar(
    pWS: *mut WMPStream,
    uType: u16,
    uCount: u32,
    uValue: u32,
    pvar: *mut DPKPROPVARIANT,
) -> i32 {
    let Some(pvar) = pvar.as_mut() else {
        return WMP_errInvalidParameter;
    };
    *pvar = DPKPROPVARIANT::default();
    if uCount == 0 {
        return WMP_errSuccess;
    }

    match uType {
        WMP_typASCII => {
            pvar.vt = DpkVarType::LpStr;
            let Some(data_len) = (uCount as usize).checked_add(2) else {
                return WMP_errBufferOverflow;
            };
            let mut data = Vec::new();
            let err = read_binary_data(pWS, uCount, uValue, &mut data);
            if err < 0 {
                return err;
            }
            debug_assert_eq!(data[uCount as usize - 1], 0);
            data[uCount as usize] = 0;
            debug_assert_eq!(data.len(), data_len);
            pvar.value = DpkPropVariantValue::Bytes(data);
            WMP_errSuccess
        }
        WMP_typBYTE | WMP_typUNDEFINED => {
            pvar.vt = DpkVarType::ByRefUi1;
            let mut data = Vec::new();
            let err = read_binary_data(pWS, uCount, uValue, &mut data);
            if err < 0 {
                return err;
            }
            pvar.value = DpkPropVariantValue::Bytes(data);
            WMP_errSuccess
        }
        WMP_typSHORT => {
            if uCount == 1 {
                pvar.vt = DpkVarType::Ui2;
                pvar.value = DpkPropVariantValue::Ui2((uValue & 0x0000ffff) as u16);
                WMP_errSuccess
            } else if uCount == 2 {
                pvar.vt = DpkVarType::Ui4;
                pvar.value = DpkPropVariantValue::Ui4(uValue);
                WMP_errSuccess
            } else {
                debug_assert!(false);
                WMP_errNotYetImplemented
            }
        }
        _ => {
            debug_assert!(false);
            WMP_errNotYetImplemented
        }
    }
}

/// Original function: `WriteWmpDE` at `original/jxrlib/jxrgluelib/JXRMeta.c:767`.
pub unsafe fn write_wmp_de(
    ws: &mut WMPStream,
    off_pos_out: &mut usize,
    de: &tagWmpDE,
    pb_data: Option<&[u8]>,
    pcbDataWrittenToOffset: Option<&mut u32>,
) -> i32 {
    let mut err: i32;
    let mut offPos = *off_pos_out;
    let mut data_written_to_offset = pcbDataWrittenToOffset;
    let Some(set_pos) = ws.SetPos else {
        return WMP_errInvalidParameter;
    };
    let Some(write) = ws.Write else {
        return WMP_errInvalidParameter;
    };

    debug_assert_ne!(de.uCount, u32::MAX);
    debug_assert_ne!(de.uValueOrOffset, u32::MAX);

    if let Some(written) = data_written_to_offset.as_deref_mut() {
        debug_assert!(pb_data.is_some());
        *written = 0;
    }

    'cleanup: loop {
        err = put_u_short(ws, offPos, de.uTag);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_short(ws, offPos, de.uType);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_long(ws, offPos, de.uCount);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 4;

        match de.uType {
            WMP_typASCII | WMP_typUNDEFINED | WMP_typBYTE => {
                if de.uCount <= 4 {
                    let pad = [0_u8; 4];
                    err = set_pos(ws, offPos);
                    if err < 0 {
                        break 'cleanup;
                    }

                    let inline_value = de.uValueOrOffset.to_ne_bytes();
                    let data = pb_data.unwrap_or(inline_value.as_slice());
                    let Some(data) = data.get(..de.uCount as usize) else {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    };

                    err = write(ws, data);
                    if err < 0 {
                        break 'cleanup;
                    }
                    err = write(ws, &pad[..(4 - de.uCount) as usize]);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;
                } else {
                    err = put_u_long(ws, offPos, de.uValueOrOffset);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;

                    if let Some(pb_data) = pb_data {
                        err = set_pos(ws, de.uValueOrOffset as usize);
                        if err < 0 {
                            break 'cleanup;
                        }
                        let Some(data) = pb_data.get(..de.uCount as usize) else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        err = write(ws, data);
                        if err < 0 {
                            break 'cleanup;
                        }
                        err = set_pos(ws, offPos);
                        if err < 0 {
                            break 'cleanup;
                        }
                        if let Some(written) = data_written_to_offset.as_deref_mut() {
                            *written = de.uCount;
                        }
                    }
                }
            }
            WMP_typSHORT => {
                if de.uCount <= 2 {
                    let mut uiShrt1 = 0;
                    let mut uiShrt2 = 0;
                    let value_bytes;
                    let data = if let Some(data) = pb_data {
                        data
                    } else {
                        value_bytes = de.uValueOrOffset.to_ne_bytes();
                        value_bytes.as_slice()
                    };

                    if de.uCount > 0 {
                        let Some(bytes) = data.get(..2) else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        let Ok(bytes) = bytes.try_into() else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        uiShrt1 = u16::from_ne_bytes(bytes);
                    }

                    if de.uCount > 1 {
                        debug_assert!(false);
                        let Some(bytes) = data.get(2..4) else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        let Ok(bytes) = bytes.try_into() else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        uiShrt2 = u16::from_ne_bytes(bytes);
                    }

                    err = put_u_short(ws, offPos, uiShrt1);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 2;
                    err = put_u_short(ws, offPos, uiShrt2);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 2;
                } else {
                    debug_assert!(false);
                    err = put_u_long(ws, offPos, de.uValueOrOffset);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;

                    if let Some(pb_data) = pb_data {
                        let Some(byte_count) =
                            (de.uCount as usize).checked_mul(std::mem::size_of::<u16>())
                        else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        let Some(data) = pb_data.get(..byte_count) else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        err = set_pos(ws, de.uValueOrOffset as usize);
                        if err < 0 {
                            break 'cleanup;
                        }
                        for bytes in data.chunks_exact(std::mem::size_of::<u16>()) {
                            let Ok(bytes) = bytes.try_into() else {
                                err = WMP_errBufferOverflow;
                                break 'cleanup;
                            };
                            let uiShort = u16::from_ne_bytes(bytes);
                            err = put_u_short(ws, offPos, uiShort);
                            if err < 0 {
                                break 'cleanup;
                            }
                        }
                        err = set_pos(ws, offPos);
                        if err < 0 {
                            break 'cleanup;
                        }
                        if let Some(written) = data_written_to_offset.as_deref_mut() {
                            *written = de.uCount * std::mem::size_of::<u16>() as u32;
                        }
                    }
                }
            }
            WMP_typFLOAT | WMP_typLONG => {
                if de.uCount <= 1 {
                    let value_bytes;
                    let data = if let Some(pb_data) = pb_data {
                        let Some(data) = pb_data.get(..std::mem::size_of::<u32>()) else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        data
                    } else {
                        value_bytes = de.uValueOrOffset.to_ne_bytes();
                        value_bytes.as_slice()
                    };

                    let Ok(value) = data.try_into() else {
                        err = WMP_errBufferOverflow;
                        break 'cleanup;
                    };
                    err = put_u_long(ws, offPos, u32::from_ne_bytes(value));
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;
                } else {
                    debug_assert!(false);
                    err = put_u_long(ws, offPos, de.uValueOrOffset);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;

                    if let Some(pb_data) = pb_data {
                        let Some(byte_count) =
                            (de.uCount as usize).checked_mul(std::mem::size_of::<u32>())
                        else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        let Some(data) = pb_data.get(..byte_count) else {
                            err = WMP_errBufferOverflow;
                            break 'cleanup;
                        };
                        err = set_pos(ws, de.uValueOrOffset as usize);
                        if err < 0 {
                            break 'cleanup;
                        }
                        for bytes in data.chunks_exact(std::mem::size_of::<u32>()) {
                            let Ok(bytes) = bytes.try_into() else {
                                err = WMP_errBufferOverflow;
                                break 'cleanup;
                            };
                            let uLong = u32::from_ne_bytes(bytes);
                            err = put_u_long(ws, offPos, uLong);
                            if err < 0 {
                                break 'cleanup;
                            }
                        }
                        err = set_pos(ws, offPos);
                        if err < 0 {
                            break 'cleanup;
                        }
                        if let Some(written) = data_written_to_offset.as_deref_mut() {
                            *written = de.uCount * std::mem::size_of::<u32>() as u32;
                        }
                    }
                }
            }
            _ => {
                debug_assert!(false);
                err = WMP_errInvalidParameter;
                break 'cleanup;
            }
        }

        break 'cleanup;
    }

    *off_pos_out = offPos;
    err
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::sys::strcodec::{close_ws_memory, create_ws_memory, get_pos_ws_memory};
    use crate::WMP_errBufferOverflow;

    #[test]
    fn get_helpers_read_little_and_big_endian_values() {
        let data = [0x10, 0x34, 0x12, 0x78, 0x56, 0x34, 0x12];
        let mut w = 0;
        let mut dw = 0;

        unsafe {
            assert_eq!(get_bf_w(Some(&data), 1, Some(&mut w)), WMP_errSuccess);
            assert_eq!(w, 0x1234);
            assert_eq!(get_bf_w_big(Some(&data), 1, Some(&mut w)), WMP_errSuccess);
            assert_eq!(w, 0x3412);

            assert_eq!(get_bf_dw(Some(&data), 3, Some(&mut dw)), WMP_errSuccess);
            assert_eq!(dw, 0x12345678);
            assert_eq!(get_bf_dw_big(Some(&data), 3, Some(&mut dw)), WMP_errSuccess);
            assert_eq!(dw, 0x78563412);
        }
    }

    #[test]
    fn get_endian_dispatch_matches_wmp_intel_marker() {
        let data = [0x44, 0x33, 0x22, 0x11];
        let mut w = 0;
        let mut dw = 0;

        unsafe {
            assert_eq!(
                get_bf_w_e(Some(&data), 0, Some(&mut w), WMP_INTEL_ENDIAN),
                WMP_errSuccess
            );
            assert_eq!(w, 0x3344);
            assert_eq!(
                get_bf_w_e(Some(&data), 0, Some(&mut w), b'M'),
                WMP_errSuccess
            );
            assert_eq!(w, 0x4433);

            assert_eq!(
                get_bf_dw_e(Some(&data), 0, Some(&mut dw), WMP_INTEL_ENDIAN),
                WMP_errSuccess
            );
            assert_eq!(dw, 0x11223344);
            assert_eq!(
                get_bf_dw_e(Some(&data), 0, Some(&mut dw), b'M'),
                WMP_errSuccess
            );
            assert_eq!(dw, 0x44332211);
        }
    }

    #[test]
    fn set_helpers_write_little_and_big_endian_values() {
        let mut data = [0; 10];
        let src = [9, 8, 7];
        let mut copied = [0; 3];

        unsafe {
            assert_eq!(set_bf_cpy(Some(&mut data), 1, Some(&src)), WMP_errSuccess);
            assert_eq!(&data[1..4], &src);
            let copied_len = copied.len() as u32;
            assert_eq!(
                get_bf_cpy(Some(&mut copied), Some(&data), 1, copied_len,),
                WMP_errSuccess
            );
            assert_eq!(copied, src);

            assert_eq!(set_bf_w(Some(&mut data), 4, 0x1234), WMP_errSuccess);
            assert_eq!(&data[4..6], &[0x34, 0x12]);
            assert_eq!(set_bf_w_big(Some(&mut data), 4, 0x1234), WMP_errSuccess);
            assert_eq!(&data[4..6], &[0x12, 0x34]);

            assert_eq!(set_bf_dw(Some(&mut data), 2, 0x12345678), WMP_errSuccess);
            assert_eq!(&data[2..6], &[0x78, 0x56, 0x34, 0x12]);
            assert_eq!(
                set_bf_dw_big(Some(&mut data), 2, 0x12345678),
                WMP_errSuccess
            );
            assert_eq!(&data[2..6], &[0x12, 0x34, 0x56, 0x78]);
        }
    }

    #[test]
    fn helpers_report_buffer_overflow() {
        let mut data = [0; 2];
        let mut w = 0;
        let mut dw = 0;
        let src = [1, 2, 3];

        unsafe {
            assert_eq!(
                get_bf_cpy(Some(&mut data), Some(&src[..2]), 1, 2),
                WMP_errBufferOverflow
            );
            assert_eq!(
                get_bf_w(Some(&data), 1, Some(&mut w)),
                WMP_errBufferOverflow
            );
            assert_eq!(
                get_bf_dw(Some(&data), 0, Some(&mut dw)),
                WMP_errBufferOverflow
            );
            assert_eq!(
                set_bf_cpy(Some(&mut data), 1, Some(&src)),
                WMP_errBufferOverflow
            );
            assert_eq!(set_bf_w(Some(&mut data), 1, 0), WMP_errBufferOverflow);
            assert_eq!(set_bf_dw(Some(&mut data), 0, 0), WMP_errBufferOverflow);
        }
    }

    #[test]
    fn stream_integer_readers_use_little_endian_offsets() {
        let mut data = [0x99_u8, 0x34, 0x12, 0x78, 0x56, 0x34, 0x12];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut word = 0;
        let mut dword = 0;

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, Some(&mut data)),
                WMP_errSuccess
            );
            assert_eq!(
                get_u_short(&mut *stream, 1, Some(&mut word)),
                WMP_errSuccess
            );
            assert_eq!(word, 0x1234);
            assert_eq!(
                get_u_long(&mut *stream, 3, Some(&mut dword)),
                WMP_errSuccess
            );
            assert_eq!(dword, 0x12345678);
            assert_eq!((*stream).state.buf.cbCur, 7);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
            assert!(stream.is_null());
        }
    }

    #[test]
    fn read_binary_data_copies_inline_low_bytes_and_zero_padding() {
        let mut data = Vec::new();

        unsafe {
            assert_eq!(
                read_binary_data(std::ptr::null_mut(), 3, 0x11223344, &mut data),
                WMP_errSuccess
            );
            assert_eq!(data, [0x44, 0x33, 0x22, 0, 0]);
        }
    }

    #[test]
    fn read_binary_data_reads_stream_data_and_restores_position() {
        let mut backing = [0_u8, 1, 2, 10, 11, 12, 13, 14, 99];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut data = Vec::new();
        let mut pos = 0;

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, Some(&mut backing)),
                WMP_errSuccess
            );
            assert_eq!(
                (*stream).SetPos.map(|set_pos| set_pos(&mut *stream, 2)),
                Some(WMP_errSuccess)
            );

            assert_eq!(read_binary_data(stream, 5, 3, &mut data), WMP_errSuccess);
            assert_eq!(data, [10, 11, 12, 13, 14, 0, 0]);
            assert_eq!(get_pos_ws_memory(&mut *stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 2);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn read_propvar_zero_count_clears_variant() {
        let mut var = DPKPROPVARIANT {
            vt: DpkVarType::Ui4,
            value: DpkPropVariantValue::Ui4(0xabcdef01),
        };

        unsafe {
            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typASCII, 0, 0, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DpkVarType::Empty);
            assert_eq!(var.value, DpkPropVariantValue::Empty);
        }
    }

    #[test]
    fn read_propvar_ascii_uses_binary_data_and_forces_terminator() {
        let mut var = DPKPROPVARIANT::default();

        unsafe {
            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typASCII, 3, 0x004241, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DpkVarType::LpStr);
            let DpkPropVariantValue::Bytes(data) = &var.value else {
                panic!("missing byte metadata")
            };
            assert_eq!(data, &[b'A', b'B', 0, 0, 0]);
        }
    }

    #[test]
    fn read_propvar_byte_and_undefined_return_byref_bytes() {
        let mut var = DPKPROPVARIANT::default();

        unsafe {
            assert_eq!(
                read_propvar(
                    std::ptr::null_mut(),
                    WMP_typUNDEFINED,
                    4,
                    0x04030201,
                    &mut var
                ),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DpkVarType::ByRefUi1);
            let DpkPropVariantValue::Bytes(data) = &var.value else {
                panic!("missing byte metadata")
            };
            assert_eq!(data, &[1, 2, 3, 4, 0, 0]);

            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typBYTE, 1, 0x77, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DpkVarType::ByRefUi1);
            let DpkPropVariantValue::Bytes(data) = &var.value else {
                panic!("missing byte metadata")
            };
            assert_eq!(data, &[0x77, 0, 0]);
        }
    }

    #[test]
    fn read_propvar_short_scalar_and_pair_match_original_value_rules() {
        let mut var = DPKPROPVARIANT::default();

        unsafe {
            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typSHORT, 1, 0x12345678, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DpkVarType::Ui2);
            assert_eq!(var.value, DpkPropVariantValue::Ui2(0x5678));

            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typSHORT, 2, 0x12345678, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DpkVarType::Ui4);
            assert_eq!(var.value, DpkPropVariantValue::Ui4(0x12345678));
        }
    }

    #[test]
    fn buffer_calc_ifd_size_counts_inline_and_out_of_line_data() {
        let mut data = [0_u8; 64];
        let mut size = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut data), 0, 2), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 2, 0x0100), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 4, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 6, 5), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 10, 40), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 14, 0x0101), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 16, WMP_typSHORT), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 18, 2), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 22, 0x2222), WMP_errSuccess);

            assert_eq!(
                buffer_calc_ifd_size(Some(&data), 0, WMP_INTEL_ENDIAN, Some(&mut size),),
                WMP_errSuccess
            );
            assert_eq!(size, 2 + 2 * SIZEOF_IFD_ENTRY + 4 + 5);
        }
    }

    #[test]
    fn buffer_calc_ifd_size_recurses_nested_ifd_with_alignment() {
        let mut data = [0_u8; 96];
        let mut size = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut data), 0, 2), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 2, 0x0100), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 4, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 6, 5), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 10, 48), WMP_errSuccess);
            assert_eq!(
                set_bf_w(Some(&mut data), 14, WMP_tagEXIFMetadata),
                WMP_errSuccess
            );
            assert_eq!(set_bf_w(Some(&mut data), 16, WMP_typLONG), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 18, 1), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 22, 32), WMP_errSuccess);

            assert_eq!(set_bf_w(Some(&mut data), 32, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 34, 0x0200), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 36, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 38, 6), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 42, 60), WMP_errSuccess);

            assert_eq!(
                buffer_calc_ifd_size(Some(&data), 0, WMP_INTEL_ENDIAN, Some(&mut size),),
                WMP_errSuccess
            );
            let outer = 2 + 2 * SIZEOF_IFD_ENTRY + 4 + 5;
            let nested = 2 + SIZEOF_IFD_ENTRY + 4 + 6;
            assert_eq!(size, outer + (outer & 1) + nested);
        }
    }

    #[test]
    fn buffer_calc_ifd_size_rejects_invalid_entry_type() {
        let mut data = [0_u8; 32];
        let mut size = 123;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut data), 0, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 2, 0x0100), WMP_errSuccess);
            assert_eq!(
                set_bf_w(Some(&mut data), 4, IFD_ENTRY_TYPE_SIZES.len() as u16),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw(Some(&mut data), 6, 1), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 10, 0), WMP_errSuccess);

            assert_eq!(
                buffer_calc_ifd_size(Some(&data), 0, WMP_INTEL_ENDIAN, Some(&mut size),),
                WMP_errFail
            );
            assert_eq!(size, 0);
        }
    }

    #[test]
    fn stream_calc_ifd_size_matches_buffer_result_and_restores_position() {
        let mut data = [0_u8; 96];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut buffer_size = 0;
        let mut stream_size = 0;
        let mut pos = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut data), 0, 2), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 2, 0x0100), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 4, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 6, 5), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 10, 48), WMP_errSuccess);
            assert_eq!(
                set_bf_w(Some(&mut data), 14, WMP_tagEXIFMetadata),
                WMP_errSuccess
            );
            assert_eq!(set_bf_w(Some(&mut data), 16, WMP_typLONG), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 18, 1), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 22, 32), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 32, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 34, 0x0200), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 36, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 38, 6), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 42, 60), WMP_errSuccess);

            assert_eq!(
                buffer_calc_ifd_size(Some(&data), 0, WMP_INTEL_ENDIAN, Some(&mut buffer_size),),
                WMP_errSuccess
            );
            assert_eq!(
                create_ws_memory(&mut stream, Some(&mut data)),
                WMP_errSuccess
            );
            assert_eq!(
                (*stream).SetPos.map(|set_pos| set_pos(&mut *stream, 9)),
                Some(WMP_errSuccess)
            );

            assert_eq!(
                stream_calc_ifd_size(stream, 0, Some(&mut stream_size)),
                WMP_errSuccess
            );
            assert_eq!(stream_size, buffer_size);
            assert_eq!(get_pos_ws_memory(&mut *stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 9);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn stream_calc_ifd_size_restores_position_and_masks_invalid_type_like_c_cleanup() {
        let mut data = [0_u8; 32];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut size = 123;
        let mut pos = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut data), 0, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut data), 2, 0x0100), WMP_errSuccess);
            assert_eq!(
                set_bf_w(Some(&mut data), 4, IFD_ENTRY_TYPE_SIZES.len() as u16),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw(Some(&mut data), 6, 1), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut data), 10, 0), WMP_errSuccess);
            assert_eq!(
                create_ws_memory(&mut stream, Some(&mut data)),
                WMP_errSuccess
            );
            assert_eq!(
                (*stream).SetPos.map(|set_pos| set_pos(&mut *stream, 5)),
                Some(WMP_errSuccess)
            );

            assert_eq!(
                stream_calc_ifd_size(stream, 0, Some(&mut size)),
                WMP_errSuccess
            );
            assert_eq!(size, 0);
            assert_eq!(get_pos_ws_memory(&mut *stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 5);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn buffer_copy_ifd_compacts_little_endian_out_of_line_data() {
        let mut src = [0_u8; 64];
        let mut dst = [0_u8; 64];
        let mut ofsdst = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut src), 0, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 2, 0x0100), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 4, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 6, 5), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 10, 40), WMP_errSuccess);
            src[40..45].copy_from_slice(&[10, 11, 12, 13, 14]);

            assert_eq!(
                buffer_copy_ifd(
                    Some(&src),
                    0,
                    WMP_INTEL_ENDIAN,
                    Some(&mut dst),
                    Some(&mut ofsdst),
                ),
                WMP_errSuccess
            );
            assert_eq!(ofsdst, 2 + SIZEOF_IFD_ENTRY + 4 + 5);
            assert_eq!(&dst[0..2], &[1, 0]);
            assert_eq!(&dst[2..4], &[0, 1]);
            assert_eq!(&dst[4..6], &[WMP_typBYTE as u8, 0]);
            assert_eq!(&dst[6..10], &[5, 0, 0, 0]);
            assert_eq!(&dst[10..14], &[18, 0, 0, 0]);
            assert_eq!(&dst[14..18], &[0, 0, 0, 0]);
            assert_eq!(&dst[18..23], &[10, 11, 12, 13, 14]);
        }
    }

    #[test]
    fn buffer_copy_ifd_converts_big_endian_inline_short_values() {
        let mut src = [0_u8; 32];
        let mut dst = [0_u8; 32];
        let mut ofsdst = 0;

        unsafe {
            assert_eq!(set_bf_w_big(Some(&mut src), 0, 1), WMP_errSuccess);
            assert_eq!(set_bf_w_big(Some(&mut src), 2, 0x0100), WMP_errSuccess);
            assert_eq!(
                set_bf_w_big(Some(&mut src), 4, WMP_typSHORT),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw_big(Some(&mut src), 6, 2), WMP_errSuccess);
            src[10..14].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);

            assert_eq!(
                buffer_copy_ifd(Some(&src), 0, b'M', Some(&mut dst), Some(&mut ofsdst),),
                WMP_errSuccess
            );
            assert_eq!(ofsdst, 2 + SIZEOF_IFD_ENTRY + 4);
            assert_eq!(&dst[0..2], &[1, 0]);
            assert_eq!(&dst[2..4], &[0, 1]);
            assert_eq!(&dst[4..6], &[WMP_typSHORT as u8, 0]);
            assert_eq!(&dst[6..10], &[2, 0, 0, 0]);
            assert_eq!(&dst[10..14], &[0x22, 0x11, 0x44, 0x33]);
            assert_eq!(&dst[14..18], &[0, 0, 0, 0]);
        }
    }

    #[test]
    fn stream_copy_ifd_matches_little_endian_buffer_copy_and_restores_position() {
        let mut src = [0_u8; 96];
        let mut expected = [0_u8; 96];
        let mut dst = [0_u8; 96];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut expected_ofsdst = 0;
        let mut stream_ofsdst = 0;
        let mut pos = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut src), 0, 2), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 2, 0x0100), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 4, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 6, 5), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 10, 48), WMP_errSuccess);
            assert_eq!(
                set_bf_w(Some(&mut src), 14, WMP_tagEXIFMetadata),
                WMP_errSuccess
            );
            assert_eq!(set_bf_w(Some(&mut src), 16, WMP_typLONG), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 18, 1), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 22, 32), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 32, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 34, 0x0200), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 36, WMP_typBYTE), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 38, 6), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 42, 60), WMP_errSuccess);
            src[48..53].copy_from_slice(&[10, 11, 12, 13, 14]);
            src[60..66].copy_from_slice(&[20, 21, 22, 23, 24, 25]);

            assert_eq!(
                buffer_copy_ifd(
                    Some(&src),
                    0,
                    WMP_INTEL_ENDIAN,
                    Some(&mut expected),
                    Some(&mut expected_ofsdst),
                ),
                WMP_errSuccess
            );

            assert_eq!(
                create_ws_memory(&mut stream, Some(&mut src)),
                WMP_errSuccess
            );
            assert_eq!(
                (*stream).SetPos.map(|set_pos| set_pos(&mut *stream, 9)),
                Some(WMP_errSuccess)
            );
            assert_eq!(
                stream_copy_ifd(stream, 0, Some(&mut dst), Some(&mut stream_ofsdst),),
                WMP_errSuccess
            );
            assert_eq!(stream_ofsdst, expected_ofsdst);
            assert_eq!(
                &dst[..stream_ofsdst as usize],
                &expected[..expected_ofsdst as usize]
            );
            assert_eq!(get_pos_ws_memory(&mut *stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 9);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn stream_copy_ifd_restores_position_and_masks_invalid_type_like_c_cleanup() {
        let mut src = [0_u8; 32];
        let mut dst = [0_u8; 32];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut ofsdst = 123;
        let mut pos = 0;

        unsafe {
            assert_eq!(set_bf_w(Some(&mut src), 0, 1), WMP_errSuccess);
            assert_eq!(set_bf_w(Some(&mut src), 2, 0x0100), WMP_errSuccess);
            assert_eq!(
                set_bf_w(Some(&mut src), 4, IFD_ENTRY_TYPE_SIZES.len() as u16),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw(Some(&mut src), 6, 1), WMP_errSuccess);
            assert_eq!(set_bf_dw(Some(&mut src), 10, 0), WMP_errSuccess);

            assert_eq!(
                create_ws_memory(&mut stream, Some(&mut src)),
                WMP_errSuccess
            );
            assert_eq!(
                (*stream).SetPos.map(|set_pos| set_pos(&mut *stream, 5)),
                Some(WMP_errSuccess)
            );

            assert_eq!(
                stream_copy_ifd(stream, 0, Some(&mut dst), Some(&mut ofsdst),),
                WMP_errSuccess
            );
            assert_eq!(ofsdst, 123);
            assert_eq!(get_pos_ws_memory(&mut *stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 5);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }
}
