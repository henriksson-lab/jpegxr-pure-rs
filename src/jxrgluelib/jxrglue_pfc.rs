// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::common::include::guiddef::is_equal_guid;
use crate::jxrgluelib::jxrglue::{
    pk_strnicmp, tagPKFormatConverter, tagPKImageDecode, tagPKImageDecodeWMP, tagPKRect,
    tagWmpStrCodecParam, Float, GUID_PKPixelFormat128bppRGBAFixedPoint,
    GUID_PKPixelFormat128bppRGBAFloat, GUID_PKPixelFormat128bppRGBFixedPoint,
    GUID_PKPixelFormat128bppRGBFloat, GUID_PKPixelFormat16bppGray,
    GUID_PKPixelFormat16bppGrayFixedPoint, GUID_PKPixelFormat16bppGrayHalf,
    GUID_PKPixelFormat16bppRGB555, GUID_PKPixelFormat16bppRGB565, GUID_PKPixelFormat24bppBGR,
    GUID_PKPixelFormat24bppRGB, GUID_PKPixelFormat32bppBGR, GUID_PKPixelFormat32bppBGRA,
    GUID_PKPixelFormat32bppGrayFixedPoint, GUID_PKPixelFormat32bppGrayFloat,
    GUID_PKPixelFormat32bppPBGRA, GUID_PKPixelFormat32bppPRGBA, GUID_PKPixelFormat32bppRGB101010,
    GUID_PKPixelFormat32bppRGBA, GUID_PKPixelFormat32bppRGBE, GUID_PKPixelFormat48bppRGB,
    GUID_PKPixelFormat48bppRGBFixedPoint, GUID_PKPixelFormat48bppRGBHalf,
    GUID_PKPixelFormat64bppRGBA, GUID_PKPixelFormat64bppRGBAFixedPoint,
    GUID_PKPixelFormat64bppRGBAHalf, GUID_PKPixelFormat64bppRGBFixedPoint,
    GUID_PKPixelFormat64bppRGBHalf, GUID_PKPixelFormat8bppGray,
    GUID_PKPixelFormat96bppRGBFixedPoint, GUID_PKPixelFormat96bppRGBFloat,
    GUID_PKPixelFormatBlackWhite, GUID_PKPixelFormatDontCare, PKFormatConverterCopyFn,
    PKPixelFormatGUID,
};
use crate::{
    Bool, WMP_errIndexNotFound, WMP_errSuccess, WMP_errUnsupportedFormat, ERR, I16, I32, U16, U32,
    U8,
};

pub const HLF_MIN: f32 = 0.00006103515625;
pub const HLF_MAX: f32 = 65504.0;
pub const HLF_MIN_BITS: U16 = 0x0400;
pub const HLF_MAX_BITS: U16 = 0x7bff;
pub const HLF_MIN_BITS_NEG: U16 = HLF_MIN_BITS | 0x8000;
pub const HLF_MAX_BITS_NEG: U16 = HLF_MAX_BITS | 0x8000;
pub const HLF_QNaN_BITZS: U16 = 0x7fff;

/// Original struct: `tagPKPixelConverterInfo` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2075`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKPixelConverterInfo {
    pub pGUIDPixFmtFrom: *const PKPixelFormatGUID,
    pub pGUIDPixFmtTo: *const PKPixelFormatGUID,
    pub Convert: PKFormatConverterCopyFn,
}

unsafe impl Sync for tagPKPixelConverterInfo {}

/// Original struct: `tagPKPixelConverter2Info` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2173`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKPixelConverter2Info {
    pub pGUIDPixFmtFrom: *const PKPixelFormatGUID,
    pub pGUIDPixFmtTo: *const PKPixelFormatGUID,
}

unsafe impl Sync for tagPKPixelConverter2Info {}

static S_PC_INFO: [tagPKPixelConverterInfo; 76] = [
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        Convert: rgb24_bgr24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: bgr24_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGR),
        Convert: rgb24_bgr32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGR),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: bgr32_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: rgb24_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: gray8_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: bgr24_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        Convert: gray8_bgr24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        Convert: rgba128_fixed_rgba128_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFixedPoint),
        Convert: rgba128_float_rgba128_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb96_fixed_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFixedPoint),
        Convert: rgb96_float_rgb96_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFloat),
        Convert: rgb96_float_rgb128_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb128_float_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFixedPoint),
        Convert: rgb96_float_rgb128_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFixedPoint),
        Convert: rgb128_float_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBHalf),
        Convert: rgb64_half_rgb48_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBHalf),
        Convert: rgb48_half_rgb64_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBFixedPoint),
        Convert: rgb64_half_rgb48_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBFixedPoint),
        Convert: rgb48_half_rgb64_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGR),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        Convert: bgr32_bgr24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGR),
        Convert: bgr24_bgr32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFixedPoint),
        Convert: rgb96_float_rgb128_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb128_fixed_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        Convert: gray32_fixed_gray32_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFixedPoint),
        Convert: gray32_float_gray32_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        Convert: gray16_fixed_gray32_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayFixedPoint),
        Convert: gray32_float_gray16_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb48_fixed_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBFixedPoint),
        Convert: rgb96_float_rgb48_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb64_fixed_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBFixedPoint),
        Convert: rgb96_float_rgb64_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        Convert: rgba64_fixed_rgba128_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAFixedPoint),
        Convert: rgba128_float_rgba64_fixed,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBE),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgbe_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBE),
        Convert: rgb96_float_rgbe,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        Convert: rgba64_half_rgba128_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAHalf),
        Convert: rgba128_float_rgba64_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb64_half_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBHalf),
        Convert: rgb96_float_rgb64_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        Convert: rgb48_half_rgb96_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBHalf),
        Convert: rgb96_float_rgb48_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        Convert: gray16_half_gray32_float,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayHalf),
        Convert: gray32_float_gray16_half,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB555),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb555_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB555),
        Convert: rgb24_rgb555,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB565),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb565_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB565),
        Convert: rgb24_rgb565,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGB101010),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGB),
        Convert: rgb101010_rgb48,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGB101010),
        Convert: rgb48_rgb101010,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGRA),
        Convert: rgba32_bgra32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGRA),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        Convert: bgra32_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppPRGBA),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppPBGRA),
        Convert: rgba32_bgra32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppPBGRA),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppPRGBA),
        Convert: bgra32_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormatBlackWhite),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: black_white_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppGray),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: gray16_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGB),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb48_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBA),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        Convert: rgba64_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: gray32_float_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb96_float_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb128_float_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        Convert: rgba128_float_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: gray16_fixed_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: gray32_fixed_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb48_fixed_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb64_fixed_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb96_fixed_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb128_fixed_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        Convert: rgba64_fixed_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFixedPoint),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        Convert: rgba128_fixed_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        Convert: gray16_half_gray8,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb48_half_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb64_half_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAHalf),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        Convert: rgba64_half_rgba32,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGB101010),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgb101010_rgb24,
    },
    tagPKPixelConverterInfo {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBE),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        Convert: rgbe_rgb24,
    },
];

static S_PC_INFO2: [tagPKPixelConverter2Info; 4] = [
    tagPKPixelConverter2Info {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFloat),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
    },
    tagPKPixelConverter2Info {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB555),
    },
    tagPKPixelConverter2Info {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB565),
    },
    tagPKPixelConverter2Info {
        pGUIDPixFmtFrom: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        pGUIDPixFmtTo: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGRA),
    },
];

/// Original function: `Convert_Half_To_Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:48`.
pub unsafe fn convert_half_to_float(u16_: U16) -> U32 {
    let s = ((u16_ >> 15) & 0x0001) as U32;
    let e = ((u16_ >> 10) & 0x001f) as U32;
    let m = ((u16_ >> 0) & 0x03ff) as U32;

    if e == 0 {
        return s << 31;
    } else if e == 0x1f {
        return (s << 31) | (0xff << 23) | (m << 13);
    }

    (s << 31) | ((e.wrapping_sub(15).wrapping_add(127)) << 23) | (m << 13)
}

/// Original function: `Convert_Float_To_Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:68`.
pub unsafe fn convert_float_to_half(f: f32) -> U16 {
    let iFloat = f.to_bits();

    if f != f {
        return (iFloat | HLF_QNaN_BITZS as U32) as U16;
    } else if f < -HLF_MAX {
        return HLF_MAX_BITS_NEG;
    } else if HLF_MAX < f {
        return HLF_MAX_BITS;
    } else if -HLF_MIN < f && f < HLF_MIN {
        return ((iFloat >> 16) & 0x8000) as U16;
    }

    let s = (iFloat >> 31) & 0x00000001;
    let e = (iFloat >> 23) & 0x000000ff;
    let m = (iFloat >> 0) & 0x007fffff;

    ((s << 15) | ((e.wrapping_sub(127).wrapping_add(15)) << 10) | (m >> 13)) as U16
}

/// Original function: `Convert_Float_To_U8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:101`.
pub unsafe fn convert_float_to_u8(f: f32) -> U8 {
    if f <= 0.0 {
        0
    } else if f <= 0.0031308 {
        ((255.0 * f * 12.92) + 0.5) as U8
    } else if f < 1.0 {
        ((255.0 * ((1.055 * f.powf(1.0 / 2.4)) - 0.055)) + 0.5) as U8
    } else {
        255
    }
}

/// Original function: `Convert_AlphaFloat_To_U8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:122`.
pub unsafe fn convert_alpha_float_to_u8(f: f32) -> U8 {
    if f <= 0.0 {
        0
    } else if f < 1.0 {
        ((255.0 * f) + 0.5) as U8
    } else {
        255
    }
}

/// Original function: `RGB24_BGR24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:140`.
pub unsafe fn rgb24_bgr24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;
    let mut j: I32;

    while i < (*pRect).Height {
        j = 0;
        while j < (*pRect).Width * 3 {
            let t = *pb.add(j as usize);
            *pb.add(j as usize) = *pb.add(j as usize + 2);
            *pb.add(j as usize + 2) = t;
            j += 3;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `BGR24_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:162`.
pub unsafe fn bgr24_rgb24(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    rgb24_bgr24(pFC, pRect, pb, cbStride)
}

/// Original function: `RGB24_BGR32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:167`.
pub unsafe fn rgb24_bgr32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;
    let mut j: I32;

    while i < (*pRect).Height {
        j = 0;
        while j < (*pRect).Width {
            let t = *pb.add((3 * j) as usize);
            *pb.add((4 * j) as usize) = *pb.add((3 * j + 2) as usize);
            *pb.add((4 * j + 1) as usize) = *pb.add((3 * j + 1) as usize);
            *pb.add((4 * j + 2) as usize) = t;
            j += 1;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `BGR32_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:190`.
pub unsafe fn bgr32_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;
    let mut j: I32;

    while i < (*pRect).Height {
        j = 0;
        while j < (*pRect).Width {
            let t = *pb.add((4 * j) as usize);
            *pb.add((3 * j) as usize) = *pb.add((4 * j + 2) as usize);
            *pb.add((3 * j + 1) as usize) = *pb.add((4 * j + 1) as usize);
            *pb.add((3 * j + 2) as usize) = t;
            j += 1;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB24_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:213`.
pub unsafe fn rgb24_gray8(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;
    let mut j: I32;
    let mut k: I32;

    while i < (*pRect).Height {
        j = 0;
        k = 0;
        while j < (*pRect).Width * 3 {
            let r = *pb.add(j as usize);
            let g = *pb.add(j as usize + 1);
            let b = *pb.add(j as usize + 2);

            *pb.add(k as usize) = r / 4 + g / 2 + b / 8 + 16;
            j += 3;
            k += 1;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `BGR24_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:236`.
pub unsafe fn bgr24_gray8(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut err;

    err = bgr24_rgb24(pFC, pRect, pb, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    err = rgb24_gray8(pFC, pRect, pb, cbStride);

    err
}

/// Original function: `Gray8_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:247`.
pub unsafe fn gray8_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;
    let mut j: I32;
    let mut k: I32;

    while i < (*pRect).Height {
        j = (*pRect).Width - 1;
        k = 3 * j;
        while 0 <= j {
            let v = *pb.add(j as usize);

            *pb.add(k as usize) = v;
            *pb.add(k as usize + 1) = v;
            *pb.add(k as usize + 2) = v;

            j -= 1;
            k -= 3;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray8_BGR24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:270`.
pub unsafe fn gray8_bgr24(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    gray8_rgb24(pFC, pRect, pb, cbStride)
}

/// Original function: `RGB48_BGR48` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:276`.
pub unsafe fn rgb48_bgr48(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let err = pk_format_converter_copy(pFC, pRect, pb, cbStride);
    if err != WMP_errSuccess {
        return err;
    }

    let mut i = 0;
    while i < (*pRect).Height {
        let ps = pb.cast::<U16>();
        let mut j = 0;
        while j < (*pRect).Width {
            let t = *ps.add(j as usize);
            *ps.add(j as usize) = *ps.add((j + 2) as usize);
            *ps.add((j + 2) as usize) = t;

            j += 3;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    err
}

/// Original function: `BGR48_RGB48` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:305`.
pub unsafe fn bgr48_rgb48(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    rgb48_bgr48(pFC, pRect, pb, cbStride)
}

/// Original function: `RGB48_Gray16` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:310`.
pub unsafe fn rgb48_gray16(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let err = pk_format_converter_copy(pFC, pRect, pb, cbStride);
    if err != WMP_errSuccess {
        return err;
    }

    let mut i = 0;
    while i < (*pRect).Height {
        let ps = pb.cast::<U16>();
        let mut j = 0;
        let mut k = 0;
        while j < (*pRect).Width {
            let r = *ps.add(j as usize);
            let g = *ps.add((j + 1) as usize);
            let b = *ps.add((j + 2) as usize);

            *ps.add(k as usize) = r / 4 + g / 2 + b / 8 + 16;

            j += 3;
            k += 1;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    err
}

/// Original function: `RGBA128Fixed_RGBA128Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:342`.
pub unsafe fn rgba128_fixed_rgba128_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 24) as f32);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidthX4 {
            *pfltDstPixel.add(x as usize) = (*piSrcPixel.add(x as usize) as f32) * fltCvtFactor;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA128Float_RGBA128Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:365`.
pub unsafe fn rgba128_float_rgba128_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 24) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I32>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidthX4 {
            *piDstPixel.add(x as usize) =
                ((*pfltSrcPixel.add(x as usize) * fltCvtFactor) + 0.5) as I32;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Fixed_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:389`.
pub unsafe fn rgb96_fixed_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX3 = 3 * (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 24) as f32);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidthX3 {
            *pfltDstPixel.add(x as usize) = (*piSrcPixel.add(x as usize) as f32) * fltCvtFactor;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB128Fixed_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:412`.
pub unsafe fn rgb128_fixed_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 24) as f32);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((3 * x) as usize) =
                (*piSrcPixel.add((4 * x) as usize) as f32) * fltCvtFactor;
            *pfltDstPixel.add((3 * x + 1) as usize) =
                (*piSrcPixel.add((4 * x + 1) as usize) as f32) * fltCvtFactor;
            *pfltDstPixel.add((3 * x + 2) as usize) =
                (*piSrcPixel.add((4 * x + 2) as usize) as f32) * fltCvtFactor;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB96Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:440`.
pub unsafe fn rgb96_float_rgb96_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX3 = 3 * (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 24) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I32>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidthX3 {
            *piDstPixel.add(x as usize) =
                ((*pfltSrcPixel.add(x as usize) * fltCvtFactor) + 0.5) as I32;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB128Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:463`.
pub unsafe fn rgb96_float_rgb128_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 24) as f32;
    let mut y: I32 = iHeight - 1;

    assert!(iWidth > 2);
    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I32>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *piDstPixel.add((4 * x) as usize) =
                ((*pfltSrcPixel.add((3 * x) as usize) * fltCvtFactor) + 0.5) as I32;
            *piDstPixel.add((4 * x + 1) as usize) =
                ((*pfltSrcPixel.add((3 * x + 1) as usize) * fltCvtFactor) + 0.5) as I32;
            *piDstPixel.add((4 * x + 2) as usize) =
                ((*pfltSrcPixel.add((3 * x + 2) as usize) * fltCvtFactor) + 0.5) as I32;
            *piDstPixel.add((4 * x + 3) as usize) = 0;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB128Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:492`.
pub unsafe fn rgb96_float_rgb128_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    assert!(iWidth > 2);
    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let pfltSrcPixel = pfltDstPixel;
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *pfltDstPixel.add((4 * x) as usize) = *pfltSrcPixel.add((3 * x) as usize);
            *pfltDstPixel.add((4 * x + 1) as usize) = *pfltSrcPixel.add((3 * x + 1) as usize);
            *pfltDstPixel.add((4 * x + 2) as usize) = *pfltSrcPixel.add((3 * x + 2) as usize);
            *pfltDstPixel.add((4 * x + 3) as usize) = 0.0;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB128Float_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:520`.
pub unsafe fn rgb128_float_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let pfltSrcPixel = pfltDstPixel;
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((3 * x) as usize) = *pfltSrcPixel.add((4 * x) as usize);
            *pfltDstPixel.add((3 * x + 1) as usize) = *pfltSrcPixel.add((4 * x + 1) as usize);
            *pfltDstPixel.add((3 * x + 2) as usize) = *pfltSrcPixel.add((4 * x + 2) as usize);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48Half_RGB64Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:546`.
pub unsafe fn rgb48_half_rgb64_half(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    assert!(iWidth > 2);
    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let piSrcPixel = piDstPixel;
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *piDstPixel.add((4 * x) as usize) = *piSrcPixel.add((3 * x) as usize);
            *piDstPixel.add((4 * x + 1) as usize) = *piSrcPixel.add((3 * x + 1) as usize);
            *piDstPixel.add((4 * x + 2) as usize) = *piSrcPixel.add((3 * x + 2) as usize);
            *piDstPixel.add((4 * x + 3) as usize) = 0;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB64Half_RGB48Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:574`.
pub unsafe fn rgb64_half_rgb48_half(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let piSrcPixel = piDstPixel;
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add((3 * x) as usize) = *piSrcPixel.add((4 * x) as usize);
            *piDstPixel.add((3 * x + 1) as usize) = *piSrcPixel.add((4 * x + 1) as usize);
            *piDstPixel.add((3 * x + 2) as usize) = *piSrcPixel.add((4 * x + 2) as usize);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `BGR24_BGR32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:600`.
pub unsafe fn bgr24_bgr32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    assert!(iWidth > 2);
    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel;
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *piDstPixel.add((4 * x) as usize) = *piSrcPixel.add((3 * x) as usize);
            *piDstPixel.add((4 * x + 1) as usize) = *piSrcPixel.add((3 * x + 1) as usize);
            *piDstPixel.add((4 * x + 2) as usize) = *piSrcPixel.add((3 * x + 2) as usize);
            *piDstPixel.add((4 * x + 3) as usize) = 0;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `BGR32_BGR24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:628`.
pub unsafe fn bgr32_bgr24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel;
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add((3 * x) as usize) = *piSrcPixel.add((4 * x) as usize);
            *piDstPixel.add((3 * x + 1) as usize) = *piSrcPixel.add((4 * x + 1) as usize);
            *piDstPixel.add((3 * x + 2) as usize) = *piSrcPixel.add((4 * x + 2) as usize);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray32Fixed_Gray32Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:654`.
pub unsafe fn gray32_fixed_gray32_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 24) as f32);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add(x as usize) = (*piSrcPixel.add(x as usize) as f32) * fltCvtFactor;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray32Float_Gray32Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:677`.
pub unsafe fn gray32_float_gray32_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 24) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I32>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add(x as usize) =
                ((*pfltSrcPixel.add(x as usize) * fltCvtFactor) + 0.5) as I32;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray16Fixed_Gray32Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:701`.
pub unsafe fn gray16_fixed_gray32_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 13) as f32);
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *pfltDstPixel.add(x as usize) = (*piSrcPixel.add(x as usize) as f32) * fltCvtFactor;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray32Float_Gray16Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:725`.
pub unsafe fn gray32_float_gray16_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 13) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add(x as usize) =
                ((*pfltSrcPixel.add(x as usize) * fltCvtFactor) + 0.5) as I16;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48Fixed_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:749`.
pub unsafe fn rgb48_fixed_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX3 = 3 * (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 13) as f32);
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidthX3 - 1;

        while x >= 0 {
            *pfltDstPixel.add(x as usize) = (*piSrcPixel.add(x as usize) as f32) * fltCvtFactor;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB48Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:773`.
pub unsafe fn rgb96_float_rgb48_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX3 = 3 * (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 13) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidthX3 {
            *piDstPixel.add(x as usize) =
                ((*pfltSrcPixel.add(x as usize) * fltCvtFactor) + 0.5) as I16;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB64Fixed_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:797`.
pub unsafe fn rgb64_fixed_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 13) as f32);
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *pfltDstPixel.add((3 * x) as usize) =
                (*piSrcPixel.add((4 * x) as usize) as f32) * fltCvtFactor;
            *pfltDstPixel.add((3 * x + 1) as usize) =
                (*piSrcPixel.add((4 * x + 1) as usize) as f32) * fltCvtFactor;
            *pfltDstPixel.add((3 * x + 2) as usize) =
                (*piSrcPixel.add((4 * x + 2) as usize) as f32) * fltCvtFactor;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB64Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:825`.
pub unsafe fn rgb96_float_rgb64_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 13) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add((4 * x) as usize) =
                ((*pfltSrcPixel.add((3 * x) as usize) * fltCvtFactor) + 0.5) as I16;
            *piDstPixel.add((4 * x + 1) as usize) =
                ((*pfltSrcPixel.add((3 * x + 1) as usize) * fltCvtFactor) + 0.5) as I16;
            *piDstPixel.add((4 * x + 2) as usize) =
                ((*pfltSrcPixel.add((3 * x + 2) as usize) * fltCvtFactor) + 0.5) as I16;
            *piDstPixel.add((4 * x + 3) as usize) = 0;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA64Fixed_RGBA128Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:854`.
pub unsafe fn rgba64_fixed_rgba128_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let fltCvtFactor: f32 = 1.0 / ((1_i32 << 13) as f32);
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidthX4 - 1;

        while x >= 0 {
            *pfltDstPixel.add(x as usize) = (*piSrcPixel.add(x as usize) as f32) * fltCvtFactor;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA128Float_RGBA64Fixed` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:879`.
pub unsafe fn rgba128_float_rgba64_fixed(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let fltCvtFactor: f32 = (1_i32 << 13) as f32;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidthX4 {
            *piDstPixel.add(x as usize) =
                ((*pfltSrcPixel.add(x as usize) * fltCvtFactor) + 0.5) as I16;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBE_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:904`.
pub unsafe fn rgbe_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<f32>();
        let piSrcPixel = pfltDstPixel.cast::<U8>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            let rawExp = *piSrcPixel.add((4 * x + 3) as usize);

            if rawExp == 0 {
                *pfltDstPixel.add((3 * x) as usize) = 0.0;
                *pfltDstPixel.add((3 * x + 1) as usize) = 0.0;
                *pfltDstPixel.add((3 * x + 2) as usize) = 0.0;
            } else {
                let adjExp: I32 = rawExp as I32 - 128 - 8;
                let mut fltExp: f32;

                if adjExp > -32 && adjExp < 32 {
                    fltExp = ((1_u32) << adjExp.abs()) as f32;
                    if adjExp < 0 {
                        fltExp = 1.0 / fltExp;
                    }
                } else {
                    fltExp = 2.0_f32.powi(adjExp);
                }

                *pfltDstPixel.add((3 * x) as usize) =
                    (*piSrcPixel.add((4 * x) as usize) as f32) * fltExp;
                *pfltDstPixel.add((3 * x + 1) as usize) =
                    (*piSrcPixel.add((4 * x + 1) as usize) as f32) * fltExp;
                *pfltDstPixel.add((3 * x + 2) as usize) =
                    (*piSrcPixel.add((4 * x + 2) as usize) as f32) * fltExp;
            }
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGBE` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:957`.
pub unsafe fn rgb96_float_rgbe(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    assert!(iWidth > 2);
    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidth {
            let fltRed = (*pfltSrcPixel.add((3 * x) as usize)).max(0.0);
            let fltGreen = (*pfltSrcPixel.add((3 * x + 1) as usize)).max(0.0);
            let fltBlue = (*pfltSrcPixel.add((3 * x + 2) as usize)).max(0.0);
            let mut fltMaxPos = fltRed;

            if fltGreen > fltMaxPos {
                fltMaxPos = fltGreen;
            }

            if fltBlue > fltMaxPos {
                fltMaxPos = fltBlue;
            }

            if fltMaxPos < 1e-32 {
                *piDstPixel.add((4 * x) as usize) = 0;
                *piDstPixel.add((4 * x + 1) as usize) = 0;
                *piDstPixel.add((4 * x + 2) as usize) = 0;
                *piDstPixel.add((4 * x + 3) as usize) = 0;
            } else {
                let e = fltMaxPos.log2().floor() as I32 + 1;
                let fltScale = 256.0 / 2.0_f32.powi(e);

                *piDstPixel.add((4 * x) as usize) = (fltRed * fltScale) as U8;
                *piDstPixel.add((4 * x + 1) as usize) = (fltGreen * fltScale) as U8;
                *piDstPixel.add((4 * x + 2) as usize) = (fltBlue * fltScale) as U8;
                *piDstPixel.add((4 * x + 3) as usize) = (e + 128) as U8;
            }
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA64Half_RGBA128Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1013`.
pub unsafe fn rgba64_half_rgba128_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidthX4 - 1;

        while x >= 0 {
            *pfltDstPixel.add(x as usize) =
                convert_half_to_float(*piSrcPixel.add(x as usize) as U16);
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA128Float_RGBA64Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1036`.
pub unsafe fn rgba128_float_rgba64_half(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidthX4 {
            *piDstPixel.add(x as usize) =
                convert_float_to_half(*pfltSrcPixel.add(x as usize)) as I16;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB64Half_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1059`.
pub unsafe fn rgb64_half_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *pfltDstPixel.add((3 * x) as usize) =
                convert_half_to_float(*piSrcPixel.add((4 * x) as usize) as U16);
            *pfltDstPixel.add((3 * x + 1) as usize) =
                convert_half_to_float(*piSrcPixel.add((4 * x + 1) as usize) as U16);
            *pfltDstPixel.add((3 * x + 2) as usize) =
                convert_half_to_float(*piSrcPixel.add((4 * x + 2) as usize) as U16);
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB64Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1086`.
pub unsafe fn rgb96_float_rgb64_half(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add((4 * x) as usize) =
                convert_float_to_half(*pfltSrcPixel.add((3 * x) as usize)) as I16;
            *piDstPixel.add((4 * x + 1) as usize) =
                convert_float_to_half(*pfltSrcPixel.add((3 * x + 1) as usize)) as I16;
            *piDstPixel.add((4 * x + 2) as usize) =
                convert_float_to_half(*pfltSrcPixel.add((3 * x + 2) as usize)) as I16;
            *piDstPixel.add((4 * x + 3) as usize) = 0;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48Half_RGB96Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1114`.
pub unsafe fn rgb48_half_rgb96_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX3 = 3 * (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidthX3 - 1;

        while x >= 0 {
            *pfltDstPixel.add(x as usize) =
                convert_half_to_float(*piSrcPixel.add(x as usize) as U16);
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB48Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1137`.
pub unsafe fn rgb96_float_rgb48_half(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX3 = 3 * (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidthX3 {
            *piDstPixel.add(x as usize) =
                convert_float_to_half(*pfltSrcPixel.add(x as usize)) as I16;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray16Half_Gray32Float` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1160`.
pub unsafe fn gray16_half_gray32_float(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U32>();
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            *pfltDstPixel.add(x as usize) =
                convert_half_to_float(*piSrcPixel.add(x as usize) as U16);
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray32Float_Gray16Half` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1183`.
pub unsafe fn gray32_float_gray16_half(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<I16>();
        let pfltSrcPixel = piDstPixel.cast::<f32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add(x as usize) =
                convert_float_to_half(*pfltSrcPixel.add(x as usize)) as I16;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB555_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1205`.
pub unsafe fn rgb555_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<U16>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            let v = *piSrcPixel.add(x as usize);
            let r = (v >> 10) & 0x1f;
            let g = (v >> 5) & 0x1f;
            let b = v & 0x1f;

            *piDstPixel.add((3 * x) as usize) = (r << 3) as U8;
            *piDstPixel.add((3 * x + 1) as usize) = (g << 3) as U8;
            *piDstPixel.add((3 * x + 2) as usize) = (b << 3) as U8;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB101010_RGB48` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1237`.
pub unsafe fn rgb101010_rgb48(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U16>();
        let piSrcPixel = piDstPixel.cast::<U32>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            let v = *piSrcPixel.add(x as usize);
            let r = (v >> 20) & 0x3ff;
            let g = (v >> 10) & 0x3ff;
            let b = v & 0x3ff;

            *piDstPixel.add((3 * x) as usize) = (r << 6) as U16;
            *piDstPixel.add((3 * x + 1) as usize) = (g << 6) as U16;
            *piDstPixel.add((3 * x + 2) as usize) = (b << 6) as U16;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB24_RGB555` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1269`.
pub unsafe fn rgb24_rgb555(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U16>();
        let piSrcPixel = piDstPixel.cast::<U8>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((3 * x) as usize) as U16;
            let g = *piSrcPixel.add((3 * x + 1) as usize) as U16;
            let b = *piSrcPixel.add((3 * x + 2) as usize) as U16;

            *piDstPixel.add(x as usize) = ((r & 0xf8) << 7) | ((g & 0xf8) << 2) | (b >> 3);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48_RGB101010` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1302`.
pub unsafe fn rgb48_rgb101010(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U32>();
        let piSrcPixel = piDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((3 * x) as usize) as U32;
            let g = *piSrcPixel.add((3 * x + 1) as usize) as U32;
            let b = *piSrcPixel.add((3 * x + 2) as usize) as U32;

            *piDstPixel.add(x as usize) =
                (3 << 30) | ((r & 0x0000_ffc0) << 14) | ((g & 0x0000_ffc0) << 4) | (b >> 6);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB565_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1335`.
pub unsafe fn rgb565_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<U16>();
        let mut x: I32 = iWidth - 1;

        while x >= 0 {
            let v = *piSrcPixel.add(x as usize);
            let r = (v >> 11) & 0x1f;
            let g = (v >> 5) & 0x3f;
            let b = v & 0x1f;

            *piDstPixel.add((3 * x) as usize) = (r << 3) as U8;
            *piDstPixel.add((3 * x + 1) as usize) = (g << 2) as U8;
            *piDstPixel.add((3 * x + 2) as usize) = (b << 3) as U8;
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB24_RGB565` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1368`.
pub unsafe fn rgb24_rgb565(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize).cast::<U16>();
        let piSrcPixel = piDstPixel.cast::<U8>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((3 * x) as usize) as U16;
            let g = *piSrcPixel.add((3 * x + 1) as usize) as U16;
            let b = *piSrcPixel.add((3 * x + 2) as usize) as U16;

            *piDstPixel.add(x as usize) = ((r & 0xf8) << 8) | ((g & 0xfc) << 3) | (b >> 3);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA32_BGRA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1400`.
pub unsafe fn rgba32_bgra32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidthX4 = 4 * (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piPixel = pb.add((cbStride as I32 * y) as usize);
        let mut x: I32 = 0;

        while x < iWidthX4 {
            let bTemp = *piPixel.add(x as usize);
            *piPixel.add(x as usize) = *piPixel.add((x + 2) as usize);
            *piPixel.add((x + 2) as usize) = bTemp;
            x += 4;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `BGRA32_RGBA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1426`.
pub unsafe fn bgra32_rgba32(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    rgba32_bgra32(pFC, pRect, pb, cbStride)
}

/// Original function: `BlackWhite_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1432`.
pub unsafe fn black_white_gray8(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let bBlackWhite = (*(*pFC).pDecoder).WMP.wmiSCP.bBlackWhite;
    let mut y: I32 = iHeight - 1;

    while y >= 0 {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel;

        if iWidth % 8 != 0 {
            let v = *piSrcPixel.add((iWidth / 8) as usize);
            let mut n: I32 = 0;

            while n < iWidth % 8 {
                *piDstPixel.add((iWidth / 8 * 8 + n) as usize) =
                    if ((((v >> (7 - n)) & 0x1) != 0) as Bool ^ bBlackWhite) != 0 {
                        0xff
                    } else {
                        0x00
                    };
                n += 1;
            }
        }

        let mut x: I32 = iWidth / 8 - 1;
        while x >= 0 {
            let v = *piSrcPixel.add(x as usize);
            let mut n: I32 = 0;

            while n < 8 {
                *piDstPixel.add((8 * x + n) as usize) =
                    if ((((v >> (7 - n)) & 0x1) != 0) as Bool ^ bBlackWhite) != 0 {
                        0xff
                    } else {
                        0x00
                    };
                n += 1;
            }
            x -= 1;
        }
        y -= 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray16_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1472`.
pub unsafe fn gray16_gray8(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;

    while i < (*pRect).Height {
        let mut j: I32 = 0;

        while j < (*pRect).Width {
            let v = *pb.cast::<U16>().add(j as usize);
            *pb.add(j as usize) = (v >> 8) as U8;
            j += 1;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1493`.
pub unsafe fn rgb48_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((3 * x) as usize);
            let g = *piSrcPixel.add((3 * x + 1) as usize);
            let b = *piSrcPixel.add((3 * x + 2) as usize);

            *piDstPixel.add((3 * x) as usize) = (r >> 8) as U8;
            *piDstPixel.add((3 * x + 1) as usize) = (g >> 8) as U8;
            *piDstPixel.add((3 * x + 2) as usize) = (b >> 8) as U8;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA64_RGBA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1523`.
pub unsafe fn rgba64_rgba32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((4 * x) as usize);
            let g = *piSrcPixel.add((4 * x + 1) as usize);
            let b = *piSrcPixel.add((4 * x + 2) as usize);
            let a = *piSrcPixel.add((4 * x + 3) as usize);

            *piDstPixel.add((4 * x) as usize) = (r >> 8) as U8;
            *piDstPixel.add((4 * x + 1) as usize) = (g >> 8) as U8;
            *piDstPixel.add((4 * x + 2) as usize) = (b >> 8) as U8;
            *piDstPixel.add((4 * x + 3) as usize) = (a >> 8) as U8;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray32Float_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1555`.
pub unsafe fn gray32_float_gray8(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<Float>();
        let mut x: I32 = 0;

        while x < iWidth {
            let v = *piSrcPixel.add(x as usize);

            *piDstPixel.add(x as usize) = convert_float_to_u8(v);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Float_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1581`.
pub unsafe fn rgb96_float_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<Float>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((3 * x) as usize);
            let g = *piSrcPixel.add((3 * x + 1) as usize);
            let b = *piSrcPixel.add((3 * x + 2) as usize);

            *piDstPixel.add((3 * x) as usize) = convert_float_to_u8(r);
            *piDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(g);
            *piDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(b);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB128Float_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1611`.
pub unsafe fn rgb128_float_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<Float>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((4 * x) as usize);
            let g = *piSrcPixel.add((4 * x + 1) as usize);
            let b = *piSrcPixel.add((4 * x + 2) as usize);

            *piDstPixel.add((3 * x) as usize) = convert_float_to_u8(r);
            *piDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(g);
            *piDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(b);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA128Float_RGBA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1641`.
pub unsafe fn rgba128_float_rgba32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<Float>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = *piSrcPixel.add((4 * x) as usize);
            let g = *piSrcPixel.add((4 * x + 1) as usize);
            let b = *piSrcPixel.add((4 * x + 2) as usize);
            let a = *piSrcPixel.add((4 * x + 3) as usize);

            *piDstPixel.add((4 * x) as usize) = convert_float_to_u8(r);
            *piDstPixel.add((4 * x + 1) as usize) = convert_float_to_u8(g);
            *piDstPixel.add((4 * x + 2) as usize) = convert_float_to_u8(b);
            *piDstPixel.add((4 * x + 3) as usize) = convert_alpha_float_to_u8(a);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray16Fixed_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1673`.
pub unsafe fn gray16_fixed_gray8(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 13) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<I16>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add(x as usize) =
                convert_float_to_u8((*piSrcPixel.add(x as usize) as Float) * fltCvtFactor);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray32Fixed_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1698`.
pub unsafe fn gray32_fixed_gray8(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 24) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *piDstPixel.add(x as usize) =
                convert_float_to_u8((*piSrcPixel.add(x as usize) as Float) * fltCvtFactor);
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48Fixed_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1723`.
pub unsafe fn rgb48_fixed_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 13) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((3 * x) as usize) =
                convert_float_to_u8((*piSrcPixel.add((3 * x) as usize) as Float) * fltCvtFactor);
            *pfltDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((3 * x + 1) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((3 * x + 2) as usize) as Float) * fltCvtFactor,
            );
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB64Fixed_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1749`.
pub unsafe fn rgb64_fixed_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 13) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((3 * x) as usize) =
                convert_float_to_u8((*piSrcPixel.add((4 * x) as usize) as Float) * fltCvtFactor);
            *pfltDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 1) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 2) as usize) as Float) * fltCvtFactor,
            );
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB96Fixed_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1775`.
pub unsafe fn rgb96_fixed_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 24) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((3 * x) as usize) =
                convert_float_to_u8((*piSrcPixel.add((3 * x) as usize) as Float) * fltCvtFactor);
            *pfltDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((3 * x + 1) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((3 * x + 2) as usize) as Float) * fltCvtFactor,
            );
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB128Fixed_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1801`.
pub unsafe fn rgb128_fixed_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 24) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((3 * x) as usize) =
                convert_float_to_u8((*piSrcPixel.add((4 * x) as usize) as Float) * fltCvtFactor);
            *pfltDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 1) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 2) as usize) as Float) * fltCvtFactor,
            );
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA64Fixed_RGBA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1827`.
pub unsafe fn rgba64_fixed_rgba32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 13) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<I16>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((4 * x) as usize) =
                convert_float_to_u8((*piSrcPixel.add((4 * x) as usize) as Float) * fltCvtFactor);
            *pfltDstPixel.add((4 * x + 1) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 1) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((4 * x + 2) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 2) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((4 * x + 3) as usize) = convert_alpha_float_to_u8(
                (*piSrcPixel.add((4 * x + 3) as usize) as Float) * fltCvtFactor,
            );
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA128Fixed_RGBA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1854`.
pub unsafe fn rgba128_fixed_rgba32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let fltCvtFactor: Float = 1.0 / ((1 << 24) as Float);
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<I32>();
        let mut x: I32 = 0;

        while x < iWidth {
            *pfltDstPixel.add((4 * x) as usize) =
                convert_float_to_u8((*piSrcPixel.add((4 * x) as usize) as Float) * fltCvtFactor);
            *pfltDstPixel.add((4 * x + 1) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 1) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((4 * x + 2) as usize) = convert_float_to_u8(
                (*piSrcPixel.add((4 * x + 2) as usize) as Float) * fltCvtFactor,
            );
            *pfltDstPixel.add((4 * x + 3) as usize) = convert_alpha_float_to_u8(
                (*piSrcPixel.add((4 * x + 3) as usize) as Float) * fltCvtFactor,
            );
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `Gray16Half_Gray8` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1881`.
pub unsafe fn gray16_half_gray8(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let v = convert_half_to_float(*piSrcPixel.add(x as usize));

            *piDstPixel.add(x as usize) = convert_float_to_u8(Float::from_bits(v));
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB48Half_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1907`.
pub unsafe fn rgb48_half_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = convert_half_to_float(*piSrcPixel.add((3 * x) as usize));
            let g = convert_half_to_float(*piSrcPixel.add((3 * x + 1) as usize));
            let b = convert_half_to_float(*piSrcPixel.add((3 * x + 2) as usize));

            *pfltDstPixel.add((3 * x) as usize) = convert_float_to_u8(Float::from_bits(r));
            *pfltDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(Float::from_bits(g));
            *pfltDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(Float::from_bits(b));
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB64Half_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1936`.
pub unsafe fn rgb64_half_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = convert_half_to_float(*piSrcPixel.add((4 * x) as usize));
            let g = convert_half_to_float(*piSrcPixel.add((4 * x + 1) as usize));
            let b = convert_half_to_float(*piSrcPixel.add((4 * x + 2) as usize));

            *pfltDstPixel.add((3 * x) as usize) = convert_float_to_u8(Float::from_bits(r));
            *pfltDstPixel.add((3 * x + 1) as usize) = convert_float_to_u8(Float::from_bits(g));
            *pfltDstPixel.add((3 * x + 2) as usize) = convert_float_to_u8(Float::from_bits(b));
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBA64Half_RGBA32` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1965`.
pub unsafe fn rgba64_half_rgba32(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let pfltDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = pfltDstPixel.cast::<U16>();
        let mut x: I32 = 0;

        while x < iWidth {
            let r = convert_half_to_float(*piSrcPixel.add((4 * x) as usize));
            let g = convert_half_to_float(*piSrcPixel.add((4 * x + 1) as usize));
            let b = convert_half_to_float(*piSrcPixel.add((4 * x + 2) as usize));
            let a = convert_half_to_float(*piSrcPixel.add((4 * x + 3) as usize));

            *pfltDstPixel.add((4 * x) as usize) = convert_float_to_u8(Float::from_bits(r));
            *pfltDstPixel.add((4 * x + 1) as usize) = convert_float_to_u8(Float::from_bits(g));
            *pfltDstPixel.add((4 * x + 2) as usize) = convert_float_to_u8(Float::from_bits(b));
            *pfltDstPixel.add((4 * x + 3) as usize) =
                convert_alpha_float_to_u8(Float::from_bits(a));
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGB101010_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:1996`.
pub unsafe fn rgb101010_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let iHeight = (*pRect).Height;
    let iWidth = (*pRect).Width;
    let mut y: I32 = 0;

    while y < iHeight {
        let piDstPixel = pb.add((cbStride as I32 * y) as usize);
        let piSrcPixel = piDstPixel.cast::<U32>();
        let mut x: I32 = 0;

        while x < iWidth {
            let v = *piSrcPixel.add(x as usize);
            let r = (v >> 20) & 0x3ff;
            let g = (v >> 10) & 0x3ff;
            let b = v & 0x3ff;

            *piDstPixel.add((3 * x) as usize) = (r >> 2) as U8;
            *piDstPixel.add((3 * x + 1) as usize) = (g >> 2) as U8;
            *piDstPixel.add((3 * x + 2) as usize) = (b >> 2) as U8;
            x += 1;
        }
        y += 1;
    }

    WMP_errSuccess
}

/// Original function: `RGBE_RGB24` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2027`.
pub unsafe fn rgbe_rgb24(
    _pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    mut pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut i: I32 = 0;
    let mut j: I32;

    while i < (*pRect).Height {
        j = 0;
        while j < (*pRect).Width {
            let rawExp = *pb.add((4 * j + 3) as usize);

            if rawExp == 0 {
                *pb.add((3 * j) as usize) = 0;
                *pb.add((3 * j + 1) as usize) = 0;
                *pb.add((3 * j + 2) as usize) = 0;
            } else {
                let adjExp = rawExp as I32 - 128 - 8;
                let mut fltExp: Float;

                if adjExp > -32 && adjExp < 32 {
                    fltExp = ((1_u32) << adjExp.abs()) as Float;
                    if adjExp < 0 {
                        fltExp = 1.0 / fltExp;
                    }
                } else {
                    fltExp = 2.0_f32.powi(adjExp);
                }

                *pb.add((3 * j) as usize) =
                    convert_float_to_u8((*pb.add((4 * j) as usize) as Float) * fltExp);
                *pb.add((3 * j + 1) as usize) =
                    convert_float_to_u8((*pb.add((4 * j + 1) as usize) as Float) * fltExp);
                *pb.add((3 * j + 2) as usize) =
                    convert_float_to_u8((*pb.add((4 * j + 2) as usize) as Float) * fltExp);
            }
            j += 1;
        }

        pb = pb.add(cbStride as usize);
        i += 1;
    }

    WMP_errSuccess
}

/// Original function: `PKFormatConverter_Initialize` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2190`.
pub unsafe fn pk_format_converter_initialize(
    pFC: *mut tagPKFormatConverter,
    pID: *mut tagPKImageDecode,
    pExt: *mut libc::c_char,
    enPF: PKPixelFormatGUID,
) -> ERR {
    let mut err;
    let mut enPFFrom = GUID_PKPixelFormatDontCare;

    err = ((*pID).GetPixelFormat.unwrap_unchecked())(pID, &mut enPFFrom);
    if err != WMP_errSuccess {
        return err;
    }
    err = pk_format_converter_initialize_convert(pFC, enPFFrom, pExt, enPF);
    if err != WMP_errSuccess {
        return err;
    }

    (*pFC).pDecoder = pID;

    err
}

/// Original function: `PKFormatConverter_InitializeConvert` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2207`.
pub unsafe fn pk_format_converter_initialize_convert(
    pFC: *mut tagPKFormatConverter,
    enPFFrom: PKPixelFormatGUID,
    pExt: *mut libc::c_char,
    mut enPFTo: PKPixelFormatGUID,
) -> ERR {
    let err = WMP_errSuccess;
    let bmp = [
        b'.' as libc::c_char,
        b'b' as libc::c_char,
        b'm' as libc::c_char,
        b'p' as libc::c_char,
        0,
    ];
    let tif = [
        b'.' as libc::c_char,
        b't' as libc::c_char,
        b'i' as libc::c_char,
        b'f' as libc::c_char,
        0,
    ];
    let tiff = [
        b'.' as libc::c_char,
        b't' as libc::c_char,
        b'i' as libc::c_char,
        b'f' as libc::c_char,
        b'f' as libc::c_char,
        0,
    ];

    (*pFC).enPixelFormat = enPFTo;

    if !pExt.is_null()
        && is_equal_guid(&enPFTo, &GUID_PKPixelFormat24bppRGB) != 0
        && pk_strnicmp(pExt, bmp.as_ptr(), libc::strlen(pExt)) == 0
    {
        enPFTo = GUID_PKPixelFormat24bppBGR;
    }
    if !pExt.is_null()
        && (pk_strnicmp(pExt, tif.as_ptr(), libc::strlen(pExt)) == 0
            || pk_strnicmp(pExt, tiff.as_ptr(), libc::strlen(pExt)) == 0)
    {
        if is_equal_guid(&enPFTo, &GUID_PKPixelFormat32bppBGRA) != 0 {
            enPFTo = GUID_PKPixelFormat32bppRGBA;
        }
        if is_equal_guid(&enPFTo, &GUID_PKPixelFormat32bppPBGRA) != 0 {
            enPFTo = GUID_PKPixelFormat32bppPRGBA;
        }
    }

    if is_equal_guid(&enPFFrom, &enPFTo) == 0 {
        let mut i: usize = 0;
        while i < S_PC_INFO.len() {
            let pPCI = S_PC_INFO.as_ptr().add(i);

            if is_equal_guid(&enPFFrom, (*pPCI).pGUIDPixFmtFrom) != 0
                && is_equal_guid(&enPFTo, (*pPCI).pGUIDPixFmtTo) != 0
            {
                (*pFC).Convert = Some((*pPCI).Convert);
                return err;
            }
            i += 1;
        }

        i = 0;
        while i < S_PC_INFO2.len() {
            let pPCI = S_PC_INFO2.as_ptr().add(i);

            if is_equal_guid(&enPFFrom, (*pPCI).pGUIDPixFmtFrom) != 0
                && is_equal_guid(&enPFTo, (*pPCI).pGUIDPixFmtTo) != 0
            {
                return err;
            }
            i += 1;
        }
        return WMP_errUnsupportedFormat;
    }

    err
}

/// Original function: `PKFormatConverter_EnumConversions` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2259`.
pub unsafe fn pk_format_converter_enum_conversions(
    pguidSourcePF: *const PKPixelFormatGUID,
    iIndex: U32,
    ppguidTargetPF: *mut *const PKPixelFormatGUID,
) -> ERR {
    let mut iCurrIdx: U32 = 0;
    let mut i: U32 = 0;
    let mut errResult = WMP_errIndexNotFound;

    *ppguidTargetPF = std::ptr::addr_of!(GUID_PKPixelFormatDontCare);
    while (i as usize) < S_PC_INFO.len() {
        if is_equal_guid(
            (*S_PC_INFO.as_ptr().add(i as usize)).pGUIDPixFmtFrom,
            pguidSourcePF,
        ) != 0
        {
            if iCurrIdx == iIndex {
                errResult = WMP_errSuccess;
                *ppguidTargetPF = (*S_PC_INFO.as_ptr().add(i as usize)).pGUIDPixFmtTo;
                break;
            }
            iCurrIdx += 1;
        }
        i += 1;
    }

    errResult
}

/// Original function: `PKFormatConverter_GetPixelFormat` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2286`.
pub unsafe fn pk_format_converter_get_pixel_format(
    pFC: *mut tagPKFormatConverter,
    pPF: *mut PKPixelFormatGUID,
) -> ERR {
    *pPF = (*pFC).enPixelFormat;

    WMP_errSuccess
}

/// Original function: `PKFormatConverter_GetSourcePixelFormat` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2293`.
pub unsafe fn pk_format_converter_get_source_pixel_format(
    pFC: *mut tagPKFormatConverter,
    pPF: *mut PKPixelFormatGUID,
) -> ERR {
    ((*(*pFC).pDecoder).GetPixelFormat.unwrap_unchecked())((*pFC).pDecoder, pPF)
}

/// Original function: `PKFormatConverter_GetSize` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2298`.
pub unsafe fn pk_format_converter_get_size(
    pFC: *mut tagPKFormatConverter,
    piWidth: *mut I32,
    piHeight: *mut I32,
) -> ERR {
    ((*(*pFC).pDecoder).GetSize.unwrap_unchecked())((*pFC).pDecoder, piWidth, piHeight)
}

/// Original function: `PKFormatConverter_GetResolution` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2303`.
pub unsafe fn pk_format_converter_get_resolution(
    pFC: *mut tagPKFormatConverter,
    pfrX: *mut Float,
    pfrY: *mut Float,
) -> ERR {
    ((*(*pFC).pDecoder).GetResolution.unwrap_unchecked())((*pFC).pDecoder, pfrX, pfrY)
}

/// Original function: `PKFormatConverter_Copy` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2308`.
pub unsafe fn pk_format_converter_copy(
    pFC: *mut tagPKFormatConverter,
    pRect: *const tagPKRect,
    pb: *mut U8,
    cbStride: U32,
) -> ERR {
    let mut err;

    err = ((*(*pFC).pDecoder).Copy.unwrap_unchecked())((*pFC).pDecoder, pRect, pb, cbStride);
    if err != WMP_errSuccess {
        return err;
    }
    err = ((*pFC).Convert.unwrap_unchecked())(pFC, pRect, pb, cbStride);

    err
}

/// Original function: `PKFormatConverter_Convert` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2319`.
pub unsafe fn pk_format_converter_convert(
    _pFC: *mut tagPKFormatConverter,
    _pRect: *const tagPKRect,
    _pb: *mut U8,
    _cbStride: U32,
) -> ERR {
    WMP_errSuccess
}

/// Original function: `PKFormatConverter_Release` at `original/jxrlib/jxrgluelib/JXRGluePFC.c:2329`.
pub unsafe fn pk_format_converter_release(ppFC: *mut *mut tagPKFormatConverter) -> ERR {
    let err;

    err = crate::jxrgluelib::jxrglue::pk_free(ppFC.cast::<*mut libc::c_void>());

    err
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jxrgluelib::jxrglue::{
        GUID_PKPixelFormat128bppRGBAFloat, GUID_PKPixelFormat16bppRGB555,
        GUID_PKPixelFormat24bppBGR, GUID_PKPixelFormat24bppRGB, GUID_PKPixelFormat32bppBGR,
        GUID_PKPixelFormat32bppBGRA, GUID_PKPixelFormat32bppRGBA, GUID_PKPixelFormat48bppRGB,
        GUID_PKPixelFormatDontCare,
    };

    #[test]
    fn half_to_float_returns_original_float_bit_patterns() {
        unsafe {
            assert_eq!(convert_half_to_float(0x0000), 0x0000_0000);
            assert_eq!(convert_half_to_float(0x8000), 0x8000_0000);
            assert_eq!(convert_half_to_float(0x0001), 0x0000_0000);
            assert_eq!(convert_half_to_float(0x3c00), 0x3f80_0000);
            assert_eq!(convert_half_to_float(0xbc00), 0xbf80_0000);
            assert_eq!(convert_half_to_float(0x7c00), 0x7f80_0000);
            assert_eq!(convert_half_to_float(0x7e00), 0x7fc0_0000);
        }
    }

    #[test]
    fn float_to_half_matches_original_threshold_and_bit_rules() {
        unsafe {
            assert_eq!(convert_float_to_half(1.0), 0x3c00);
            assert_eq!(convert_float_to_half(-2.0), 0xc000);
            assert_eq!(convert_float_to_half(0.0), 0x0000);
            assert_eq!(convert_float_to_half(-0.0), 0x8000);
            assert_eq!(convert_float_to_half(HLF_MAX * 2.0), HLF_MAX_BITS);
            assert_eq!(convert_float_to_half(-HLF_MAX * 2.0), HLF_MAX_BITS_NEG);
            assert_eq!(
                convert_float_to_half(f32::from_bits(0x7fc0_0000)),
                HLF_QNaN_BITZS
            );
        }
    }

    #[test]
    fn float_to_u8_uses_srgb_curve_and_alpha_uses_linear_scale() {
        unsafe {
            assert_eq!(convert_float_to_u8(-1.0), 0);
            assert_eq!(convert_float_to_u8(0.0), 0);
            assert_eq!(convert_float_to_u8(0.5), 188);
            assert_eq!(convert_float_to_u8(1.0), 255);
            assert_eq!(convert_float_to_u8(f32::NAN), 255);

            assert_eq!(convert_alpha_float_to_u8(-1.0), 0);
            assert_eq!(convert_alpha_float_to_u8(0.0), 0);
            assert_eq!(convert_alpha_float_to_u8(0.5), 128);
            assert_eq!(convert_alpha_float_to_u8(1.0), 255);
            assert_eq!(convert_alpha_float_to_u8(f32::NAN), 255);
        }
    }

    #[test]
    fn rgb24_bgr24_and_wrapper_swap_channels_per_row_with_stride() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 2,
        };
        let mut pixels = [1, 2, 3, 4, 5, 6, 99, 99, 10, 20, 30, 40, 50, 60, 88, 88];

        unsafe {
            assert_eq!(
                rgb24_bgr24(std::ptr::null_mut(), &rect, pixels.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(
                pixels,
                [3, 2, 1, 6, 5, 4, 99, 99, 30, 20, 10, 60, 50, 40, 88, 88]
            );
            assert_eq!(
                bgr24_rgb24(std::ptr::null_mut(), &rect, pixels.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(
                pixels,
                [1, 2, 3, 4, 5, 6, 99, 99, 10, 20, 30, 40, 50, 60, 88, 88]
            );
        }
    }

    #[test]
    fn rgb24_bgr32_and_bgr32_rgb24_expand_and_contract_in_place() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut expand = [1, 2, 3, 4, 5, 6, 77, 77];
        let mut contract = [3, 2, 1, 222, 6, 5, 4, 111];

        unsafe {
            assert_eq!(
                rgb24_bgr32(std::ptr::null_mut(), &rect, expand.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(expand, [3, 2, 1, 4, 6, 6, 4, 77]);

            assert_eq!(
                bgr32_rgb24(std::ptr::null_mut(), &rect, contract.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(contract, [1, 2, 3, 4, 5, 6, 4, 111]);
        }
    }

    #[test]
    fn rgb_and_bgr_to_gray8_match_original_integer_formula() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut rgb = [100, 80, 40, 4, 6, 8, 55, 55];
        let mut bgr = [40, 80, 100, 8, 6, 4, 55, 55];

        unsafe {
            assert_eq!(
                rgb24_gray8(std::ptr::null_mut(), &rect, rgb.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(rgb, [86, 21, 40, 4, 6, 8, 55, 55]);

            assert_eq!(
                bgr24_gray8(std::ptr::null_mut(), &rect, bgr.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(bgr, [86, 21, 40, 4, 6, 8, 55, 55]);
        }
    }

    #[test]
    fn gray8_rgb24_and_bgr24_expand_from_end_to_preserve_source_values() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let mut rgb = [7, 8, 9, 0, 0, 0, 0, 0, 0];
        let mut bgr = [10, 11, 12, 0, 0, 0, 0, 0, 0];

        unsafe {
            assert_eq!(
                gray8_rgb24(std::ptr::null_mut(), &rect, rgb.as_mut_ptr(), 9),
                WMP_errSuccess
            );
            assert_eq!(rgb, [7, 7, 7, 8, 8, 8, 9, 9, 9]);

            assert_eq!(
                gray8_bgr24(std::ptr::null_mut(), &rect, bgr.as_mut_ptr(), 9),
                WMP_errSuccess
            );
            assert_eq!(bgr, [10, 10, 10, 11, 11, 11, 12, 12, 12]);
        }
    }

    #[test]
    fn rgb48_bgr48_and_gray16_call_copy_then_apply_original_word_rules() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 6,
            Height: 1,
        };
        let mut decoder = tagPKImageDecode {
            Initialize: None,
            GetPixelFormat: None,
            GetSize: None,
            GetResolution: None,
            GetColorContext: None,
            GetDescriptiveMetadata: None,
            GetRawStream: None,
            Copy: Some(|_pID, pRect, pb, _cbStride| {
                unsafe {
                    let values: [U16; 6] = [1, 2, 3, 4, 5, 6];
                    let ps = pb.cast::<U16>();
                    let mut i = 0;
                    while i < (*pRect).Width {
                        *ps.add(i as usize) = values[i as usize];
                        i += 1;
                    }
                }
                WMP_errSuccess
            }),
            GetFrameCount: None,
            SelectFrame: None,
            Release: None,
            pStream: std::ptr::null_mut(),
            fStreamOwner: 0,
            offStart: 0,
            guidPixFormat: GUID_PKPixelFormatDontCare,
            uWidth: 0,
            uHeight: 0,
            idxCurrentLine: 0,
            fResX: 0.0,
            fResY: 0.0,
            cFrame: 0,
            WMP: tagPKImageDecodeWMP::default(),
        };
        let mut converter = tagPKFormatConverter {
            Initialize: None,
            InitializeConvert: None,
            GetPixelFormat: None,
            GetSourcePixelFormat: None,
            GetSize: None,
            GetResolution: None,
            Copy: None,
            Convert: Some(|_pFC, _pRect, _pb, _cbStride| WMP_errSuccess),
            Release: None,
            pDecoder: &mut decoder,
            enPixelFormat: GUID_PKPixelFormatDontCare,
        };
        let mut rgb_words = [0_u16; 7];
        let mut bgr_words = [0_u16; 7];

        unsafe {
            assert_eq!(
                rgb48_bgr48(&mut converter, &rect, rgb_words.as_mut_ptr().cast(), 14),
                WMP_errSuccess
            );
            assert_eq!(rgb_words, [3, 2, 1, 6, 5, 4, 0]);

            assert_eq!(
                bgr48_rgb48(&mut converter, &rect, bgr_words.as_mut_ptr().cast(), 14),
                WMP_errSuccess
            );
            assert_eq!(bgr_words, [3, 2, 1, 6, 5, 4, 0]);
        }

        unsafe {
            (*converter.pDecoder).Copy = Some(|_pID, pRect, pb, _cbStride| {
                let values: [U16; 6] = [400, 800, 1600, 1000, 2000, 3000];
                let ps = pb.cast::<U16>();
                let mut i = 0;
                while i < (*pRect).Width {
                    *ps.add(i as usize) = values[i as usize];
                    i += 1;
                }
                WMP_errSuccess
            });
        }
        let mut gray_words = [0_u16; 7];

        unsafe {
            assert_eq!(
                rgb48_gray16(&mut converter, &rect, gray_words.as_mut_ptr().cast(), 14),
                WMP_errSuccess
            );
            assert_eq!(gray_words, [716, 1641, 1600, 1000, 2000, 3000, 0]);
        }
    }

    #[test]
    fn fixed_to_float_converters_scale_by_twenty_four_fraction_bits() {
        let rect_one = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let rect_two = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut rgba = [1_i32 << 24, -(1_i32 << 23), 0, 3_i32 << 23];
        let mut rgb = [1_i32 << 24, 1_i32 << 23, -(1_i32 << 23)];
        let mut rgba_to_rgb = [
            1_i32 << 24,
            2_i32 << 24,
            3_i32 << 24,
            111,
            -(1_i32 << 24),
            0,
            1_i32 << 23,
            222,
        ];

        unsafe {
            assert_eq!(
                rgba128_fixed_rgba128_float(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgba.as_mut_ptr().cast(),
                    16,
                ),
                WMP_errSuccess
            );
            let rgba_f = std::slice::from_raw_parts(rgba.as_ptr().cast::<f32>(), 4);
            assert_eq!(rgba_f, &[1.0, -0.5, 0.0, 1.5]);

            assert_eq!(
                rgb96_fixed_rgb96_float(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgb.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            let rgb_f = std::slice::from_raw_parts(rgb.as_ptr().cast::<f32>(), 3);
            assert_eq!(rgb_f, &[1.0, 0.5, -0.5]);

            assert_eq!(
                rgb128_fixed_rgb96_float(
                    std::ptr::null_mut(),
                    &rect_two,
                    rgba_to_rgb.as_mut_ptr().cast(),
                    32,
                ),
                WMP_errSuccess
            );
            let rgb_from_rgba_f = std::slice::from_raw_parts(rgba_to_rgb.as_ptr().cast::<f32>(), 6);
            assert_eq!(rgb_from_rgba_f, &[1.0, 2.0, 3.0, -1.0, 0.0, 0.5]);
        }
    }

    #[test]
    fn float_to_fixed_converters_scale_and_round_like_original() {
        let rect_one = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut rgba_bits = [1.0_f32, 0.5, 0.25, -0.25].map(f32::to_bits);
        let mut rgb_bits = [1.0_f32, 0.5, -0.25].map(f32::to_bits);

        unsafe {
            assert_eq!(
                rgba128_float_rgba128_fixed(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgba_bits.as_mut_ptr().cast(),
                    16,
                ),
                WMP_errSuccess
            );
            let rgba_i = std::slice::from_raw_parts(rgba_bits.as_ptr().cast::<I32>(), 4);
            assert_eq!(rgba_i, &[1 << 24, 1 << 23, 1 << 22, -4194303]);

            assert_eq!(
                rgb96_float_rgb96_fixed(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgb_bits.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            let rgb_i = std::slice::from_raw_parts(rgb_bits.as_ptr().cast::<I32>(), 3);
            assert_eq!(rgb_i, &[1 << 24, 1 << 23, -4194303]);
        }
    }

    #[test]
    fn rgb96_to_rgb128_converters_match_original_sequential_in_place_expansion() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let mut fixed_bits = [
            1.0_f32, 0.5, 0.25, 2.0, 0.75, 0.25, 1.0, 1.5, 0.125, 99.0, 98.0, 97.0,
        ]
        .map(f32::to_bits);
        let mut float = [
            1.0_f32, 0.5, 0.25, 2.0, 0.75, 0.25, 1.0, 1.5, 0.125, 99.0, 98.0, 97.0,
        ];

        unsafe {
            assert_eq!(
                rgb96_float_rgb128_fixed(
                    std::ptr::null_mut(),
                    &rect,
                    fixed_bits.as_mut_ptr().cast(),
                    48,
                ),
                WMP_errSuccess
            );
            let fixed = std::slice::from_raw_parts(fixed_bits.as_ptr().cast::<I32>(), 12);
            assert_eq!(
                fixed,
                &[
                    1 << 24,
                    1 << 23,
                    1 << 22,
                    0,
                    2 << 24,
                    0,
                    0,
                    0,
                    1 << 24,
                    25165824,
                    0,
                    0,
                ]
            );

            assert_eq!(
                rgb96_float_rgb128_float(
                    std::ptr::null_mut(),
                    &rect,
                    float.as_mut_ptr().cast(),
                    48,
                ),
                WMP_errSuccess
            );
            assert_eq!(
                float,
                [1.0, 0.5, 0.25, 0.0, 2.0, 2.0, 2.0, 0.0, 1.0, 1.5, 1.0, 0.0]
            );
        }
    }

    #[test]
    fn rgb128_to_rgb96_float_and_half_converters_match_original_in_place_order() {
        let rect_float = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let rect_half = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let mut float = [1.0_f32, 2.0, 3.0, 99.0, -1.0, 0.0, 0.5, 88.0];
        let mut half_expand: [I16; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 99, 98, 97];
        let mut half_contract: [I16; 12] = [1, 2, 3, 99, 4, 5, 6, 98, 7, 8, 9, 97];

        unsafe {
            assert_eq!(
                rgb128_float_rgb96_float(
                    std::ptr::null_mut(),
                    &rect_float,
                    float.as_mut_ptr().cast(),
                    32,
                ),
                WMP_errSuccess
            );
            assert_eq!(&float[..6], &[1.0, 2.0, 3.0, -1.0, 0.0, 0.5]);

            assert_eq!(
                rgb48_half_rgb64_half(
                    std::ptr::null_mut(),
                    &rect_half,
                    half_expand.as_mut_ptr().cast(),
                    24,
                ),
                WMP_errSuccess
            );
            assert_eq!(half_expand, [1, 2, 3, 0, 4, 4, 4, 0, 7, 8, 7, 0]);

            assert_eq!(
                rgb64_half_rgb48_half(
                    std::ptr::null_mut(),
                    &rect_half,
                    half_contract.as_mut_ptr().cast(),
                    24,
                ),
                WMP_errSuccess
            );
            assert_eq!(&half_contract[..9], &[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        }
    }

    #[test]
    fn bgr24_bgr32_and_bgr32_bgr24_match_original_in_place_order() {
        let rect_expand = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let rect_contract = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut expand = [1_u8, 2, 3, 4, 5, 6, 7, 8, 9, 99, 98, 97];
        let mut contract = [1_u8, 2, 3, 99, 4, 5, 6, 98, 77, 76];

        unsafe {
            assert_eq!(
                bgr24_bgr32(std::ptr::null_mut(), &rect_expand, expand.as_mut_ptr(), 12),
                WMP_errSuccess
            );
            assert_eq!(expand, [1, 2, 3, 0, 4, 4, 4, 0, 7, 8, 7, 0]);

            assert_eq!(
                bgr32_bgr24(
                    std::ptr::null_mut(),
                    &rect_contract,
                    contract.as_mut_ptr(),
                    10,
                ),
                WMP_errSuccess
            );
            assert_eq!(contract, [1, 2, 3, 4, 5, 6, 6, 98, 77, 76]);
        }
    }

    #[test]
    fn gray_fixed_and_float_converters_use_original_scales_and_order() {
        let rect_three = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let mut gray32_fixed = [1_i32 << 24, 1_i32 << 23, -(1_i32 << 23)];
        let mut gray32_float_bits = [1.0_f32, 0.5, -0.25].map(f32::to_bits);
        let mut gray16_fixed: [I16; 6] = [1 << 13, 1 << 12, -(1 << 12), 111, 112, 113];
        let mut gray16_float_bits = [1.0_f32, 0.5, -0.25].map(f32::to_bits);

        unsafe {
            assert_eq!(
                gray32_fixed_gray32_float(
                    std::ptr::null_mut(),
                    &rect_three,
                    gray32_fixed.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            let gray32_float = std::slice::from_raw_parts(gray32_fixed.as_ptr().cast::<f32>(), 3);
            assert_eq!(gray32_float, &[1.0, 0.5, -0.5]);

            assert_eq!(
                gray32_float_gray32_fixed(
                    std::ptr::null_mut(),
                    &rect_three,
                    gray32_float_bits.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            let gray32_i = std::slice::from_raw_parts(gray32_float_bits.as_ptr().cast::<I32>(), 3);
            assert_eq!(gray32_i, &[1 << 24, 1 << 23, -4194303]);

            assert_eq!(
                gray16_fixed_gray32_float(
                    std::ptr::null_mut(),
                    &rect_three,
                    gray16_fixed.as_mut_ptr().cast(),
                    24,
                ),
                WMP_errSuccess
            );
            let gray16_float = std::slice::from_raw_parts(gray16_fixed.as_ptr().cast::<f32>(), 3);
            assert_eq!(gray16_float, &[1.0, 0.5, -0.5]);

            assert_eq!(
                gray32_float_gray16_fixed(
                    std::ptr::null_mut(),
                    &rect_three,
                    gray16_float_bits.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            let gray16_i = std::slice::from_raw_parts(gray16_float_bits.as_ptr().cast::<I16>(), 6);
            assert_eq!(&gray16_i[..3], &[1 << 13, 1 << 12, -2047]);
        }
    }

    #[test]
    fn rgb48_and_rgba64_fixed_float_converters_use_thirteen_fraction_bits() {
        let rect_rgb = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let rect_rgba = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut rgb_fixed: [I16; 12] = [
            1 << 13,
            1 << 12,
            -(1 << 12),
            2 << 12,
            3 << 12,
            1 << 11,
            101,
            102,
            103,
            104,
            105,
            106,
        ];
        let mut rgb_float_bits = [1.0_f32, 0.5, -0.25, 0.25, 1.5, 0.0].map(f32::to_bits);
        let mut rgba_fixed: [I16; 8] = [1 << 13, 1 << 12, -(1 << 12), 3 << 11, 91, 92, 93, 94];
        let mut rgba_float_bits = [1.0_f32, 0.5, -0.25, 0.75].map(f32::to_bits);

        unsafe {
            assert_eq!(
                rgb48_fixed_rgb96_float(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb_fixed.as_mut_ptr().cast(),
                    48,
                ),
                WMP_errSuccess
            );
            let rgb_float = std::slice::from_raw_parts(rgb_fixed.as_ptr().cast::<f32>(), 6);
            assert_eq!(rgb_float, &[1.0, 0.5, -0.5, 1.0, 1.5, 0.25]);

            assert_eq!(
                rgb96_float_rgb48_fixed(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb_float_bits.as_mut_ptr().cast(),
                    24,
                ),
                WMP_errSuccess
            );
            let rgb_i = std::slice::from_raw_parts(rgb_float_bits.as_ptr().cast::<I16>(), 12);
            assert_eq!(&rgb_i[..6], &[1 << 13, 1 << 12, -2047, 1 << 11, 3 << 12, 0]);

            assert_eq!(
                rgba64_fixed_rgba128_float(
                    std::ptr::null_mut(),
                    &rect_rgba,
                    rgba_fixed.as_mut_ptr().cast(),
                    32,
                ),
                WMP_errSuccess
            );
            let rgba_float = std::slice::from_raw_parts(rgba_fixed.as_ptr().cast::<f32>(), 4);
            assert_eq!(rgba_float, &[1.0, 0.5, -0.5, 0.75]);

            assert_eq!(
                rgba128_float_rgba64_fixed(
                    std::ptr::null_mut(),
                    &rect_rgba,
                    rgba_float_bits.as_mut_ptr().cast(),
                    16,
                ),
                WMP_errSuccess
            );
            let rgba_i = std::slice::from_raw_parts(rgba_float_bits.as_ptr().cast::<I16>(), 8);
            assert_eq!(&rgba_i[..4], &[1 << 13, 1 << 12, -2047, 3 << 11]);
        }
    }

    #[test]
    fn rgb64_fixed_and_rgb96_float_converters_drop_and_zero_alpha_like_original() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut fixed: [I16; 16] = [
            1 << 13,
            1 << 12,
            -(1 << 12),
            99,
            2 << 12,
            3 << 12,
            1 << 11,
            88,
            81,
            82,
            83,
            84,
            85,
            86,
            87,
            88,
        ];
        let mut float_bits = [1.0_f32, 0.5, -0.25, 0.25, 1.5, 0.0].map(f32::to_bits);

        unsafe {
            assert_eq!(
                rgb64_fixed_rgb96_float(std::ptr::null_mut(), &rect, fixed.as_mut_ptr().cast(), 64,),
                WMP_errSuccess
            );
            let float = std::slice::from_raw_parts(fixed.as_ptr().cast::<f32>(), 6);
            assert_eq!(float, &[1.0, 1.984375, 0.0, 1.0, 1.5, 0.0]);

            assert_eq!(
                rgb96_float_rgb64_fixed(
                    std::ptr::null_mut(),
                    &rect,
                    float_bits.as_mut_ptr().cast(),
                    24,
                ),
                WMP_errSuccess
            );
            let fixed_from_float =
                std::slice::from_raw_parts(float_bits.as_ptr().cast::<I16>(), 12);
            assert_eq!(
                &fixed_from_float[..8],
                &[1 << 13, 1 << 12, -2047, 0, 1 << 11, 3 << 12, 0, 0]
            );
        }
    }

    #[test]
    fn rgbe_rgb96_float_decodes_with_original_in_place_overwrite_order() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut data = [
            128_u8, 64, 32, 137, 9, 8, 7, 0, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102,
            103, 104, 105, 106,
        ];

        unsafe {
            assert_eq!(
                rgbe_rgb96_float(std::ptr::null_mut(), &rect, data.as_mut_ptr(), 24),
                WMP_errSuccess
            );
            let float = std::slice::from_raw_parts(data.as_ptr().cast::<f32>(), 6);
            assert_eq!(float, &[256.0, 0.0, 256.0, 0.0, 0.0, 0.0]);
        }
    }

    #[test]
    fn rgb96_float_rgbe_clamps_negative_values_and_uses_no_rounding() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let mut data = [
            1.0_f32, 0.5, 0.25, -1.0, 0.0, 0.0, 256.0, 128.0, 64.0, 91.0, 92.0, 93.0,
        ];

        unsafe {
            assert_eq!(
                rgb96_float_rgbe(std::ptr::null_mut(), &rect, data.as_mut_ptr().cast(), 48),
                WMP_errSuccess
            );
            let bytes = std::slice::from_raw_parts(data.as_ptr().cast::<U8>(), 12);
            assert_eq!(bytes, &[128, 64, 32, 129, 0, 0, 0, 0, 128, 64, 32, 137]);
        }
    }

    #[test]
    fn rgba_and_rgb48_half_converters_use_scalar_half_rules() {
        let rect_one = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let rect_rgb = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut rgba_half: [I16; 8] = [0x3c00, 0x4000, 0xbc00u16 as I16, 0x0000, 91, 92, 93, 94];
        let mut rgba_float_bits = [1.0_f32, -2.0, 0.0, HLF_MAX * 2.0].map(f32::to_bits);
        let mut rgb_half: [I16; 12] = [
            0x3c00,
            0x4000,
            0xbc00u16 as I16,
            0x0000,
            0x3800,
            0x4200,
            101,
            102,
            103,
            104,
            105,
            106,
        ];
        let mut rgb_float_bits = [1.0_f32, -2.0, 0.0, 0.5, HLF_MAX * 2.0, -0.0].map(f32::to_bits);

        unsafe {
            assert_eq!(
                rgba64_half_rgba128_float(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgba_half.as_mut_ptr().cast(),
                    32,
                ),
                WMP_errSuccess
            );
            let rgba_float = std::slice::from_raw_parts(rgba_half.as_ptr().cast::<f32>(), 4);
            assert_eq!(rgba_float, &[1.0, 2.0, -1.0, 0.0]);

            assert_eq!(
                rgba128_float_rgba64_half(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgba_float_bits.as_mut_ptr().cast(),
                    16,
                ),
                WMP_errSuccess
            );
            let rgba_i = std::slice::from_raw_parts(rgba_float_bits.as_ptr().cast::<U16>(), 8);
            assert_eq!(&rgba_i[..4], &[0x3c00, 0xc000, 0x0000, HLF_MAX_BITS]);

            assert_eq!(
                rgb48_half_rgb96_float(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb_half.as_mut_ptr().cast(),
                    48,
                ),
                WMP_errSuccess
            );
            let rgb_float = std::slice::from_raw_parts(rgb_half.as_ptr().cast::<f32>(), 6);
            assert_eq!(rgb_float, &[1.0, 2.0, -1.0, 0.0, 0.5, 3.0]);

            assert_eq!(
                rgb96_float_rgb48_half(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb_float_bits.as_mut_ptr().cast(),
                    24,
                ),
                WMP_errSuccess
            );
            let rgb_i = std::slice::from_raw_parts(rgb_float_bits.as_ptr().cast::<U16>(), 12);
            assert_eq!(
                &rgb_i[..6],
                &[0x3c00, 0xc000, 0x0000, 0x3800, HLF_MAX_BITS, 0x8000]
            );
        }
    }

    #[test]
    fn rgb64_and_gray_half_converters_match_original_in_place_order() {
        let rect_one = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut rgb64_half: [I16; 8] = [0x3c00, 0x4000, 0x4200, 99, 91, 92, 93, 94];
        let mut rgb64_float_bits = [1.0_f32, -2.0, 0.5].map(f32::to_bits);
        let mut gray_half: [I16; 4] = [0x3c00, 0x4000, 91, 92];
        let mut gray_float_bits = [1.0_f32, -2.0].map(f32::to_bits);

        unsafe {
            assert_eq!(
                rgb64_half_rgb96_float(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgb64_half.as_mut_ptr().cast(),
                    32,
                ),
                WMP_errSuccess
            );
            let rgb_float = std::slice::from_raw_parts(rgb64_half.as_ptr().cast::<f32>(), 3);
            assert_eq!(rgb_float, &[1.0, 1.875, 0.0]);

            assert_eq!(
                rgb96_float_rgb64_half(
                    std::ptr::null_mut(),
                    &rect_one,
                    rgb64_float_bits.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            let rgb_i = std::slice::from_raw_parts(rgb64_float_bits.as_ptr().cast::<U16>(), 6);
            assert_eq!(&rgb_i[..4], &[0x3c00, 0xc000, 0x3800, 0x0000]);

            assert_eq!(
                gray16_half_gray32_float(
                    std::ptr::null_mut(),
                    &rect_one,
                    gray_half.as_mut_ptr().cast(),
                    16,
                ),
                WMP_errSuccess
            );
            let gray_float = std::slice::from_raw_parts(gray_half.as_ptr().cast::<f32>(), 1);
            assert_eq!(gray_float, &[1.0]);

            assert_eq!(
                gray32_float_gray16_half(
                    std::ptr::null_mut(),
                    &rect_one,
                    gray_float_bits.as_mut_ptr().cast(),
                    8,
                ),
                WMP_errSuccess
            );
            let gray_i = std::slice::from_raw_parts(gray_float_bits.as_ptr().cast::<U16>(), 4);
            assert_eq!(gray_i[0], 0x3c00);
        }
    }

    #[test]
    fn packed_rgb555_and_rgb565_converters_match_original_bit_layouts() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut rgb555 = [((17_u16 << 10) | (9 << 5) | 3), 0, 0];
        let mut rgb565 = [((17_u16 << 11) | (41 << 5) | 3), 0, 0];
        let mut rgb_to_555 = [0xf8_u8, 0x80, 0x18, 0, 0, 0];
        let mut rgb_to_565 = [0xf8_u8, 0x84, 0x18, 0, 0, 0];

        unsafe {
            assert_eq!(
                rgb555_rgb24(std::ptr::null_mut(), &rect, rgb555.as_mut_ptr().cast(), 6),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb555.as_ptr().cast::<U8>(), 3),
                &[136, 72, 24]
            );

            assert_eq!(
                rgb565_rgb24(std::ptr::null_mut(), &rect, rgb565.as_mut_ptr().cast(), 6),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb565.as_ptr().cast::<U8>(), 3),
                &[136, 164, 24]
            );

            assert_eq!(
                rgb24_rgb555(std::ptr::null_mut(), &rect, rgb_to_555.as_mut_ptr(), 6),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb_to_555.as_ptr().cast::<U16>(), 1)[0],
                0x7e03
            );

            assert_eq!(
                rgb24_rgb565(std::ptr::null_mut(), &rect, rgb_to_565.as_mut_ptr(), 6),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb_to_565.as_ptr().cast::<U16>(), 1)[0],
                0xfc23
            );
        }
    }

    #[test]
    fn packed_rgb101010_converters_match_original_bit_layouts() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let packed = (3_u32 << 30) | (0x155 << 20) | (0x2aa << 10) | 0x03f;
        let mut rgb101010 = [packed, 0, 0];
        let mut rgb48: [U16; 6] = [0xffc0, 0x8040, 0x0100, 0, 0, 0];

        unsafe {
            assert_eq!(
                rgb101010_rgb48(
                    std::ptr::null_mut(),
                    &rect,
                    rgb101010.as_mut_ptr().cast(),
                    12,
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb101010.as_ptr().cast::<U16>(), 3),
                &[0x5540, 0xaa80, 0x0fc0]
            );

            assert_eq!(
                rgb48_rgb101010(std::ptr::null_mut(), &rect, rgb48.as_mut_ptr().cast(), 12),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb48.as_ptr().cast::<U32>(), 1)[0],
                0xfff8_0404
            );
        }
    }

    #[test]
    fn rgba32_bgra32_and_wrapper_swap_red_blue_per_pixel() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut direct = [1_u8, 2, 3, 4, 5, 6, 7, 8];
        let mut wrapper = [9_u8, 10, 11, 12, 13, 14, 15, 16];

        unsafe {
            assert_eq!(
                rgba32_bgra32(std::ptr::null_mut(), &rect, direct.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(direct, [3, 2, 1, 4, 7, 6, 5, 8]);

            assert_eq!(
                bgra32_rgba32(std::ptr::null_mut(), &rect, wrapper.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(wrapper, [11, 10, 9, 12, 15, 14, 13, 16]);
        }
    }

    #[test]
    fn black_white_gray8_expands_bits_and_respects_inversion_flag() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 10,
            Height: 1,
        };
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
            fStreamOwner: 0,
            offStart: 0,
            guidPixFormat: GUID_PKPixelFormatDontCare,
            uWidth: 0,
            uHeight: 0,
            idxCurrentLine: 0,
            fResX: 0.0,
            fResY: 0.0,
            cFrame: 0,
            WMP: tagPKImageDecodeWMP {
                wmiSCP: tagWmpStrCodecParam {
                    bBlackWhite: 0,
                    ..Default::default()
                },
                ..Default::default()
            },
        };
        let mut converter = tagPKFormatConverter {
            Initialize: None,
            InitializeConvert: None,
            GetPixelFormat: None,
            GetSourcePixelFormat: None,
            GetSize: None,
            GetResolution: None,
            Copy: None,
            Convert: None,
            Release: None,
            pDecoder: &mut decoder,
            enPixelFormat: GUID_PKPixelFormatDontCare,
        };
        let mut normal = [0b1010_0101_u8, 0b0100_0000, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut inverted = normal;

        unsafe {
            assert_eq!(
                black_white_gray8(&mut converter, &rect, normal.as_mut_ptr(), 10),
                WMP_errSuccess
            );
            assert_eq!(
                normal,
                [0xff, 0x00, 0xff, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0xff]
            );

            (*converter.pDecoder).WMP.wmiSCP.bBlackWhite = 1;
            assert_eq!(
                black_white_gray8(&mut converter, &rect, inverted.as_mut_ptr(), 10),
                WMP_errSuccess
            );
            assert_eq!(
                inverted,
                [0x00, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0x00]
            );
        }
    }

    #[test]
    fn gray16_rgb48_and_rgba64_downconvert_by_high_byte() {
        let rect_gray = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let rect_rgb = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let rect_rgba = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut gray: [U16; 4] = [0x1200, 0xabcd, 0x00ff, 0x7777];
        let mut rgb: [U16; 8] = [
            0x1200, 0x3400, 0x5600, 0xabcd, 0x0100, 0xff00, 0x7777, 0x8888,
        ];
        let mut rgba: [U16; 4] = [0x1200, 0x3400, 0x5600, 0xabcd];

        unsafe {
            assert_eq!(
                gray16_gray8(
                    std::ptr::null_mut(),
                    &rect_gray,
                    gray.as_mut_ptr().cast(),
                    8
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(gray.as_ptr().cast::<U8>(), 3),
                &[0x12, 0xab, 0x00]
            );

            assert_eq!(
                rgb48_rgb24(std::ptr::null_mut(), &rect_rgb, rgb.as_mut_ptr().cast(), 16),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb.as_ptr().cast::<U8>(), 6),
                &[0x12, 0x34, 0x56, 0xab, 0x01, 0xff]
            );

            assert_eq!(
                rgba64_rgba32(
                    std::ptr::null_mut(),
                    &rect_rgba,
                    rgba.as_mut_ptr().cast(),
                    8
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgba.as_ptr().cast::<U8>(), 4),
                &[0x12, 0x34, 0x56, 0xab]
            );
        }
    }

    #[test]
    fn float_downconverters_use_scalar_u8_rules_and_drop_alpha_lanes() {
        let rect_gray = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let rect_rgb = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut gray: [Float; 4] = [-0.25, 0.0, 1.0, 0.5];
        let mut rgb96: [Float; 8] = [0.0, 1.0, 2.0, -1.0, 0.0, 1.0, 0.25, 0.5];
        let mut rgb128: [Float; 8] = [0.0, 1.0, 2.0, 99.0, -1.0, 0.0, 1.0, 77.0];

        unsafe {
            assert_eq!(
                gray32_float_gray8(
                    std::ptr::null_mut(),
                    &rect_gray,
                    gray.as_mut_ptr().cast(),
                    16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(gray.as_ptr().cast::<U8>(), 3),
                &[0x00, 0x00, 0xff]
            );

            assert_eq!(
                rgb96_float_rgb24(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb96.as_mut_ptr().cast(),
                    32
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb96.as_ptr().cast::<U8>(), 6),
                &[0x00, 0xff, 0xff, 0x00, 0x00, 0xff]
            );

            assert_eq!(
                rgb128_float_rgb24(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb128.as_mut_ptr().cast(),
                    32
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb128.as_ptr().cast::<U8>(), 6),
                &[0x00, 0xff, 0xff, 0x00, 0x00, 0xff]
            );
        }
    }

    #[test]
    fn rgba_float_and_fixed_gray_downconverters_use_original_scales() {
        let rect_rgba = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let rect_gray = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let mut rgba: [Float; 4] = [0.0, 1.0, 2.0, 0.5];
        let mut gray16: [I16; 4] = [-1, 0, 8192, 1234];
        let mut gray32: [I32; 4] = [-1, 0, 16_777_216, 1234];

        unsafe {
            assert_eq!(
                rgba128_float_rgba32(
                    std::ptr::null_mut(),
                    &rect_rgba,
                    rgba.as_mut_ptr().cast(),
                    16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgba.as_ptr().cast::<U8>(), 4),
                &[0x00, 0xff, 0xff, 0x80]
            );

            assert_eq!(
                gray16_fixed_gray8(
                    std::ptr::null_mut(),
                    &rect_gray,
                    gray16.as_mut_ptr().cast(),
                    8
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(gray16.as_ptr().cast::<U8>(), 3),
                &[0x00, 0x00, 0xff]
            );

            assert_eq!(
                gray32_fixed_gray8(
                    std::ptr::null_mut(),
                    &rect_gray,
                    gray32.as_mut_ptr().cast(),
                    16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(gray32.as_ptr().cast::<U8>(), 3),
                &[0x00, 0x00, 0xff]
            );
        }
    }

    #[test]
    fn fixed_rgb_downconverters_scale_and_ignore_alpha_source_lanes() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut rgb48: [I16; 8] = [-1, 0, 8192, 8192, 16384, 4096, 1234, 5678];
        let mut rgb64: [I16; 8] = [-1, 0, 8192, 30000, 8192, 16384, 4096, -30000];
        let mut rgb96: [I32; 8] = [
            -1, 0, 16_777_216, 16_777_216, 33_554_432, 8_388_608, 1234, 5678,
        ];
        let mut rgb128: [I32; 8] = [
            -1,
            0,
            16_777_216,
            99_999_999,
            16_777_216,
            33_554_432,
            8_388_608,
            -99_999_999,
        ];

        unsafe {
            assert_eq!(
                rgb48_fixed_rgb24(std::ptr::null_mut(), &rect, rgb48.as_mut_ptr().cast(), 16),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb48.as_ptr().cast::<U8>(), 6),
                &[0x00, 0x00, 0xff, 0xff, 0xff, 0xbc]
            );

            assert_eq!(
                rgb64_fixed_rgb24(std::ptr::null_mut(), &rect, rgb64.as_mut_ptr().cast(), 16),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb64.as_ptr().cast::<U8>(), 6),
                &[0x00, 0x00, 0xff, 0xff, 0xff, 0xbc]
            );

            assert_eq!(
                rgb96_fixed_rgb24(std::ptr::null_mut(), &rect, rgb96.as_mut_ptr().cast(), 32),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb96.as_ptr().cast::<U8>(), 6),
                &[0x00, 0x00, 0xff, 0xff, 0xff, 0xbc]
            );

            assert_eq!(
                rgb128_fixed_rgb24(std::ptr::null_mut(), &rect, rgb128.as_mut_ptr().cast(), 32),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb128.as_ptr().cast::<U8>(), 6),
                &[0x00, 0x00, 0xff, 0xff, 0xff, 0xbc]
            );
        }
    }

    #[test]
    fn fixed_rgba_downconverters_use_alpha_linear_scale() {
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut rgba64: [I16; 4] = [-1, 0, 8192, 4096];
        let mut rgba128: [I32; 4] = [-1, 0, 16_777_216, 8_388_608];

        unsafe {
            assert_eq!(
                rgba64_fixed_rgba32(std::ptr::null_mut(), &rect, rgba64.as_mut_ptr().cast(), 8),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgba64.as_ptr().cast::<U8>(), 4),
                &[0x00, 0x00, 0xff, 0x80]
            );

            assert_eq!(
                rgba128_fixed_rgba32(std::ptr::null_mut(), &rect, rgba128.as_mut_ptr().cast(), 16),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgba128.as_ptr().cast::<U8>(), 4),
                &[0x00, 0x00, 0xff, 0x80]
            );
        }
    }

    #[test]
    fn half_downconverters_use_scalar_half_and_u8_rules() {
        let rect_gray = tagPKRect {
            X: 0,
            Y: 0,
            Width: 3,
            Height: 1,
        };
        let rect_rgb = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let rect_rgba = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let mut gray: [U16; 4] = [0xbc00, 0x0000, 0x3c00, 0x3800];
        let mut rgb48: [U16; 8] = [0x0000, 0x3c00, 0x3800, 0xbc00, 0x0000, 0x3c00, 91, 92];
        let mut rgb64: [U16; 8] = [
            0x0000, 0x3c00, 0x3800, 0x7bff, 0xbc00, 0x0000, 0x3c00, 0x7bff,
        ];
        let mut rgba: [U16; 4] = [0xbc00, 0x0000, 0x3c00, 0x3800];

        unsafe {
            assert_eq!(
                gray16_half_gray8(
                    std::ptr::null_mut(),
                    &rect_gray,
                    gray.as_mut_ptr().cast(),
                    8
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(gray.as_ptr().cast::<U8>(), 3),
                &[0x00, 0x00, 0xff]
            );

            assert_eq!(
                rgb48_half_rgb24(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb48.as_mut_ptr().cast(),
                    16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb48.as_ptr().cast::<U8>(), 6),
                &[0x00, 0xff, 0xbc, 0x00, 0x00, 0xff]
            );

            assert_eq!(
                rgb64_half_rgb24(
                    std::ptr::null_mut(),
                    &rect_rgb,
                    rgb64.as_mut_ptr().cast(),
                    16
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgb64.as_ptr().cast::<U8>(), 6),
                &[0x00, 0xff, 0xbc, 0x00, 0x00, 0xff]
            );

            assert_eq!(
                rgba64_half_rgba32(
                    std::ptr::null_mut(),
                    &rect_rgba,
                    rgba.as_mut_ptr().cast(),
                    8
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(rgba.as_ptr().cast::<U8>(), 4),
                &[0x00, 0x00, 0xff, 0x80]
            );
        }
    }

    #[test]
    fn packed_rgb101010_and_rgbe_downconvert_to_rgb24() {
        let rect_packed = tagPKRect {
            X: 0,
            Y: 0,
            Width: 1,
            Height: 1,
        };
        let rect_rgbe = tagPKRect {
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
        };
        let mut packed = [(3_u32 << 30) | (0x3ff << 20) | (0x200 << 10) | 0x004, 0];
        let mut rgbe = [128_u8, 64, 0, 128, 255, 255, 255, 0];

        unsafe {
            assert_eq!(
                rgb101010_rgb24(
                    std::ptr::null_mut(),
                    &rect_packed,
                    packed.as_mut_ptr().cast(),
                    8
                ),
                WMP_errSuccess
            );
            assert_eq!(
                std::slice::from_raw_parts(packed.as_ptr().cast::<U8>(), 3),
                &[0xff, 0x80, 0x01]
            );

            assert_eq!(
                rgbe_rgb24(std::ptr::null_mut(), &rect_rgbe, rgbe.as_mut_ptr(), 8),
                WMP_errSuccess
            );
            assert_eq!(&rgbe[..6], &[0xbc, 0x89, 0x00, 0x00, 0x00, 0x00]);
        }
    }

    #[test]
    fn format_converter_initialize_convert_uses_table_and_extension_remaps() {
        let mut converter = tagPKFormatConverter {
            Initialize: None,
            InitializeConvert: None,
            GetPixelFormat: None,
            GetSourcePixelFormat: None,
            GetSize: None,
            GetResolution: None,
            Copy: None,
            Convert: Some(pk_format_converter_convert),
            Release: None,
            pDecoder: std::ptr::null_mut(),
            enPixelFormat: GUID_PKPixelFormatDontCare,
        };
        let mut bmp = [
            b'.' as libc::c_char,
            b'b' as libc::c_char,
            b'm' as libc::c_char,
            b'p' as libc::c_char,
            0,
        ];
        let mut tif = [
            b'.' as libc::c_char,
            b't' as libc::c_char,
            b'i' as libc::c_char,
            b'f' as libc::c_char,
            0,
        ];

        unsafe {
            assert_eq!(
                pk_format_converter_initialize_convert(
                    &mut converter,
                    GUID_PKPixelFormat24bppRGB,
                    bmp.as_mut_ptr(),
                    GUID_PKPixelFormat24bppRGB,
                ),
                WMP_errSuccess
            );
            assert_eq!(converter.Convert.unwrap() as usize, rgb24_bgr24 as usize);
            assert!(is_equal_guid(&converter.enPixelFormat, &GUID_PKPixelFormat24bppRGB) != 0);

            converter.Convert = Some(pk_format_converter_convert);
            assert_eq!(
                pk_format_converter_initialize_convert(
                    &mut converter,
                    GUID_PKPixelFormat32bppRGBA,
                    tif.as_mut_ptr(),
                    GUID_PKPixelFormat32bppBGRA,
                ),
                WMP_errSuccess
            );
            assert_eq!(
                converter.Convert.unwrap() as usize,
                pk_format_converter_convert as usize
            );
            assert!(is_equal_guid(&converter.enPixelFormat, &GUID_PKPixelFormat32bppBGRA) != 0);
        }
    }

    #[test]
    fn format_converter_initialize_convert_allows_noop_pairs_and_rejects_unknown_pairs() {
        let mut converter = tagPKFormatConverter {
            Initialize: None,
            InitializeConvert: None,
            GetPixelFormat: None,
            GetSourcePixelFormat: None,
            GetSize: None,
            GetResolution: None,
            Copy: None,
            Convert: Some(pk_format_converter_convert),
            Release: None,
            pDecoder: std::ptr::null_mut(),
            enPixelFormat: GUID_PKPixelFormatDontCare,
        };

        unsafe {
            assert_eq!(
                pk_format_converter_initialize_convert(
                    &mut converter,
                    GUID_PKPixelFormat128bppRGBFloat,
                    std::ptr::null_mut(),
                    GUID_PKPixelFormat128bppRGBAFloat,
                ),
                WMP_errSuccess
            );
            assert_eq!(
                converter.Convert.unwrap() as usize,
                pk_format_converter_convert as usize
            );

            assert_eq!(
                pk_format_converter_initialize_convert(
                    &mut converter,
                    GUID_PKPixelFormat8bppGray,
                    std::ptr::null_mut(),
                    GUID_PKPixelFormat16bppRGB555,
                ),
                WMP_errUnsupportedFormat
            );
        }
    }

    #[test]
    fn format_converter_initialize_gets_source_format_and_sets_decoder_after_success() {
        let mut decoder = tagPKImageDecode {
            Initialize: None,
            GetPixelFormat: Some(|_pID, pPF| {
                unsafe {
                    *pPF = GUID_PKPixelFormat24bppRGB;
                }
                WMP_errSuccess
            }),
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
            fStreamOwner: 0,
            offStart: 0,
            guidPixFormat: GUID_PKPixelFormatDontCare,
            uWidth: 0,
            uHeight: 0,
            idxCurrentLine: 0,
            fResX: 0.0,
            fResY: 0.0,
            cFrame: 0,
            WMP: tagPKImageDecodeWMP::default(),
        };
        let mut converter = tagPKFormatConverter {
            Initialize: None,
            InitializeConvert: None,
            GetPixelFormat: None,
            GetSourcePixelFormat: None,
            GetSize: None,
            GetResolution: None,
            Copy: None,
            Convert: Some(pk_format_converter_convert),
            Release: None,
            pDecoder: std::ptr::null_mut(),
            enPixelFormat: GUID_PKPixelFormatDontCare,
        };

        unsafe {
            assert_eq!(
                pk_format_converter_initialize(
                    &mut converter,
                    &mut decoder,
                    std::ptr::null_mut(),
                    GUID_PKPixelFormat24bppBGR,
                ),
                WMP_errSuccess
            );
            assert_eq!(converter.pDecoder, &mut decoder as *mut tagPKImageDecode);
            assert_eq!(converter.Convert.unwrap() as usize, rgb24_bgr24 as usize);
        }
    }

    #[test]
    fn format_converter_enum_conversions_returns_targets_in_table_order() {
        let mut target: *const PKPixelFormatGUID = std::ptr::null();

        unsafe {
            assert_eq!(
                pk_format_converter_enum_conversions(&GUID_PKPixelFormat24bppRGB, 0, &mut target),
                WMP_errSuccess
            );
            assert!(is_equal_guid(target, &GUID_PKPixelFormat24bppBGR) != 0);

            assert_eq!(
                pk_format_converter_enum_conversions(&GUID_PKPixelFormat24bppRGB, 1, &mut target),
                WMP_errSuccess
            );
            assert!(is_equal_guid(target, &GUID_PKPixelFormat32bppBGR) != 0);

            assert_eq!(
                pk_format_converter_enum_conversions(&GUID_PKPixelFormat48bppRGB, 99, &mut target),
                WMP_errIndexNotFound
            );
            assert!(is_equal_guid(target, &GUID_PKPixelFormatDontCare) != 0);
        }
    }
}
