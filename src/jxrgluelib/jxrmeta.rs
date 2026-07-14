// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::windowsmediaphoto::WMPStream;
use crate::jxrgluelib::jxrglue::{pk_alloc, pk_free};
use crate::{
    CccOpaque, CccTodo, WMP_errBufferOverflow, WMP_errFail, WMP_errInvalidParameter,
    WMP_errNotYetImplemented, WMP_errSuccess, ERR, U16, U32, U8,
};

pub const WMP_INTEL_ENDIAN: U8 = b'I';
pub const SIZEOF_IFD_ENTRY: U32 = 12;
pub const IFD_ENTRY_TYPE_SIZES: [U32; 13] = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8];

pub const WMP_tagEXIFMetadata: U16 = 0x8769;
pub const WMP_tagGPSInfoMetadata: U16 = 0x8825;
pub const WMP_tagInteroperabilityIFD: U16 = 0xa005;
pub const WMP_tagDocumentName: U16 = 0x010d;
pub const WMP_tagImageDescription: U16 = 0x010e;
pub const WMP_tagCameraMake: U16 = 0x010f;
pub const WMP_tagCameraModel: U16 = 0x0110;
pub const WMP_tagPageName: U16 = 0x011d;
pub const WMP_tagPageNumber: U16 = 0x0129;
pub const WMP_tagSoftware: U16 = 0x0131;
pub const WMP_tagDateTime: U16 = 0x0132;
pub const WMP_tagArtist: U16 = 0x013b;
pub const WMP_tagHostComputer: U16 = 0x013c;
pub const WMP_tagXMPMetadata: U16 = 0x02bc;
pub const WMP_tagRatingStars: U16 = 0x4746;
pub const WMP_tagRatingValue: U16 = 0x4749;
pub const WMP_tagCopyright: U16 = 0x8298;
pub const WMP_tagIPTCNAAMetadata: U16 = 0x83bb;
pub const WMP_tagPhotoshopMetadata: U16 = 0x8649;
pub const WMP_tagIccProfile: U16 = 0x8773;
pub const WMP_tagCaption: U16 = 0x9c9b;
pub const WMP_tagPixelFormat: U16 = 0xbc01;
pub const WMP_tagTransformation: U16 = 0xbc02;
pub const WMP_tagCompression: U16 = 0xbc03;
pub const WMP_tagImageType: U16 = 0xbc04;
pub const WMP_tagImageWidth: U16 = 0xbc80;
pub const WMP_tagImageHeight: U16 = 0xbc81;
pub const WMP_tagWidthResolution: U16 = 0xbc82;
pub const WMP_tagHeightResolution: U16 = 0xbc83;
pub const WMP_tagImageOffset: U16 = 0xbcc0;
pub const WMP_tagImageByteCount: U16 = 0xbcc1;
pub const WMP_tagAlphaOffset: U16 = 0xbcc2;
pub const WMP_tagAlphaByteCount: U16 = 0xbcc3;
pub const WMP_tagImageDataDiscard: U16 = 0xbcc4;
pub const WMP_tagAlphaDataDiscard: U16 = 0xbcc5;
pub const WMP_valCompression: U16 = 0xbc;
pub const WMP_valWMPhotoID: U16 = WMP_valCompression;

pub const WMP_typBYTE: U16 = 1;
pub const WMP_typASCII: U16 = 2;
pub const WMP_typSHORT: U16 = 3;
pub const WMP_typLONG: U16 = 4;
pub const WMP_typRATIONAL: U16 = 5;
pub const WMP_typSBYTE: U16 = 6;
pub const WMP_typUNDEFINED: U16 = 7;
pub const WMP_typSSHORT: U16 = 8;
pub const WMP_typSLONG: U16 = 9;
pub const WMP_typSRATIONAL: U16 = 10;
pub const WMP_typFLOAT: U16 = 11;
pub const WMP_typDOUBLE: U16 = 12;

pub type DPKVARTYPE = i32;

pub const DPKVT_EMPTY: DPKVARTYPE = 0;
pub const DPKVT_UI1: DPKVARTYPE = 17;
pub const DPKVT_UI2: DPKVARTYPE = 18;
pub const DPKVT_UI4: DPKVARTYPE = 19;
pub const DPKVT_LPSTR: DPKVARTYPE = 30;
pub const DPKVT_LPWSTR: DPKVARTYPE = 31;
pub const DPKVT_BYREF: DPKVARTYPE = 0x4000;

#[repr(C)]
#[derive(Copy, Clone)]
pub union DPKPROPVARIANTVT {
    pub bVal: U8,
    pub uiVal: U16,
    pub ulVal: U32,
    pub pszVal: *mut libc::c_char,
    pub pwszVal: *mut U16,
    pub pbVal: *mut U8,
}

/// Original struct: `DPKPROPVARIANT` at `original/jxrlib/jxrgluelib/JXRMeta.h:128`.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DPKPROPVARIANT {
    pub vt: DPKVARTYPE,
    pub VT: DPKPROPVARIANTVT,
}

impl std::fmt::Debug for DPKPROPVARIANT {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DPKPROPVARIANT")
            .field("vt", &self.vt)
            .finish_non_exhaustive()
    }
}

impl Default for DPKPROPVARIANT {
    fn default() -> Self {
        Self {
            vt: DPKVT_EMPTY,
            VT: DPKPROPVARIANTVT { ulVal: 0 },
        }
    }
}

/// Original struct: `DESCRIPTIVEMETADATA` at `original/jxrlib/jxrgluelib/JXRMeta.h:142`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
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
    pub uTag: U16,
    pub uType: U16,
    pub uCount: U32,
    pub uValueOrOffset: U32,
}

/// Original struct: `tagWmpDEMisc` at `original/jxrlib/jxrgluelib/JXRMeta.h:168`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagWmpDEMisc {
    pub uImageOffset: U32,
    pub uImageByteCount: U32,
    pub uAlphaOffset: U32,
    pub uAlphaByteCount: U32,
    pub uOffPixelFormat: U32,
    pub uOffImageByteCount: U32,
    pub uOffAlphaOffset: U32,
    pub uOffAlphaByteCount: U32,
    pub uColorProfileOffset: U32,
    pub uColorProfileByteCount: U32,
    pub uXMPMetadataOffset: U32,
    pub uXMPMetadataByteCount: U32,
    pub uEXIFMetadataOffset: U32,
    pub uEXIFMetadataByteCount: U32,
    pub uGPSInfoMetadataOffset: U32,
    pub uGPSInfoMetadataByteCount: U32,
    pub uIPTCNAAMetadataOffset: U32,
    pub uIPTCNAAMetadataByteCount: U32,
    pub uPhotoshopMetadataOffset: U32,
    pub uPhotoshopMetadataByteCount: U32,
    pub uDescMetadataOffset: U32,
    pub uDescMetadataByteCount: U32,
}

/// Original function: `getbfcpy` at `original/jxrlib/jxrgluelib/JXRMeta.c:38`.
pub unsafe fn get_bf_cpy(pbdest: *mut U8, pb: *const U8, cb: usize, ofs: usize, n: U32) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(n as usize) > cb {
        return WMP_errBufferOverflow;
    }
    std::ptr::copy_nonoverlapping(pb.add(ofs), pbdest, n as usize);
    err
}

/// Original function: `getbfw` at `original/jxrlib/jxrgluelib/JXRMeta.c:49`.
pub unsafe fn get_bf_w(pb: *const U8, cb: usize, ofs: usize, pw: *mut U16) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U16>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pw = (*pb.add(ofs) as U16) + ((*pb.add(ofs + 1) as U16) << 8);
    err
}

/// Original function: `getbfdw` at `original/jxrlib/jxrgluelib/JXRMeta.c:60`.
pub unsafe fn get_bf_dw(pb: *const U8, cb: usize, ofs: usize, pdw: *mut U32) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U32>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pdw = (*pb.add(ofs) as U32)
        + ((*pb.add(ofs + 1) as U32) << 8)
        + ((*pb.add(ofs + 2) as U32) << 16)
        + ((*pb.add(ofs + 3) as U32) << 24);
    err
}

/// Original function: `getbfwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:71`.
pub unsafe fn get_bf_w_big(pb: *const U8, cb: usize, ofs: usize, pw: *mut U16) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U16>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pw = (*pb.add(ofs + 1) as U16) + ((*pb.add(ofs) as U16) << 8);
    err
}

/// Original function: `getbfdwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:82`.
pub unsafe fn get_bf_dw_big(pb: *const U8, cb: usize, ofs: usize, pdw: *mut U32) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U32>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pdw = (*pb.add(ofs + 3) as U32)
        + ((*pb.add(ofs + 2) as U32) << 8)
        + ((*pb.add(ofs + 1) as U32) << 16)
        + ((*pb.add(ofs) as U32) << 24);
    err
}

/// Original function: `getbfwe` at `original/jxrlib/jxrgluelib/JXRMeta.c:93`.
pub unsafe fn get_bf_w_e(pb: *const U8, cb: usize, ofs: usize, pw: *mut U16, endian: U8) -> ERR {
    if endian == WMP_INTEL_ENDIAN {
        get_bf_w(pb, cb, ofs, pw)
    } else {
        get_bf_w_big(pb, cb, ofs, pw)
    }
}

/// Original function: `getbfdwe` at `original/jxrlib/jxrgluelib/JXRMeta.c:103`.
pub unsafe fn get_bf_dw_e(pb: *const U8, cb: usize, ofs: usize, pdw: *mut U32, endian: U8) -> ERR {
    if endian == WMP_INTEL_ENDIAN {
        get_bf_dw(pb, cb, ofs, pdw)
    } else {
        get_bf_dw_big(pb, cb, ofs, pdw)
    }
}

/// Original function: `setbfcpy` at `original/jxrlib/jxrgluelib/JXRMeta.c:113`.
pub unsafe fn set_bf_cpy(
    pb: *mut U8,
    cb: usize,
    ofs: usize,
    pbset: *const U8,
    cbset: usize,
) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(cbset) > cb {
        return WMP_errBufferOverflow;
    }
    std::ptr::copy_nonoverlapping(pbset, pb.add(ofs), cbset);
    err
}

/// Original function: `setbfw` at `original/jxrlib/jxrgluelib/JXRMeta.c:124`.
pub unsafe fn set_bf_w(pb: *mut U8, cb: usize, ofs: usize, dw: U16) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U16>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pb.add(ofs) = dw as U8;
    *pb.add(ofs + 1) = (dw >> 8) as U8;
    err
}

/// Original function: `setbfdw` at `original/jxrlib/jxrgluelib/JXRMeta.c:136`.
pub unsafe fn set_bf_dw(pb: *mut U8, cb: usize, ofs: usize, dw: U32) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U32>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pb.add(ofs) = dw as U8;
    *pb.add(ofs + 1) = (dw >> 8) as U8;
    *pb.add(ofs + 2) = (dw >> 16) as U8;
    *pb.add(ofs + 3) = (dw >> 24) as U8;
    err
}

/// Original function: `setbfwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:150`.
pub unsafe fn set_bf_w_big(pb: *mut U8, cb: usize, ofs: usize, dw: U16) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U16>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pb.add(ofs + 1) = dw as U8;
    *pb.add(ofs) = (dw >> 8) as U8;
    err
}

/// Original function: `setbfdwbig` at `original/jxrlib/jxrgluelib/JXRMeta.c:162`.
pub unsafe fn set_bf_dw_big(pb: *mut U8, cb: usize, ofs: usize, dw: U32) -> ERR {
    let err = WMP_errSuccess;
    if ofs.wrapping_add(std::mem::size_of::<U32>()) > cb {
        return WMP_errBufferOverflow;
    }
    *pb.add(ofs + 3) = dw as U8;
    *pb.add(ofs + 2) = (dw >> 8) as U8;
    *pb.add(ofs + 1) = (dw >> 16) as U8;
    *pb.add(ofs) = (dw >> 24) as U8;
    err
}

/// Original function: `BufferCalcIFDSize` at `original/jxrlib/jxrgluelib/JXRMeta.c:186`.
pub unsafe fn buffer_calc_ifd_size(
    pbdata: *const U8,
    cbdata: usize,
    ofsifd: U32,
    endian: U8,
    pcbifd: *mut U32,
) -> ERR {
    let mut cDir: U16 = 0;
    let mut cbEXIFIFD: U32 = 0;
    let mut cbGPSInfoIFD: U32 = 0;
    let mut cbInteroperabilityIFD: U32 = 0;

    *pcbifd = 0;
    let mut err = get_bf_w_e(pbdata, cbdata, ofsifd as usize, &mut cDir, endian);
    if err < 0 {
        return err;
    }

    let mut cbifd = (std::mem::size_of::<U16>() as U32)
        .wrapping_add((cDir as U32).wrapping_mul(SIZEOF_IFD_ENTRY))
        .wrapping_add(std::mem::size_of::<U32>() as U32);
    let mut ofsdir = ofsifd.wrapping_add(std::mem::size_of::<U16>() as U32);
    let mut i: U16 = 0;
    while i < cDir {
        let mut tag: U16 = 0;
        let mut type_: U16 = 0;
        let mut count: U32 = 0;
        let mut value: U32 = 0;

        err = get_bf_w_e(pbdata, cbdata, ofsdir as usize, &mut tag, endian);
        if err < 0 {
            return err;
        }
        err = get_bf_w_e(
            pbdata,
            cbdata,
            ofsdir.wrapping_add(std::mem::size_of::<U16>() as U32) as usize,
            &mut type_,
            endian,
        );
        if err < 0 {
            return err;
        }
        err = get_bf_dw_e(
            pbdata,
            cbdata,
            ofsdir.wrapping_add(2 * std::mem::size_of::<U16>() as U32) as usize,
            &mut count,
            endian,
        );
        if err < 0 {
            return err;
        }
        err = get_bf_dw_e(
            pbdata,
            cbdata,
            ofsdir
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            &mut value,
            endian,
        );
        if err < 0 {
            return err;
        }
        if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
            return WMP_errFail;
        }

        if tag == WMP_tagEXIFMetadata {
            err = buffer_calc_ifd_size(pbdata, cbdata, value, endian, &mut cbEXIFIFD);
            if err < 0 {
                return err;
            }
        } else if tag == WMP_tagGPSInfoMetadata {
            err = buffer_calc_ifd_size(pbdata, cbdata, value, endian, &mut cbGPSInfoIFD);
            if err < 0 {
                return err;
            }
        } else if tag == WMP_tagInteroperabilityIFD {
            err = buffer_calc_ifd_size(pbdata, cbdata, value, endian, &mut cbInteroperabilityIFD);
            if err < 0 {
                return err;
            }
        } else {
            let datasize = IFD_ENTRY_TYPE_SIZES[type_ as usize].wrapping_mul(count);
            if datasize > 4 {
                cbifd = cbifd.wrapping_add(datasize);
            }
        }
        ofsdir = ofsdir.wrapping_add(SIZEOF_IFD_ENTRY);
        i = i.wrapping_add(1);
    }
    if cbEXIFIFD != 0 {
        cbifd = cbifd.wrapping_add(cbifd & 1).wrapping_add(cbEXIFIFD);
    }
    if cbGPSInfoIFD != 0 {
        cbifd = cbifd.wrapping_add(cbifd & 1).wrapping_add(cbGPSInfoIFD);
    }
    if cbInteroperabilityIFD != 0 {
        cbifd = cbifd
            .wrapping_add(cbifd & 1)
            .wrapping_add(cbInteroperabilityIFD);
    }

    *pcbifd = cbifd;
    err
}

/// Original function: `StreamCalcIFDSize` at `original/jxrlib/jxrgluelib/JXRMeta.c:249`.
pub unsafe fn stream_calc_ifd_size(pWS: *mut WMPStream, uIFDOfs: U32, pcbifd: *mut U32) -> ERR {
    let mut offCurPos: usize = 0;
    let mut err: ERR;
    let mut cDir: U16 = 0;
    let mut cbEXIFIFD: U32 = 0;
    let mut cbGPSInfoIFD: U32 = 0;
    let mut cbInteroperabilityIFD: U32 = 0;

    *pcbifd = 0;
    err = ((*pWS).GetPos.unwrap_unchecked())(pWS, &mut offCurPos);
    if err < 0 {
        return err;
    }

    err = get_u_short(pWS, uIFDOfs as usize, &mut cDir);
    if err < 0 {
        err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
        return err;
    }
    let mut cbifd = (std::mem::size_of::<U16>() as U32)
        .wrapping_add((cDir as U32).wrapping_mul(SIZEOF_IFD_ENTRY))
        .wrapping_add(std::mem::size_of::<U32>() as U32);
    let mut ofsdir = uIFDOfs.wrapping_add(std::mem::size_of::<U16>() as U32);
    let mut i: U32 = 0;
    while i < cDir as U32 {
        let mut tag: U16 = 0;
        let mut type_: U16 = 0;
        let mut count: U32 = 0;
        let mut value: U32 = 0;

        err = get_u_short(pWS, ofsdir as usize, &mut tag);
        if err < 0 {
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
            return err;
        }
        err = get_u_short(
            pWS,
            ofsdir.wrapping_add(std::mem::size_of::<U16>() as U32) as usize,
            &mut type_,
        );
        if err < 0 {
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
            return err;
        }
        err = get_u_long(
            pWS,
            ofsdir.wrapping_add(2 * std::mem::size_of::<U16>() as U32) as usize,
            &mut count,
        );
        if err < 0 {
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
            return err;
        }
        err = get_u_long(
            pWS,
            ofsdir
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            &mut value,
        );
        if err < 0 {
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
            return err;
        }
        if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
            err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
            return err;
        }

        if tag == WMP_tagEXIFMetadata {
            err = stream_calc_ifd_size(pWS, value, &mut cbEXIFIFD);
            if err < 0 {
                err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
                return err;
            }
        } else if tag == WMP_tagGPSInfoMetadata {
            err = stream_calc_ifd_size(pWS, value, &mut cbGPSInfoIFD);
            if err < 0 {
                err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
                return err;
            }
        } else if tag == WMP_tagInteroperabilityIFD {
            err = stream_calc_ifd_size(pWS, value, &mut cbInteroperabilityIFD);
            if err < 0 {
                err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
                return err;
            }
        } else {
            let datasize = IFD_ENTRY_TYPE_SIZES[type_ as usize].wrapping_mul(count);
            if datasize > 4 {
                cbifd = cbifd.wrapping_add(datasize);
            }
        }
        ofsdir = ofsdir.wrapping_add(SIZEOF_IFD_ENTRY);
        i = i.wrapping_add(1);
    }
    if cbEXIFIFD != 0 {
        cbifd = cbifd.wrapping_add(cbifd & 1).wrapping_add(cbEXIFIFD);
    }
    if cbGPSInfoIFD != 0 {
        cbifd = cbifd.wrapping_add(cbifd & 1).wrapping_add(cbGPSInfoIFD);
    }
    if cbInteroperabilityIFD != 0 {
        cbifd = cbifd
            .wrapping_add(cbifd & 1)
            .wrapping_add(cbInteroperabilityIFD);
    }
    *pcbifd = cbifd;

    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
    err
}

/// Original function: `BufferCopyIFD` at `original/jxrlib/jxrgluelib/JXRMeta.c:322`.
pub unsafe fn buffer_copy_ifd(
    pbsrc: *const U8,
    cbsrc: U32,
    ofssrc: U32,
    endian: U8,
    pbdst: *mut U8,
    cbdst: U32,
    pofsdst: *mut U32,
) -> ERR {
    let mut err: ERR;
    let mut cDir: U16 = 0;
    let mut ofsEXIFIFDEntry: U16 = 0;
    let mut ofsGPSInfoIFDEntry: U16 = 0;
    let mut ofsInteroperabilityIFDEntry: U16 = 0;
    let mut ofsEXIFIFD: U32 = 0;
    let mut ofsGPSInfoIFD: U32 = 0;
    let mut ofsInteroperabilityIFD: U32 = 0;
    let ofsdst = *pofsdst;

    err = get_bf_w_e(pbsrc, cbsrc as usize, ofssrc as usize, &mut cDir, endian);
    if err < 0 {
        return err;
    }
    err = set_bf_w(pbdst, cbdst as usize, ofsdst as usize, cDir);
    if err < 0 {
        return err;
    }
    let ofsnextifd = ofsdst
        .wrapping_add(std::mem::size_of::<U16>() as U32)
        .wrapping_add(SIZEOF_IFD_ENTRY.wrapping_mul(cDir as U32));
    let mut ofsdstnextdata = ofsnextifd.wrapping_add(std::mem::size_of::<U32>() as U32);

    let mut ofssrcdir = ofssrc.wrapping_add(std::mem::size_of::<U16>() as U32);
    let mut ofsdstdir = ofsdst.wrapping_add(std::mem::size_of::<U16>() as U32);
    let mut i: U16 = 0;
    while i < cDir {
        let mut tag: U16 = 0;
        let mut type_: U16 = 0;
        let mut count: U32 = 0;
        let mut value: U32 = 0;

        err = get_bf_w_e(pbsrc, cbsrc as usize, ofssrcdir as usize, &mut tag, endian);
        if err < 0 {
            return err;
        }
        err = set_bf_w(pbdst, cbdst as usize, ofsdstdir as usize, tag);
        if err < 0 {
            return err;
        }

        err = get_bf_w_e(
            pbsrc,
            cbsrc as usize,
            ofssrcdir.wrapping_add(std::mem::size_of::<U16>() as U32) as usize,
            &mut type_,
            endian,
        );
        if err < 0 {
            return err;
        }
        err = set_bf_w(
            pbdst,
            cbdst as usize,
            ofsdstdir.wrapping_add(std::mem::size_of::<U16>() as U32) as usize,
            type_,
        );
        if err < 0 {
            return err;
        }

        err = get_bf_dw_e(
            pbsrc,
            cbsrc as usize,
            ofssrcdir.wrapping_add(2 * std::mem::size_of::<U16>() as U32) as usize,
            &mut count,
            endian,
        );
        if err < 0 {
            return err;
        }
        err = set_bf_dw(
            pbdst,
            cbdst as usize,
            ofsdstdir.wrapping_add(2 * std::mem::size_of::<U16>() as U32) as usize,
            count,
        );
        if err < 0 {
            return err;
        }

        err = get_bf_dw_e(
            pbsrc,
            cbsrc as usize,
            ofssrcdir
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            &mut value,
            endian,
        );
        if err < 0 {
            return err;
        }
        err = set_bf_dw(
            pbdst,
            cbdst as usize,
            ofsdstdir
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            0,
        );
        if err < 0 {
            return err;
        }

        if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
            return WMP_errFail;
        }
        if tag == WMP_tagEXIFMetadata {
            ofsEXIFIFDEntry = ofsdstdir as U16;
            ofsEXIFIFD = value;
        } else if tag == WMP_tagGPSInfoMetadata {
            ofsGPSInfoIFDEntry = ofsdstdir as U16;
            ofsGPSInfoIFD = value;
        } else if tag == WMP_tagInteroperabilityIFD {
            ofsInteroperabilityIFDEntry = ofsdstdir as U16;
            ofsInteroperabilityIFD = value;
        } else {
            let mut ofsdstdata = ofsdstdir
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32);
            let mut ofssrcdata = ofssrcdir
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32);
            let mut size = count.wrapping_mul(IFD_ENTRY_TYPE_SIZES[type_ as usize]);
            if size > 4 {
                ofssrcdata = value;
                err = set_bf_dw(pbdst, cbdst as usize, ofsdstdata as usize, ofsdstnextdata);
                if err < 0 {
                    return err;
                }
                ofsdstdata = ofsdstnextdata;
                ofsdstnextdata = ofsdstnextdata.wrapping_add(size);
            }
            if ofssrcdata.wrapping_add(size) > cbsrc || ofsdstdata.wrapping_add(size) > cbdst {
                return WMP_errBufferOverflow;
            }
            if size == count || endian == WMP_INTEL_ENDIAN {
                std::ptr::copy_nonoverlapping(
                    pbsrc.add(ofssrcdata as usize),
                    pbdst.add(ofsdstdata as usize),
                    size as usize,
                );
            } else {
                let mut j: U32 = 0;

                match IFD_ENTRY_TYPE_SIZES[type_ as usize] {
                    2 => {
                        while j < count {
                            let mut w: U16 = 0;
                            let _ = get_bf_w_big(
                                pbsrc,
                                cbsrc as usize,
                                ofssrcdata
                                    .wrapping_add(j.wrapping_mul(std::mem::size_of::<U16>() as U32))
                                    as usize,
                                &mut w,
                            );
                            let _ = set_bf_w(
                                pbdst,
                                cbdst as usize,
                                ofsdstdata
                                    .wrapping_add(j.wrapping_mul(std::mem::size_of::<U16>() as U32))
                                    as usize,
                                w,
                            );
                            j = j.wrapping_add(1);
                        }
                    }
                    8 => {
                        if type_ == WMP_typDOUBLE {
                            while j < count {
                                let mut dwlo: U32 = 0;
                                let mut dwhi: U32 = 0;
                                let _ = get_bf_dw_big(
                                    pbsrc,
                                    cbsrc as usize,
                                    ofssrcdata.wrapping_add(j.wrapping_mul(8)) as usize,
                                    &mut dwhi,
                                );
                                let _ = get_bf_dw_big(
                                    pbsrc,
                                    cbsrc as usize,
                                    ofssrcdata
                                        .wrapping_add(j.wrapping_mul(8))
                                        .wrapping_add(std::mem::size_of::<U32>() as U32)
                                        as usize,
                                    &mut dwlo,
                                );
                                let _ = set_bf_dw(
                                    pbdst,
                                    cbdst as usize,
                                    ofsdstdata.wrapping_add(j.wrapping_mul(8)) as usize,
                                    dwlo,
                                );
                                let _ = set_bf_dw(
                                    pbdst,
                                    cbdst as usize,
                                    ofsdstdata
                                        .wrapping_add(j.wrapping_mul(8))
                                        .wrapping_add(std::mem::size_of::<U32>() as U32)
                                        as usize,
                                    dwhi,
                                );
                                j = j.wrapping_add(1);
                            }
                        } else {
                            size = count.wrapping_mul(2);
                            while j < size {
                                let mut dw: U32 = 0;
                                let _ = get_bf_dw_big(
                                    pbsrc,
                                    cbsrc as usize,
                                    ofssrcdata.wrapping_add(
                                        j.wrapping_mul(std::mem::size_of::<U32>() as U32),
                                    ) as usize,
                                    &mut dw,
                                );
                                let _ = set_bf_dw(
                                    pbdst,
                                    cbdst as usize,
                                    ofsdstdata.wrapping_add(
                                        j.wrapping_mul(std::mem::size_of::<U32>() as U32),
                                    ) as usize,
                                    dw,
                                );
                                j = j.wrapping_add(1);
                            }
                        }
                    }
                    4 => {
                        while j < count {
                            let mut dw: U32 = 0;
                            let _ = get_bf_dw_big(
                                pbsrc,
                                cbsrc as usize,
                                ofssrcdata
                                    .wrapping_add(j.wrapping_mul(std::mem::size_of::<U32>() as U32))
                                    as usize,
                                &mut dw,
                            );
                            let _ = set_bf_dw(
                                pbdst,
                                cbdst as usize,
                                ofsdstdata
                                    .wrapping_add(j.wrapping_mul(std::mem::size_of::<U32>() as U32))
                                    as usize,
                                dw,
                            );
                            j = j.wrapping_add(1);
                        }
                    }
                    _ => {}
                }
            }
        }
        ofssrcdir = ofssrcdir.wrapping_add(SIZEOF_IFD_ENTRY);
        ofsdstdir = ofsdstdir.wrapping_add(SIZEOF_IFD_ENTRY);
        i = i.wrapping_add(1);
    }
    err = set_bf_dw(pbdst, cbdst as usize, ofsnextifd as usize, 0);
    if err < 0 {
        return err;
    }

    if ofsEXIFIFDEntry != 0 {
        ofsdstnextdata = ofsdstnextdata.wrapping_add(ofsdstnextdata & 1);
        err = set_bf_dw(
            pbdst,
            cbdst as usize,
            (ofsEXIFIFDEntry as U32)
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
        err = buffer_copy_ifd(
            pbsrc,
            cbsrc,
            ofsEXIFIFD,
            endian,
            pbdst,
            cbdst,
            &mut ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
    }
    if ofsGPSInfoIFDEntry != 0 {
        ofsdstnextdata = ofsdstnextdata.wrapping_add(ofsdstnextdata & 1);
        err = set_bf_dw(
            pbdst,
            cbdst as usize,
            (ofsGPSInfoIFDEntry as U32)
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
        err = buffer_copy_ifd(
            pbsrc,
            cbsrc,
            ofsGPSInfoIFD,
            endian,
            pbdst,
            cbdst,
            &mut ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
    }
    if ofsInteroperabilityIFDEntry != 0 {
        ofsdstnextdata = ofsdstnextdata.wrapping_add(ofsdstnextdata & 1);
        err = set_bf_dw(
            pbdst,
            cbdst as usize,
            (ofsInteroperabilityIFDEntry as U32)
                .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
            ofsdstnextdata,
        );
        if err < 0 {
            return err;
        }
        err = buffer_copy_ifd(
            pbsrc,
            cbsrc,
            ofsInteroperabilityIFD,
            endian,
            pbdst,
            cbdst,
            &mut ofsdstnextdata,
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
    ofssrc: U32,
    pbdst: *mut U8,
    cbdst: U32,
    pofsdst: *mut U32,
) -> ERR {
    let mut offCurPos: usize = 0;
    let mut err: ERR;
    let mut cDir: U16 = 0;
    let mut ofsEXIFIFDEntry: U16 = 0;
    let mut ofsGPSInfoIFDEntry: U16 = 0;
    let mut ofsInteroperabilityIFDEntry: U16 = 0;
    let mut ofsEXIFIFD: U32 = 0;
    let mut ofsGPSInfoIFD: U32 = 0;
    let mut ofsInteroperabilityIFD: U32 = 0;
    let ofsdst = *pofsdst;

    err = ((*pWS).GetPos.unwrap_unchecked())(pWS, &mut offCurPos);
    if err < 0 {
        return err;
    }

    'cleanup: loop {
        err = get_u_short(pWS, ofssrc as usize, &mut cDir);
        if err < 0 {
            break 'cleanup;
        }
        err = set_bf_w(pbdst, cbdst as usize, ofsdst as usize, cDir);
        if err < 0 {
            break 'cleanup;
        }

        let ofsnextifd = ofsdst
            .wrapping_add(std::mem::size_of::<U16>() as U32)
            .wrapping_add(SIZEOF_IFD_ENTRY.wrapping_mul(cDir as U32));
        let mut ofsdstnextdata = ofsnextifd.wrapping_add(std::mem::size_of::<U32>() as U32);

        let mut ofssrcdir = ofssrc.wrapping_add(std::mem::size_of::<U16>() as U32);
        let mut ofsdstdir = ofsdst.wrapping_add(std::mem::size_of::<U16>() as U32);
        let mut i: U16 = 0;
        while i < cDir {
            let mut tag: U16 = 0;
            let mut type_: U16 = 0;
            let mut count: U32 = 0;
            let mut value: U32 = 0;

            err = get_u_short(pWS, ofssrcdir as usize, &mut tag);
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_w(pbdst, cbdst as usize, ofsdstdir as usize, tag);
            if err < 0 {
                break 'cleanup;
            }

            err = get_u_short(
                pWS,
                ofssrcdir.wrapping_add(std::mem::size_of::<U16>() as U32) as usize,
                &mut type_,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_w(
                pbdst,
                cbdst as usize,
                ofsdstdir.wrapping_add(std::mem::size_of::<U16>() as U32) as usize,
                type_,
            );
            if err < 0 {
                break 'cleanup;
            }

            err = get_u_long(
                pWS,
                ofssrcdir.wrapping_add(2 * std::mem::size_of::<U16>() as U32) as usize,
                &mut count,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_dw(
                pbdst,
                cbdst as usize,
                ofsdstdir.wrapping_add(2 * std::mem::size_of::<U16>() as U32) as usize,
                count,
            );
            if err < 0 {
                break 'cleanup;
            }

            err = get_u_long(
                pWS,
                ofssrcdir
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
                &mut value,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = set_bf_dw(
                pbdst,
                cbdst as usize,
                ofsdstdir
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
                0,
            );
            if err < 0 {
                break 'cleanup;
            }

            if type_ == 0 || type_ as usize >= IFD_ENTRY_TYPE_SIZES.len() {
                break 'cleanup;
            }
            if tag == WMP_tagEXIFMetadata {
                ofsEXIFIFDEntry = ofsdstdir as U16;
                ofsEXIFIFD = value;
            } else if tag == WMP_tagGPSInfoMetadata {
                ofsGPSInfoIFDEntry = ofsdstdir as U16;
                ofsGPSInfoIFD = value;
            } else if tag == WMP_tagInteroperabilityIFD {
                ofsInteroperabilityIFDEntry = ofsdstdir as U16;
                ofsInteroperabilityIFD = value;
            } else {
                let mut ofsdstdata = ofsdstdir
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32);
                let mut ofssrcdata = ofssrcdir
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32);
                let size = count.wrapping_mul(IFD_ENTRY_TYPE_SIZES[type_ as usize]);
                if size > 4 {
                    ofssrcdata = value;
                    err = set_bf_dw(pbdst, cbdst as usize, ofsdstdata as usize, ofsdstnextdata);
                    if err < 0 {
                        break 'cleanup;
                    }
                    ofsdstdata = ofsdstnextdata;
                    ofsdstnextdata = ofsdstnextdata.wrapping_add(size);
                }
                if ofsdstdata.wrapping_add(size) > cbdst {
                    break 'cleanup;
                }
                err = ((*pWS).SetPos.unwrap_unchecked())(pWS, ofssrcdata as usize);
                if err < 0 {
                    break 'cleanup;
                }
                err = ((*pWS).Read.unwrap_unchecked())(
                    pWS,
                    pbdst.add(ofsdstdata as usize).cast::<libc::c_void>(),
                    size as usize,
                );
                if err < 0 {
                    break 'cleanup;
                }
            }
            ofssrcdir = ofssrcdir.wrapping_add(SIZEOF_IFD_ENTRY);
            ofsdstdir = ofsdstdir.wrapping_add(SIZEOF_IFD_ENTRY);
            i = i.wrapping_add(1);
        }
        err = set_bf_dw(pbdst, cbdst as usize, ofsnextifd as usize, 0);
        if err < 0 {
            break 'cleanup;
        }

        if ofsEXIFIFDEntry != 0 {
            ofsdstnextdata = ofsdstnextdata.wrapping_add(ofsdstnextdata & 1);
            err = set_bf_dw(
                pbdst,
                cbdst as usize,
                (ofsEXIFIFDEntry as U32)
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
                ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = stream_copy_ifd(pWS, ofsEXIFIFD, pbdst, cbdst, &mut ofsdstnextdata);
            if err < 0 {
                break 'cleanup;
            }
        }
        if ofsGPSInfoIFDEntry != 0 {
            ofsdstnextdata = ofsdstnextdata.wrapping_add(ofsdstnextdata & 1);
            err = set_bf_dw(
                pbdst,
                cbdst as usize,
                (ofsGPSInfoIFDEntry as U32)
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
                ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = stream_copy_ifd(pWS, ofsGPSInfoIFD, pbdst, cbdst, &mut ofsdstnextdata);
            if err < 0 {
                break 'cleanup;
            }
        }
        if ofsInteroperabilityIFDEntry != 0 {
            ofsdstnextdata = ofsdstnextdata.wrapping_add(ofsdstnextdata & 1);
            err = set_bf_dw(
                pbdst,
                cbdst as usize,
                (ofsInteroperabilityIFDEntry as U32)
                    .wrapping_add(2 * std::mem::size_of::<U16>() as U32)
                    .wrapping_add(std::mem::size_of::<U32>() as U32) as usize,
                ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
            err = stream_copy_ifd(
                pWS,
                ofsInteroperabilityIFD,
                pbdst,
                cbdst,
                &mut ofsdstnextdata,
            );
            if err < 0 {
                break 'cleanup;
            }
        }
        *pofsdst = ofsdstnextdata;
        break 'cleanup;
    }

    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offCurPos);
    err
}

/// Original function: `GetUShort` at `original/jxrlib/jxrgluelib/JXRMeta.c:590`.
pub unsafe fn get_u_short(pWS: *mut WMPStream, offPos: usize, puValue: *mut U16) -> ERR {
    let mut err: ERR;
    let mut cVal: U8 = 0;

    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
    if err < 0 {
        return err;
    }
    err = ((*pWS).Read.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of_mut!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    *puValue = cVal as U16;
    err = ((*pWS).Read.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of_mut!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    *puValue += (cVal as U16) << 8;

    err
}

/// Original function: `GetULong` at `original/jxrlib/jxrgluelib/JXRMeta.c:625`.
pub unsafe fn get_u_long(pWS: *mut WMPStream, offPos: usize, puValue: *mut U32) -> ERR {
    let mut err: ERR;
    let mut cVal: U8 = 0;

    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
    if err < 0 {
        return err;
    }
    err = ((*pWS).Read.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of_mut!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    *puValue = cVal as U32;
    err = ((*pWS).Read.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of_mut!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    *puValue += (cVal as U32) << 8;
    err = ((*pWS).Read.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of_mut!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    *puValue += (cVal as U32) << 16;
    err = ((*pWS).Read.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of_mut!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    *puValue += (cVal as U32) << 24;

    err
}

/// Original function: `PutUShort` at `original/jxrlib/jxrgluelib/JXRMeta.c:608`.
pub unsafe fn put_u_short(pWS: *mut WMPStream, offPos: usize, uValue: U16) -> ERR {
    let mut err: ERR;
    let mut cVal = uValue as U8;

    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
    if err < 0 {
        return err;
    }
    err = ((*pWS).Write.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    cVal = (uValue >> 8) as U8;
    err = ((*pWS).Write.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );

    err
}

/// Original function: `PutULong` at `original/jxrlib/jxrgluelib/JXRMeta.c:647`.
pub unsafe fn put_u_long(pWS: *mut WMPStream, offPos: usize, uValue: U32) -> ERR {
    let mut err: ERR;
    let mut cVal = uValue as U8;

    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
    if err < 0 {
        return err;
    }
    err = ((*pWS).Write.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    cVal = (uValue >> 8) as U8;
    err = ((*pWS).Write.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    cVal = (uValue >> 16) as U8;
    err = ((*pWS).Write.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );
    if err < 0 {
        return err;
    }
    cVal = (uValue >> 24) as U8;
    err = ((*pWS).Write.unwrap_unchecked())(
        pWS,
        std::ptr::addr_of!(cVal).cast::<libc::c_void>(),
        std::mem::size_of_val(&cVal),
    );

    err
}

/// Original function: `ReadBinaryData` at `original/jxrlib/jxrgluelib/JXRMeta.c:669`.
pub unsafe fn read_binary_data(
    pWS: *mut WMPStream,
    uCount: U32,
    uValue: U32,
    ppbData: *mut *mut U8,
) -> ERR {
    let mut pbData: *mut U8 = std::ptr::null_mut();

    let mut err = pk_alloc(
        std::ptr::addr_of_mut!(pbData).cast::<*mut libc::c_void>(),
        uCount.wrapping_add(2) as usize,
    );
    if err < 0 {
        return err;
    }

    if uCount <= 4 {
        let value_bytes = uValue.to_le_bytes();
        let mut i = 0;
        while i < uCount {
            *pbData.add(i as usize) = value_bytes[i as usize];
            i += 1;
        }
    } else {
        let mut offPosPrev: usize = 0;

        err = ((*pWS).GetPos.unwrap_unchecked())(pWS, std::ptr::addr_of_mut!(offPosPrev));
        if err < 0 {
            if !pbData.is_null() {
                pk_free(std::ptr::addr_of_mut!(pbData).cast::<*mut libc::c_void>());
            }
            return err;
        }
        err = ((*pWS).SetPos.unwrap_unchecked())(pWS, uValue as usize);
        if err < 0 {
            if !pbData.is_null() {
                pk_free(std::ptr::addr_of_mut!(pbData).cast::<*mut libc::c_void>());
            }
            return err;
        }
        err = ((*pWS).Read.unwrap_unchecked())(pWS, pbData.cast::<libc::c_void>(), uCount as usize);
        if err < 0 {
            if !pbData.is_null() {
                pk_free(std::ptr::addr_of_mut!(pbData).cast::<*mut libc::c_void>());
            }
            return err;
        }
        err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPosPrev);
        if err < 0 {
            if !pbData.is_null() {
                pk_free(std::ptr::addr_of_mut!(pbData).cast::<*mut libc::c_void>());
            }
            return err;
        }
    }

    *ppbData = pbData;
    err
}

/// Original function: `ReadPropvar` at `original/jxrlib/jxrgluelib/JXRMeta.c:706`.
pub unsafe fn read_propvar(
    pWS: *mut WMPStream,
    uType: U16,
    uCount: U32,
    uValue: U32,
    pvar: *mut DPKPROPVARIANT,
) -> ERR {
    std::ptr::write_bytes(pvar, 0, 1);
    if uCount == 0 {
        return WMP_errSuccess;
    }

    match uType {
        WMP_typASCII => {
            (*pvar).vt = DPKVT_LPSTR;
            let err = read_binary_data(
                pWS,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pvar).VT.pszVal).cast::<*mut U8>(),
            );
            if err < 0 {
                return err;
            }
            debug_assert_eq!(*(*pvar).VT.pszVal.add(uCount as usize - 1), 0);
            *(*pvar).VT.pszVal.add(uCount as usize) = 0;
            WMP_errSuccess
        }
        WMP_typBYTE | WMP_typUNDEFINED => {
            (*pvar).vt = DPKVT_BYREF | DPKVT_UI1;
            let err = read_binary_data(
                pWS,
                uCount,
                uValue,
                std::ptr::addr_of_mut!((*pvar).VT.pbVal),
            );
            if err < 0 {
                return err;
            }
            WMP_errSuccess
        }
        WMP_typSHORT => {
            if uCount == 1 {
                (*pvar).vt = DPKVT_UI2;
                (*pvar).VT.uiVal = (uValue & 0x0000ffff) as U16;
                WMP_errSuccess
            } else if uCount == 2 {
                (*pvar).vt = DPKVT_UI4;
                (*pvar).VT.ulVal = uValue;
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
    pWS: *mut WMPStream,
    pOffPos: *mut usize,
    pDE: *const tagWmpDE,
    mut pbData: *const U8,
    pcbDataWrittenToOffset: *mut U32,
) -> ERR {
    let mut err: ERR;
    let mut offPos = *pOffPos;

    debug_assert_ne!((*pDE).uCount, u32::MAX);
    debug_assert_ne!((*pDE).uValueOrOffset, u32::MAX);

    if !pcbDataWrittenToOffset.is_null() {
        debug_assert!(!pbData.is_null());
        *pcbDataWrittenToOffset = 0;
    }

    'cleanup: loop {
        err = put_u_short(pWS, offPos, (*pDE).uTag);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_short(pWS, offPos, (*pDE).uType);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 2;
        err = put_u_long(pWS, offPos, (*pDE).uCount);
        if err < 0 {
            break 'cleanup;
        }
        offPos += 4;

        match (*pDE).uType {
            WMP_typASCII | WMP_typUNDEFINED | WMP_typBYTE => {
                if (*pDE).uCount <= 4 {
                    let pad = [0_u8; 4];
                    err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
                    if err < 0 {
                        break 'cleanup;
                    }

                    if pbData.is_null() {
                        pbData = std::ptr::addr_of!((*pDE).uValueOrOffset).cast::<U8>();
                    }

                    err = ((*pWS).Write.unwrap_unchecked())(
                        pWS,
                        pbData.cast::<libc::c_void>(),
                        (*pDE).uCount as usize,
                    );
                    if err < 0 {
                        break 'cleanup;
                    }
                    err = ((*pWS).Write.unwrap_unchecked())(
                        pWS,
                        pad.as_ptr().cast::<libc::c_void>(),
                        (4 - (*pDE).uCount) as usize,
                    );
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;
                } else {
                    err = put_u_long(pWS, offPos, (*pDE).uValueOrOffset);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;

                    if !pbData.is_null() {
                        err =
                            ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pDE).uValueOrOffset as usize);
                        if err < 0 {
                            break 'cleanup;
                        }
                        err = ((*pWS).Write.unwrap_unchecked())(
                            pWS,
                            pbData.cast::<libc::c_void>(),
                            (*pDE).uCount as usize,
                        );
                        if err < 0 {
                            break 'cleanup;
                        }
                        err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
                        if err < 0 {
                            break 'cleanup;
                        }
                        *pcbDataWrittenToOffset = (*pDE).uCount;
                    }
                }
            }
            WMP_typSHORT => {
                if (*pDE).uCount <= 2 {
                    let mut uiShrt1 = 0;
                    let mut uiShrt2 = 0;

                    if pbData.is_null() {
                        pbData = std::ptr::addr_of!((*pDE).uValueOrOffset).cast::<U8>();
                    }

                    if (*pDE).uCount > 0 {
                        uiShrt1 = std::ptr::read_unaligned(pbData.cast::<U16>());
                    }

                    if (*pDE).uCount > 1 {
                        debug_assert!(false);
                        uiShrt2 = std::ptr::read_unaligned(pbData.add(2).cast::<U16>());
                    }

                    err = put_u_short(pWS, offPos, uiShrt1);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 2;
                    err = put_u_short(pWS, offPos, uiShrt2);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 2;
                } else {
                    debug_assert!(false);
                    err = put_u_long(pWS, offPos, (*pDE).uValueOrOffset);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;

                    if !pbData.is_null() {
                        err =
                            ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pDE).uValueOrOffset as usize);
                        if err < 0 {
                            break 'cleanup;
                        }
                        let mut i = 0;
                        while i < (*pDE).uCount {
                            let uiShort = std::ptr::read_unaligned(
                                pbData
                                    .add(i as usize * std::mem::size_of::<U16>())
                                    .cast::<U16>(),
                            );
                            err = put_u_short(pWS, offPos, uiShort);
                            if err < 0 {
                                break 'cleanup;
                            }
                            i += 1;
                        }
                        err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
                        if err < 0 {
                            break 'cleanup;
                        }
                        *pcbDataWrittenToOffset = (*pDE).uCount * std::mem::size_of::<U16>() as U32;
                    }
                }
            }
            WMP_typFLOAT | WMP_typLONG => {
                if (*pDE).uCount <= 1 {
                    if pbData.is_null() {
                        pbData = std::ptr::addr_of!((*pDE).uValueOrOffset).cast::<U8>();
                    }

                    err = put_u_long(pWS, offPos, std::ptr::read_unaligned(pbData.cast::<U32>()));
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;
                } else {
                    debug_assert!(false);
                    err = put_u_long(pWS, offPos, (*pDE).uValueOrOffset);
                    if err < 0 {
                        break 'cleanup;
                    }
                    offPos += 4;

                    if !pbData.is_null() {
                        err =
                            ((*pWS).SetPos.unwrap_unchecked())(pWS, (*pDE).uValueOrOffset as usize);
                        if err < 0 {
                            break 'cleanup;
                        }
                        let mut i = 0;
                        while i < (*pDE).uCount {
                            let uLong = std::ptr::read_unaligned(
                                pbData
                                    .add(i as usize * std::mem::size_of::<U32>())
                                    .cast::<U32>(),
                            );
                            err = put_u_long(pWS, offPos, uLong);
                            if err < 0 {
                                break 'cleanup;
                            }
                            i += 1;
                        }
                        err = ((*pWS).SetPos.unwrap_unchecked())(pWS, offPos);
                        if err < 0 {
                            break 'cleanup;
                        }
                        *pcbDataWrittenToOffset = (*pDE).uCount * std::mem::size_of::<U32>() as U32;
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

    *pOffPos = offPos;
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
            assert_eq!(
                get_bf_w(data.as_ptr(), data.len(), 1, &mut w),
                WMP_errSuccess
            );
            assert_eq!(w, 0x1234);
            assert_eq!(
                get_bf_w_big(data.as_ptr(), data.len(), 1, &mut w),
                WMP_errSuccess
            );
            assert_eq!(w, 0x3412);

            assert_eq!(
                get_bf_dw(data.as_ptr(), data.len(), 3, &mut dw),
                WMP_errSuccess
            );
            assert_eq!(dw, 0x12345678);
            assert_eq!(
                get_bf_dw_big(data.as_ptr(), data.len(), 3, &mut dw),
                WMP_errSuccess
            );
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
                get_bf_w_e(data.as_ptr(), data.len(), 0, &mut w, WMP_INTEL_ENDIAN),
                WMP_errSuccess
            );
            assert_eq!(w, 0x3344);
            assert_eq!(
                get_bf_w_e(data.as_ptr(), data.len(), 0, &mut w, b'M'),
                WMP_errSuccess
            );
            assert_eq!(w, 0x4433);

            assert_eq!(
                get_bf_dw_e(data.as_ptr(), data.len(), 0, &mut dw, WMP_INTEL_ENDIAN),
                WMP_errSuccess
            );
            assert_eq!(dw, 0x11223344);
            assert_eq!(
                get_bf_dw_e(data.as_ptr(), data.len(), 0, &mut dw, b'M'),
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
            assert_eq!(
                set_bf_cpy(data.as_mut_ptr(), data.len(), 1, src.as_ptr(), src.len()),
                WMP_errSuccess
            );
            assert_eq!(&data[1..4], &src);
            assert_eq!(
                get_bf_cpy(
                    copied.as_mut_ptr(),
                    data.as_ptr(),
                    data.len(),
                    1,
                    copied.len() as U32,
                ),
                WMP_errSuccess
            );
            assert_eq!(copied, src);

            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 4, 0x1234),
                WMP_errSuccess
            );
            assert_eq!(&data[4..6], &[0x34, 0x12]);
            assert_eq!(
                set_bf_w_big(data.as_mut_ptr(), data.len(), 4, 0x1234),
                WMP_errSuccess
            );
            assert_eq!(&data[4..6], &[0x12, 0x34]);

            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 2, 0x12345678),
                WMP_errSuccess
            );
            assert_eq!(&data[2..6], &[0x78, 0x56, 0x34, 0x12]);
            assert_eq!(
                set_bf_dw_big(data.as_mut_ptr(), data.len(), 2, 0x12345678),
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
            let data_ptr = data.as_mut_ptr();
            assert_eq!(
                get_bf_cpy(data_ptr, data_ptr, data.len(), 1, 2),
                WMP_errBufferOverflow
            );
            assert_eq!(
                get_bf_w(data.as_ptr(), data.len(), 1, &mut w),
                WMP_errBufferOverflow
            );
            assert_eq!(
                get_bf_dw(data.as_ptr(), data.len(), 0, &mut dw),
                WMP_errBufferOverflow
            );
            assert_eq!(
                set_bf_cpy(data.as_mut_ptr(), data.len(), 1, src.as_ptr(), src.len()),
                WMP_errBufferOverflow
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 1, 0),
                WMP_errBufferOverflow
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 0, 0),
                WMP_errBufferOverflow
            );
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
                create_ws_memory(&mut stream, data.as_mut_ptr().cast(), data.len()),
                WMP_errSuccess
            );
            assert_eq!(get_u_short(stream, 1, &mut word), WMP_errSuccess);
            assert_eq!(word, 0x1234);
            assert_eq!(get_u_long(stream, 3, &mut dword), WMP_errSuccess);
            assert_eq!(dword, 0x12345678);
            assert_eq!((*stream).state.buf.cbCur, 7);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
            assert!(stream.is_null());
        }
    }

    #[test]
    fn read_binary_data_copies_inline_low_bytes_and_zero_padding() {
        let mut data: *mut U8 = std::ptr::null_mut();

        unsafe {
            assert_eq!(
                read_binary_data(std::ptr::null_mut(), 3, 0x11223344, &mut data),
                WMP_errSuccess
            );
            assert!(!data.is_null());
            assert_eq!(
                std::slice::from_raw_parts(data, 5),
                &[0x44, 0x33, 0x22, 0, 0]
            );
            assert_eq!(
                pk_free(std::ptr::addr_of_mut!(data).cast::<*mut libc::c_void>()),
                WMP_errSuccess
            );
            assert!(data.is_null());
        }
    }

    #[test]
    fn read_binary_data_reads_stream_data_and_restores_position() {
        let mut backing = [0_u8, 1, 2, 10, 11, 12, 13, 14, 99];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut data: *mut U8 = std::ptr::null_mut();
        let mut pos = 0;

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 2),
                WMP_errSuccess
            );

            assert_eq!(read_binary_data(stream, 5, 3, &mut data), WMP_errSuccess);
            assert_eq!(
                std::slice::from_raw_parts(data, 7),
                &[10, 11, 12, 13, 14, 0, 0]
            );
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 2);

            assert_eq!(
                pk_free(std::ptr::addr_of_mut!(data).cast::<*mut libc::c_void>()),
                WMP_errSuccess
            );
            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn read_propvar_zero_count_clears_variant() {
        let mut var = DPKPROPVARIANT {
            vt: DPKVT_UI4,
            VT: DPKPROPVARIANTVT { ulVal: 0xabcdef01 },
        };

        unsafe {
            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typASCII, 0, 0, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DPKVT_EMPTY);
            assert_eq!(var.VT.ulVal, 0);
        }
    }

    #[test]
    fn read_propvar_ascii_uses_binary_data_and_forces_terminator() {
        let mut var = DPKPROPVARIANT {
            vt: DPKVT_EMPTY,
            VT: DPKPROPVARIANTVT { ulVal: 0 },
        };

        unsafe {
            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typASCII, 3, 0x004241, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DPKVT_LPSTR);
            assert_eq!(
                std::slice::from_raw_parts(var.VT.pszVal.cast::<U8>(), 5),
                &[b'A', b'B', 0, 0, 0]
            );

            let mut psz = var.VT.pszVal.cast::<libc::c_void>();
            assert_eq!(pk_free(&mut psz), WMP_errSuccess);
        }
    }

    #[test]
    fn read_propvar_byte_and_undefined_return_byref_bytes() {
        let mut var = DPKPROPVARIANT {
            vt: DPKVT_EMPTY,
            VT: DPKPROPVARIANTVT { ulVal: 0 },
        };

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
            assert_eq!(var.vt, DPKVT_BYREF | DPKVT_UI1);
            assert_eq!(
                std::slice::from_raw_parts(var.VT.pbVal, 6),
                &[1, 2, 3, 4, 0, 0]
            );

            let mut pb = var.VT.pbVal.cast::<libc::c_void>();
            assert_eq!(pk_free(&mut pb), WMP_errSuccess);

            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typBYTE, 1, 0x77, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DPKVT_BYREF | DPKVT_UI1);
            assert_eq!(std::slice::from_raw_parts(var.VT.pbVal, 3), &[0x77, 0, 0]);

            let mut pb = var.VT.pbVal.cast::<libc::c_void>();
            assert_eq!(pk_free(&mut pb), WMP_errSuccess);
        }
    }

    #[test]
    fn read_propvar_short_scalar_and_pair_match_original_value_rules() {
        let mut var = DPKPROPVARIANT {
            vt: DPKVT_EMPTY,
            VT: DPKPROPVARIANTVT { ulVal: 0 },
        };

        unsafe {
            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typSHORT, 1, 0x12345678, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DPKVT_UI2);
            assert_eq!(var.VT.uiVal, 0x5678);

            assert_eq!(
                read_propvar(std::ptr::null_mut(), WMP_typSHORT, 2, 0x12345678, &mut var),
                WMP_errSuccess
            );
            assert_eq!(var.vt, DPKVT_UI4);
            assert_eq!(var.VT.ulVal, 0x12345678);
        }
    }

    #[test]
    fn buffer_calc_ifd_size_counts_inline_and_out_of_line_data() {
        let mut data = [0_u8; 64];
        let mut size = 0;

        unsafe {
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 0, 2),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 4, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 6, 5),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 10, 40),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 14, 0x0101),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 16, WMP_typSHORT),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 18, 2),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 22, 0x2222),
                WMP_errSuccess
            );

            assert_eq!(
                buffer_calc_ifd_size(data.as_ptr(), data.len(), 0, WMP_INTEL_ENDIAN, &mut size),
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
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 0, 2),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 4, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 6, 5),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 10, 48),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 14, WMP_tagEXIFMetadata),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 16, WMP_typLONG),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 18, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 22, 32),
                WMP_errSuccess
            );

            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 32, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 34, 0x0200),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 36, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 38, 6),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 42, 60),
                WMP_errSuccess
            );

            assert_eq!(
                buffer_calc_ifd_size(data.as_ptr(), data.len(), 0, WMP_INTEL_ENDIAN, &mut size),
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
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 0, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(
                    data.as_mut_ptr(),
                    data.len(),
                    4,
                    IFD_ENTRY_TYPE_SIZES.len() as U16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 6, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 10, 0),
                WMP_errSuccess
            );

            assert_eq!(
                buffer_calc_ifd_size(data.as_ptr(), data.len(), 0, WMP_INTEL_ENDIAN, &mut size),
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
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 0, 2),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 4, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 6, 5),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 10, 48),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 14, WMP_tagEXIFMetadata),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 16, WMP_typLONG),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 18, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 22, 32),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 32, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 34, 0x0200),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 36, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 38, 6),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 42, 60),
                WMP_errSuccess
            );

            assert_eq!(
                buffer_calc_ifd_size(
                    data.as_ptr(),
                    data.len(),
                    0,
                    WMP_INTEL_ENDIAN,
                    &mut buffer_size
                ),
                WMP_errSuccess
            );
            assert_eq!(
                create_ws_memory(&mut stream, data.as_mut_ptr().cast(), data.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 9),
                WMP_errSuccess
            );

            assert_eq!(
                stream_calc_ifd_size(stream, 0, &mut stream_size),
                WMP_errSuccess
            );
            assert_eq!(stream_size, buffer_size);
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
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
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 0, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(data.as_mut_ptr(), data.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(
                    data.as_mut_ptr(),
                    data.len(),
                    4,
                    IFD_ENTRY_TYPE_SIZES.len() as U16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 6, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(data.as_mut_ptr(), data.len(), 10, 0),
                WMP_errSuccess
            );
            assert_eq!(
                create_ws_memory(&mut stream, data.as_mut_ptr().cast(), data.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 5),
                WMP_errSuccess
            );

            assert_eq!(stream_calc_ifd_size(stream, 0, &mut size), WMP_errSuccess);
            assert_eq!(size, 0);
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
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
            assert_eq!(set_bf_w(src.as_mut_ptr(), src.len(), 0, 1), WMP_errSuccess);
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 4, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw(src.as_mut_ptr(), src.len(), 6, 5), WMP_errSuccess);
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 10, 40),
                WMP_errSuccess
            );
            src[40..45].copy_from_slice(&[10, 11, 12, 13, 14]);

            assert_eq!(
                buffer_copy_ifd(
                    src.as_ptr(),
                    src.len() as U32,
                    0,
                    WMP_INTEL_ENDIAN,
                    dst.as_mut_ptr(),
                    dst.len() as U32,
                    &mut ofsdst,
                ),
                WMP_errSuccess
            );
            assert_eq!(ofsdst, 2 + SIZEOF_IFD_ENTRY + 4 + 5);
            assert_eq!(&dst[0..2], &[1, 0]);
            assert_eq!(&dst[2..4], &[0, 1]);
            assert_eq!(&dst[4..6], &[WMP_typBYTE as U8, 0]);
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
            assert_eq!(
                set_bf_w_big(src.as_mut_ptr(), src.len(), 0, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w_big(src.as_mut_ptr(), src.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w_big(src.as_mut_ptr(), src.len(), 4, WMP_typSHORT),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw_big(src.as_mut_ptr(), src.len(), 6, 2),
                WMP_errSuccess
            );
            src[10..14].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);

            assert_eq!(
                buffer_copy_ifd(
                    src.as_ptr(),
                    src.len() as U32,
                    0,
                    b'M',
                    dst.as_mut_ptr(),
                    dst.len() as U32,
                    &mut ofsdst,
                ),
                WMP_errSuccess
            );
            assert_eq!(ofsdst, 2 + SIZEOF_IFD_ENTRY + 4);
            assert_eq!(&dst[0..2], &[1, 0]);
            assert_eq!(&dst[2..4], &[0, 1]);
            assert_eq!(&dst[4..6], &[WMP_typSHORT as U8, 0]);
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
            assert_eq!(set_bf_w(src.as_mut_ptr(), src.len(), 0, 2), WMP_errSuccess);
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 4, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw(src.as_mut_ptr(), src.len(), 6, 5), WMP_errSuccess);
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 10, 48),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 14, WMP_tagEXIFMetadata),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 16, WMP_typLONG),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 18, 1),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 22, 32),
                WMP_errSuccess
            );
            assert_eq!(set_bf_w(src.as_mut_ptr(), src.len(), 32, 1), WMP_errSuccess);
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 34, 0x0200),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 36, WMP_typBYTE),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 38, 6),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 42, 60),
                WMP_errSuccess
            );
            src[48..53].copy_from_slice(&[10, 11, 12, 13, 14]);
            src[60..66].copy_from_slice(&[20, 21, 22, 23, 24, 25]);

            assert_eq!(
                buffer_copy_ifd(
                    src.as_ptr(),
                    src.len() as U32,
                    0,
                    WMP_INTEL_ENDIAN,
                    expected.as_mut_ptr(),
                    expected.len() as U32,
                    &mut expected_ofsdst,
                ),
                WMP_errSuccess
            );

            assert_eq!(
                create_ws_memory(&mut stream, src.as_mut_ptr().cast(), src.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 9),
                WMP_errSuccess
            );
            assert_eq!(
                stream_copy_ifd(
                    stream,
                    0,
                    dst.as_mut_ptr(),
                    dst.len() as U32,
                    &mut stream_ofsdst,
                ),
                WMP_errSuccess
            );
            assert_eq!(stream_ofsdst, expected_ofsdst);
            assert_eq!(
                &dst[..stream_ofsdst as usize],
                &expected[..expected_ofsdst as usize]
            );
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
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
            assert_eq!(set_bf_w(src.as_mut_ptr(), src.len(), 0, 1), WMP_errSuccess);
            assert_eq!(
                set_bf_w(src.as_mut_ptr(), src.len(), 2, 0x0100),
                WMP_errSuccess
            );
            assert_eq!(
                set_bf_w(
                    src.as_mut_ptr(),
                    src.len(),
                    4,
                    IFD_ENTRY_TYPE_SIZES.len() as U16,
                ),
                WMP_errSuccess
            );
            assert_eq!(set_bf_dw(src.as_mut_ptr(), src.len(), 6, 1), WMP_errSuccess);
            assert_eq!(
                set_bf_dw(src.as_mut_ptr(), src.len(), 10, 0),
                WMP_errSuccess
            );

            assert_eq!(
                create_ws_memory(&mut stream, src.as_mut_ptr().cast(), src.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 5),
                WMP_errSuccess
            );

            assert_eq!(
                stream_copy_ifd(stream, 0, dst.as_mut_ptr(), dst.len() as U32, &mut ofsdst,),
                WMP_errSuccess
            );
            assert_eq!(ofsdst, 123);
            assert_eq!(get_pos_ws_memory(stream, &mut pos), WMP_errSuccess);
            assert_eq!(pos, 5);

            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }
}
