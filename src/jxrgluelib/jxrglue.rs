// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::common::include::guiddef::{is_equal_guid, GUID};
use crate::image::sys::strcodec::{create_ws_file, create_ws_memory};
use crate::image::sys::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMImageInfo, tagCWMTranscodingParam, WMPStream, BITSTREAMFORMAT,
    ORIENTATION, SUBBAND,
};
use crate::jxrgluelib::jxrglue_jxr::{pk_image_decode_create_wmp, pk_image_encode_create_wmp};
use crate::jxrgluelib::jxrglue_pfc::{
    pk_format_converter_convert, pk_format_converter_copy, pk_format_converter_get_pixel_format,
    pk_format_converter_get_resolution, pk_format_converter_get_size,
    pk_format_converter_get_source_pixel_format, pk_format_converter_initialize,
    pk_format_converter_initialize_convert, pk_format_converter_release,
};
use crate::jxrgluelib::jxrmeta::{tagWmpDEMisc, DESCRIPTIVEMETADATA};
use crate::{
    Bool, CccOpaque, CccTodo, WMP_errAbstractMethod, WMP_errNotYetImplemented, WMP_errOutOfMemory,
    WMP_errSuccess, WMP_errUnsupportedFormat, ERR, FALSE, I32, TRUE, U32, U8,
};

pub type PKIID = U32;
pub type ULong = crate::ULong;
pub type Long = libc::c_long;
pub type BANDEDENCSTATE = libc::c_int;

pub const BANDEDENCSTATE_UNINITIALIZED: BANDEDENCSTATE = 0;
pub const BANDEDENCSTATE_INIT: BANDEDENCSTATE = 1;
pub const BANDEDENCSTATE_ENCODING: BANDEDENCSTATE = 2;
pub const BANDEDENCSTATE_TERMINATED: BANDEDENCSTATE = 3;
pub const BANDEDENCSTATE_NONBANDEDENCODE: BANDEDENCSTATE = 4;
pub type Float = f32;
pub type PKPixelFormatGUID = GUID;
pub type WMP_GRBIT = libc::c_ulong;
pub type COLORFORMAT = libc::c_int;
pub type BITDEPTH_BITS = libc::c_int;
pub type PKCreateStreamFn = unsafe fn(*mut *mut tagPKStream) -> ERR;
pub type PKCreateStreamFromFilenameFn =
    unsafe fn(*mut *mut WMPStream, *const libc::c_char, *const libc::c_char) -> ERR;
pub type PKCreateStreamFromMemoryFn =
    unsafe fn(*mut *mut WMPStream, *mut libc::c_void, usize) -> ERR;
pub type PKFactoryReleaseFn = unsafe fn(*mut *mut tagPKFactory) -> ERR;
pub type PKStreamInitializeFromFilenameFn = unsafe fn(*const libc::c_char, ULong) -> ERR;
pub type PKStreamReleaseFn = unsafe fn() -> ERR;
pub type PKCodecFactoryCreateCodecFn = unsafe fn(*const PKIID, *mut *mut libc::c_void) -> ERR;
pub type PKCodecFactoryCreateDecoderFromFileFn =
    unsafe fn(*const libc::c_char, *mut *mut tagPKImageDecode) -> ERR;
pub type PKCodecFactoryCreateFormatConverterFn = unsafe fn(*mut *mut tagPKFormatConverter) -> ERR;
pub type PKCodecFactoryReleaseFn = unsafe fn(*mut *mut tagPKCodecFactory) -> ERR;
pub type PKFormatConverterInitializeFn = unsafe fn(
    *mut tagPKFormatConverter,
    *mut tagPKImageDecode,
    *mut libc::c_char,
    PKPixelFormatGUID,
) -> ERR;
pub type PKFormatConverterInitializeConvertFn = unsafe fn(
    *mut tagPKFormatConverter,
    PKPixelFormatGUID,
    *mut libc::c_char,
    PKPixelFormatGUID,
) -> ERR;
pub type PKFormatConverterGetPixelFormatFn =
    unsafe fn(*mut tagPKFormatConverter, *mut PKPixelFormatGUID) -> ERR;
pub type PKFormatConverterGetSizeFn =
    unsafe fn(*mut tagPKFormatConverter, *mut I32, *mut I32) -> ERR;
pub type PKFormatConverterGetResolutionFn =
    unsafe fn(*mut tagPKFormatConverter, *mut Float, *mut Float) -> ERR;
pub type PKFormatConverterCopyFn =
    unsafe fn(*mut tagPKFormatConverter, *const tagPKRect, *mut U8, U32) -> ERR;
pub type PKFormatConverterReleaseFn = unsafe fn(*mut *mut tagPKFormatConverter) -> ERR;
pub type PKImageDecodeGetPixelFormatFn =
    unsafe fn(*mut tagPKImageDecode, *mut PKPixelFormatGUID) -> ERR;
pub type PKImageDecodeInitializeFn = unsafe fn(*mut tagPKImageDecode, *mut WMPStream) -> ERR;
pub type PKImageDecodeGetSizeFn = unsafe fn(*mut tagPKImageDecode, *mut I32, *mut I32) -> ERR;
pub type PKImageDecodeGetResolutionFn =
    unsafe fn(*mut tagPKImageDecode, *mut Float, *mut Float) -> ERR;
pub type PKImageDecodeGetColorContextFn =
    unsafe fn(*mut tagPKImageDecode, *mut U8, *mut U32) -> ERR;
pub type PKImageDecodeGetDescriptiveMetadataFn =
    unsafe fn(*mut tagPKImageDecode, *mut DESCRIPTIVEMETADATA) -> ERR;
pub type PKImageDecodeGetRawStreamFn = unsafe fn(*mut tagPKImageDecode, *mut *mut WMPStream) -> ERR;
pub type PKImageDecodeCopyFn =
    unsafe fn(*mut tagPKImageDecode, *const tagPKRect, *mut U8, U32) -> ERR;
pub type PKImageDecodeGetFrameCountFn = unsafe fn(*mut tagPKImageDecode, *mut U32) -> ERR;
pub type PKImageDecodeSelectFrameFn = unsafe fn(*mut tagPKImageDecode, U32) -> ERR;
pub type PKImageDecodeReleaseFn = unsafe fn(*mut *mut tagPKImageDecode) -> ERR;
pub type PKImageEncodeInitializeFn =
    unsafe fn(*mut tagPKImageEncode, *mut WMPStream, *mut libc::c_void, usize) -> ERR;
pub type PKImageEncodeTerminateFn = unsafe fn(*mut tagPKImageEncode) -> ERR;
pub type PKImageEncodeSetPixelFormatFn = unsafe fn(*mut tagPKImageEncode, PKPixelFormatGUID) -> ERR;
pub type PKImageEncodeSetSizeFn = unsafe fn(*mut tagPKImageEncode, I32, I32) -> ERR;
pub type PKImageEncodeSetResolutionFn = unsafe fn(*mut tagPKImageEncode, Float, Float) -> ERR;
pub type PKImageEncodeSetColorContextFn = unsafe fn(*mut tagPKImageEncode, *const U8, U32) -> ERR;
pub type PKImageEncodeSetDescriptiveMetadataFn =
    unsafe fn(*mut tagPKImageEncode, *const DESCRIPTIVEMETADATA) -> ERR;
pub type PKImageEncodeWritePixelsFn = unsafe fn(*mut tagPKImageEncode, U32, *mut U8, U32) -> ERR;
pub type PKImageEncodeWriteSourceFn =
    unsafe fn(*mut tagPKImageEncode, *mut tagPKFormatConverter, *mut tagPKRect) -> ERR;
pub type PKImageEncodeWritePixelsBandedBeginFn =
    unsafe fn(*mut tagPKImageEncode, *mut WMPStream) -> ERR;
pub type PKImageEncodeWritePixelsBandedFn =
    unsafe fn(*mut tagPKImageEncode, U32, *mut U8, U32, Bool) -> ERR;
pub type PKImageEncodeWritePixelsBandedEndFn = unsafe fn(*mut tagPKImageEncode) -> ERR;
pub type PKImageEncodeTranscodeFn =
    unsafe fn(*mut tagPKImageEncode, *mut tagPKImageDecode, *mut tagCWMTranscodingParam) -> ERR;
pub type PKImageEncodeCreateNewFrameFn =
    unsafe fn(*mut tagPKImageEncode, *mut libc::c_void, usize) -> ERR;
pub type PKImageEncodeReleaseFn = unsafe fn(*mut *mut tagPKImageEncode) -> ERR;

pub const BD_1: BITDEPTH_BITS = 0;
pub const BD_8: BITDEPTH_BITS = 1;
pub const BD_16: BITDEPTH_BITS = 2;
pub const BD_16S: BITDEPTH_BITS = 3;
pub const BD_16F: BITDEPTH_BITS = 4;
pub const BD_32: BITDEPTH_BITS = 5;
pub const BD_32S: BITDEPTH_BITS = 6;
pub const BD_32F: BITDEPTH_BITS = 7;
pub const BD_5: BITDEPTH_BITS = 8;
pub const BD_10: BITDEPTH_BITS = 9;
pub const BD_565: BITDEPTH_BITS = 10;
pub const BD_1alt: BITDEPTH_BITS = 0xf;

pub const Y_ONLY: COLORFORMAT = 0;
pub const YUV_420: COLORFORMAT = 1;
pub const YUV_422: COLORFORMAT = 2;
pub const YUV_444: COLORFORMAT = 3;
pub const CMYK: COLORFORMAT = 4;
pub const NCOMPONENT: COLORFORMAT = 6;
pub const CF_RGB: COLORFORMAT = 7;
pub const CF_RGBE: COLORFORMAT = 8;
pub const CFT_MAX: COLORFORMAT = 9;

pub const PK_PI_W0: U32 = 0;
pub const PK_PI_B0: U32 = 1;
pub const PK_PI_RGB: U32 = 2;
pub const PK_PI_CMYK: U32 = 5;
pub const PK_PI_NCH: U32 = 100;
pub const PK_PI_RGBE: U32 = 101;

pub const PK_pixfmtNul: WMP_GRBIT = 0x00000000;
pub const PK_pixfmtHasAlpha: WMP_GRBIT = 0x00000010;
pub const PK_pixfmtPreMul: WMP_GRBIT = 0x00000020;
pub const PK_pixfmtBGR: WMP_GRBIT = 0x00000040;

pub const LOOKUP_FORWARD: U8 = 0;
pub const LOOKUP_BACKWARD_TIF: U8 = 1;

pub static IID_PKImageScanEncode: PKIID = 1;
pub static IID_PKImageFrameEncode: PKIID = 2;
pub static IID_PKImageUnsupported: PKIID = 100;
pub static IID_PKImageWmpEncode: PKIID = 101;
pub static IID_PKImageWmpDecode: PKIID = 201;

static SZ_EXT_JXR: [libc::c_char; 5] = [
    b'.' as libc::c_char,
    b'j' as libc::c_char,
    b'x' as libc::c_char,
    b'r' as libc::c_char,
    0,
];
static SZ_EXT_WDP: [libc::c_char; 5] = [
    b'.' as libc::c_char,
    b'w' as libc::c_char,
    b'd' as libc::c_char,
    b'p' as libc::c_char,
    0,
];
static SZ_EXT_HDP: [libc::c_char; 5] = [
    b'.' as libc::c_char,
    b'h' as libc::c_char,
    b'd' as libc::c_char,
    b'p' as libc::c_char,
    0,
];

macro_rules! guid {
    ($data1:expr, $data2:expr, $data3:expr, $d0:expr, $d1:expr, $d2:expr, $d3:expr, $d4:expr, $d5:expr, $d6:expr, $d7:expr) => {
        GUID {
            Data1: $data1,
            Data2: $data2,
            Data3: $data3,
            Data4: [$d0, $d1, $d2, $d3, $d4, $d5, $d6, $d7],
        }
    };
}

macro_rules! pk_guid {
    ($hash:expr) => {
        guid!(0x6fddc324, 0x4e03, 0x4bfe, 0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, $hash)
    };
}

pub static GUID_PKPixelFormatDontCare: GUID = pk_guid!(0x00);
pub static GUID_PKPixelFormatBlackWhite: GUID = pk_guid!(0x05);
pub static GUID_PKPixelFormat8bppGray: GUID = pk_guid!(0x08);
pub static GUID_PKPixelFormat16bppGray: GUID = pk_guid!(0x0b);
pub static GUID_PKPixelFormat16bppGrayFixedPoint: GUID = pk_guid!(0x13);
pub static GUID_PKPixelFormat16bppGrayHalf: GUID = pk_guid!(0x3e);
pub static GUID_PKPixelFormat32bppGrayFixedPoint: GUID = pk_guid!(0x3f);
pub static GUID_PKPixelFormat32bppGrayFloat: GUID = pk_guid!(0x11);
pub static GUID_PKPixelFormat24bppRGB: GUID = pk_guid!(0x0d);
pub static GUID_PKPixelFormat24bppBGR: GUID = pk_guid!(0x0c);
pub static GUID_PKPixelFormat32bppRGB: GUID =
    guid!(0xd98c6b95, 0x3efe, 0x47d6, 0xbb, 0x25, 0xeb, 0x17, 0x48, 0xab, 0x0c, 0xf1);
pub static GUID_PKPixelFormat32bppBGR: GUID = pk_guid!(0x0e);
pub static GUID_PKPixelFormat48bppRGB: GUID = pk_guid!(0x15);
pub static GUID_PKPixelFormat48bppRGBFixedPoint: GUID = pk_guid!(0x12);
pub static GUID_PKPixelFormat48bppRGBHalf: GUID = pk_guid!(0x3b);
pub static GUID_PKPixelFormat64bppRGBFixedPoint: GUID = pk_guid!(0x40);
pub static GUID_PKPixelFormat64bppRGBHalf: GUID = pk_guid!(0x42);
pub static GUID_PKPixelFormat96bppRGBFixedPoint: GUID = pk_guid!(0x18);
pub static GUID_PKPixelFormat96bppRGBFloat: GUID =
    guid!(0xe3fed78f, 0xe8db, 0x4acf, 0x84, 0xc1, 0xe9, 0x7f, 0x61, 0x36, 0xb3, 0x27);
pub static GUID_PKPixelFormat128bppRGBFixedPoint: GUID = pk_guid!(0x41);
pub static GUID_PKPixelFormat128bppRGBFloat: GUID = pk_guid!(0x1b);
pub static GUID_PKPixelFormat32bppBGRA: GUID = pk_guid!(0x0f);
pub static GUID_PKPixelFormat32bppRGBA: GUID =
    guid!(0xf5c7ad2d, 0x6a8d, 0x43dd, 0xa7, 0xa8, 0xa2, 0x99, 0x35, 0x26, 0x1a, 0xe9);
pub static GUID_PKPixelFormat64bppRGBA: GUID = pk_guid!(0x16);
pub static GUID_PKPixelFormat64bppRGBAFixedPoint: GUID = pk_guid!(0x1d);
pub static GUID_PKPixelFormat64bppRGBAHalf: GUID = pk_guid!(0x3a);
pub static GUID_PKPixelFormat128bppRGBAFixedPoint: GUID = pk_guid!(0x1e);
pub static GUID_PKPixelFormat128bppRGBAFloat: GUID = pk_guid!(0x19);
pub static GUID_PKPixelFormat32bppPBGRA: GUID = pk_guid!(0x10);
pub static GUID_PKPixelFormat32bppPRGBA: GUID =
    guid!(0x3cc4a650, 0xa527, 0x4d37, 0xa9, 0x16, 0x31, 0x42, 0xc7, 0xeb, 0xed, 0xba);
pub static GUID_PKPixelFormat64bppPRGBA: GUID = pk_guid!(0x17);
pub static GUID_PKPixelFormat128bppPRGBAFloat: GUID = pk_guid!(0x1a);
pub static GUID_PKPixelFormat16bppRGB555: GUID = pk_guid!(0x09);
pub static GUID_PKPixelFormat16bppRGB565: GUID = pk_guid!(0x0a);
pub static GUID_PKPixelFormat32bppRGB101010: GUID = pk_guid!(0x14);
pub static GUID_PKPixelFormat32bppCMYK: GUID = pk_guid!(0x1c);
pub static GUID_PKPixelFormat40bppCMYKAlpha: GUID = pk_guid!(0x2c);
pub static GUID_PKPixelFormat64bppCMYK: GUID = pk_guid!(0x1f);
pub static GUID_PKPixelFormat80bppCMYKAlpha: GUID = pk_guid!(0x2d);
pub static GUID_PKPixelFormat24bpp3Channels: GUID = pk_guid!(0x20);
pub static GUID_PKPixelFormat32bpp4Channels: GUID = pk_guid!(0x21);
pub static GUID_PKPixelFormat40bpp5Channels: GUID = pk_guid!(0x22);
pub static GUID_PKPixelFormat48bpp6Channels: GUID = pk_guid!(0x23);
pub static GUID_PKPixelFormat56bpp7Channels: GUID = pk_guid!(0x24);
pub static GUID_PKPixelFormat64bpp8Channels: GUID = pk_guid!(0x25);
pub static GUID_PKPixelFormat32bpp3ChannelsAlpha: GUID = pk_guid!(0x2e);
pub static GUID_PKPixelFormat40bpp4ChannelsAlpha: GUID = pk_guid!(0x2f);
pub static GUID_PKPixelFormat48bpp5ChannelsAlpha: GUID = pk_guid!(0x30);
pub static GUID_PKPixelFormat56bpp6ChannelsAlpha: GUID = pk_guid!(0x31);
pub static GUID_PKPixelFormat64bpp7ChannelsAlpha: GUID = pk_guid!(0x32);
pub static GUID_PKPixelFormat72bpp8ChannelsAlpha: GUID = pk_guid!(0x33);
pub static GUID_PKPixelFormat48bpp3Channels: GUID = pk_guid!(0x26);
pub static GUID_PKPixelFormat64bpp4Channels: GUID = pk_guid!(0x27);
pub static GUID_PKPixelFormat80bpp5Channels: GUID = pk_guid!(0x28);
pub static GUID_PKPixelFormat96bpp6Channels: GUID = pk_guid!(0x29);
pub static GUID_PKPixelFormat112bpp7Channels: GUID = pk_guid!(0x2a);
pub static GUID_PKPixelFormat128bpp8Channels: GUID = pk_guid!(0x2b);
pub static GUID_PKPixelFormat64bpp3ChannelsAlpha: GUID = pk_guid!(0x34);
pub static GUID_PKPixelFormat80bpp4ChannelsAlpha: GUID = pk_guid!(0x35);
pub static GUID_PKPixelFormat96bpp5ChannelsAlpha: GUID = pk_guid!(0x36);
pub static GUID_PKPixelFormat112bpp6ChannelsAlpha: GUID = pk_guid!(0x37);
pub static GUID_PKPixelFormat128bpp7ChannelsAlpha: GUID = pk_guid!(0x38);
pub static GUID_PKPixelFormat144bpp8ChannelsAlpha: GUID = pk_guid!(0x39);
pub static GUID_PKPixelFormat32bppRGBE: GUID = pk_guid!(0x3d);
pub static GUID_PKPixelFormat12bppYUV420: GUID = pk_guid!(0x44);
pub static GUID_PKPixelFormat16bppYUV422: GUID = pk_guid!(0x45);
pub static GUID_PKPixelFormat24bppYUV444: GUID = pk_guid!(0x48);

/// Original struct: `tagPKRect` at `original/jxrlib/jxrgluelib/JXRGlue.h:55`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagPKRect {
    pub X: I32,
    pub Y: I32,
    pub Width: I32,
    pub Height: I32,
}

/// Original struct: `IFDEntry` at `original/jxrlib/jxrgluelib/JXRGlue.h:73`.
#[derive(Debug, Clone, Default)]
pub struct IFDEntry {
    pub uTag: CccOpaque,
    pub uType: CccOpaque,
    pub uCount: CccOpaque,
    pub uValue: CccOpaque,
}

/// Original struct: `tagPKPixelInfo` at `original/jxrlib/jxrgluelib/JXRGlue.h:268`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKPixelInfo {
    pub pGUIDPixFmt: *const PKPixelFormatGUID,
    pub cChannel: usize,
    pub cfColorFormat: COLORFORMAT,
    pub bdBitDepth: BITDEPTH_BITS,
    pub cbitUnit: U32,
    pub grBit: WMP_GRBIT,
    pub uInterpretation: U32,
    pub uSamplePerPixel: U32,
    pub uBitsPerSample: U32,
    pub uSampleFormat: U32,
}

unsafe impl Sync for tagPKPixelInfo {}

/// Original struct: `tagPKStream` at `original/jxrlib/jxrgluelib/JXRGlue.h:319`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKStream {
    pub InitializeFromFilename: Option<PKStreamInitializeFromFilenameFn>,
    pub Release: Option<PKStreamReleaseFn>,
    pub fp: *mut libc::FILE,
}

/// Original struct: `tagPKFactory` at `original/jxrlib/jxrgluelib/JXRGlue.h:330`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKFactory {
    pub CreateStream: Option<PKCreateStreamFn>,
    pub CreateStreamFromFilename: Option<PKCreateStreamFromFilenameFn>,
    pub CreateStreamFromMemory: Option<PKCreateStreamFromMemoryFn>,
    pub Release: Option<PKFactoryReleaseFn>,
}

/// Original struct: `tagPKCodecFactory` at `original/jxrlib/jxrgluelib/JXRGlue.h:351`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKCodecFactory {
    pub CreateCodec: Option<PKCodecFactoryCreateCodecFn>,
    pub CreateDecoderFromFile: Option<PKCodecFactoryCreateDecoderFromFileFn>,
    pub CreateFormatConverter: Option<PKCodecFactoryCreateFormatConverterFn>,
    pub Release: Option<PKCodecFactoryReleaseFn>,
}

/// Original struct: `tagPKImageEncode` at `original/jxrlib/jxrgluelib/JXRGlue.h:380`.
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct tagPKImageEncode {
    pub Initialize: Option<PKImageEncodeInitializeFn>,
    pub Terminate: Option<PKImageEncodeTerminateFn>,
    pub SetPixelFormat: Option<PKImageEncodeSetPixelFormatFn>,
    pub SetSize: Option<PKImageEncodeSetSizeFn>,
    pub SetResolution: Option<PKImageEncodeSetResolutionFn>,
    pub SetColorContext: Option<PKImageEncodeSetColorContextFn>,
    pub SetDescriptiveMetadata: Option<PKImageEncodeSetDescriptiveMetadataFn>,
    pub WritePixels: Option<PKImageEncodeWritePixelsFn>,
    pub WriteSource: Option<PKImageEncodeWriteSourceFn>,
    pub WritePixelsBandedBegin: Option<PKImageEncodeWritePixelsBandedBeginFn>,
    pub WritePixelsBanded: Option<PKImageEncodeWritePixelsBandedFn>,
    pub WritePixelsBandedEnd: Option<PKImageEncodeWritePixelsBandedEndFn>,
    pub Transcode: Option<PKImageEncodeTranscodeFn>,
    pub CreateNewFrame: Option<PKImageEncodeCreateNewFrameFn>,
    pub Release: Option<PKImageEncodeReleaseFn>,
    pub pStream: *mut WMPStream,
    pub offStart: usize,
    pub guidPixFormat: PKPixelFormatGUID,
    pub uWidth: U32,
    pub uHeight: U32,
    pub idxCurrentLine: U32,
    pub fResX: Float,
    pub fResY: Float,
    pub cFrame: U32,
    pub fHeaderDone: Bool,
    pub offPixel: usize,
    pub cbPixel: usize,
    pub pbColorContext: *mut U8,
    pub cbColorContext: U32,
    pub pbEXIFMetadata: *mut U8,
    pub cbEXIFMetadataByteCount: U32,
    pub pbGPSInfoMetadata: *mut U8,
    pub cbGPSInfoMetadataByteCount: U32,
    pub pbIPTCNAAMetadata: *mut U8,
    pub cbIPTCNAAMetadataByteCount: U32,
    pub pbXMPMetadata: *mut U8,
    pub cbXMPMetadataByteCount: U32,
    pub pbPhotoshopMetadata: *mut U8,
    pub cbPhotoshopMetadataByteCount: U32,
    pub sDescMetadata: DESCRIPTIVEMETADATA,
    pub bWMP: Bool,
    pub WMP: tagPKImageEncodeWMP,
}

/// Original nested struct: `tagPKImageEncode::WMP` at `original/jxrlib/jxrgluelib/JXRGlue.h:443`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagPKImageEncodeWMP {
    pub wmiDEMisc: tagWmpDEMisc,
    pub wmiI: tagCWMImageInfo,
    pub wmiSCP: tagWmpStrCodecParam,
    pub ctxSC: *mut libc::c_void,
    pub wmiI_Alpha: tagCWMImageInfo,
    pub wmiSCP_Alpha: tagWmpStrCodecParam,
    pub ctxSC_Alpha: *mut libc::c_void,
    pub bHasAlpha: Bool,
    pub nOffImage: Long,
    pub nCbImage: Long,
    pub nOffAlpha: Long,
    pub nCbAlpha: Long,
    pub oOrientation: ORIENTATION,
    pub eBandedEncState: BANDEDENCSTATE,
    pub pPATempFile: *mut WMPStream,
}

/// Original struct: `tagPKImageDecode` at `original/jxrlib/jxrgluelib/JXRGlue.h:495`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKImageDecode {
    pub Initialize: Option<PKImageDecodeInitializeFn>,
    pub GetPixelFormat: Option<PKImageDecodeGetPixelFormatFn>,
    pub GetSize: Option<PKImageDecodeGetSizeFn>,
    pub GetResolution: Option<PKImageDecodeGetResolutionFn>,
    pub GetColorContext: Option<PKImageDecodeGetColorContextFn>,
    pub GetDescriptiveMetadata: Option<PKImageDecodeGetDescriptiveMetadataFn>,
    pub GetRawStream: Option<PKImageDecodeGetRawStreamFn>,
    pub Copy: Option<PKImageDecodeCopyFn>,
    pub GetFrameCount: Option<PKImageDecodeGetFrameCountFn>,
    pub SelectFrame: Option<PKImageDecodeSelectFrameFn>,
    pub Release: Option<PKImageDecodeReleaseFn>,
    pub pStream: *mut WMPStream,
    pub fStreamOwner: Bool,
    pub offStart: usize,
    pub guidPixFormat: PKPixelFormatGUID,
    pub uWidth: U32,
    pub uHeight: U32,
    pub idxCurrentLine: U32,
    pub fResX: Float,
    pub fResY: Float,
    pub cFrame: U32,
    pub WMP: tagPKImageDecodeWMP,
}

/// Original nested struct: `tagPKImageDecode::WMP` at `original/jxrlib/jxrgluelib/JXRGlue.h:532`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct tagPKImageDecodeWMP {
    pub wmiDEMisc: tagWmpDEMisc,
    pub wmiI: tagCWMImageInfo,
    pub wmiSCP: tagWmpStrCodecParam,
    pub ctxSC: *mut libc::c_void,
    pub wmiI_Alpha: tagCWMImageInfo,
    pub wmiSCP_Alpha: tagWmpStrCodecParam,
    pub ctxSC_Alpha: *mut libc::c_void,
    pub bHasAlpha: Bool,
    pub nOffImage: Long,
    pub nCbImage: Long,
    pub nOffAlpha: Long,
    pub nCbAlpha: Long,
    pub bIgnoreOverlap: Bool,
    pub DecoderCurrMBRow: usize,
    pub DecoderCurrAlphaMBRow: usize,
    pub cMarker: usize,
    pub cLinesDecoded: usize,
    pub cLinesCropped: usize,
    pub fFirstNonZeroDecode: Bool,
    pub fOrientationFromContainer: Bool,
    pub oOrientationFromContainer: ORIENTATION,
    pub sDescMetadata: DESCRIPTIVEMETADATA,
}

/// Original type: `CWMIStrCodecParam` used from `original/jxrlib/jxrgluelib/JXRGlue.h`.
pub type tagWmpStrCodecParam = tagCWMIStrCodecParam;

/// Original struct: `tagPKFormatConverter` at `original/jxrlib/jxrgluelib/JXRGlue.h:589`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKFormatConverter {
    pub Initialize: Option<PKFormatConverterInitializeFn>,
    pub InitializeConvert: Option<PKFormatConverterInitializeConvertFn>,
    pub GetPixelFormat: Option<PKFormatConverterGetPixelFormatFn>,
    pub GetSourcePixelFormat: Option<PKFormatConverterGetPixelFormatFn>,
    pub GetSize: Option<PKFormatConverterGetSizeFn>,
    pub GetResolution: Option<PKFormatConverterGetResolutionFn>,
    pub Copy: Option<PKFormatConverterCopyFn>,
    pub Convert: Option<PKFormatConverterCopyFn>,
    pub Release: Option<PKFormatConverterReleaseFn>,
    pub pDecoder: *mut tagPKImageDecode,
    pub enPixelFormat: PKPixelFormatGUID,
}

/// Original struct: `tagPKIIDInfo` at `original/jxrlib/jxrgluelib/JXRGlue.c:271`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tagPKIIDInfo {
    pub szExt: *const libc::c_char,
    pub pIIDEnc: *const PKIID,
    pub pIIDDec: *const PKIID,
}

unsafe impl Sync for tagPKIIDInfo {}

static IID_INFO: [tagPKIIDInfo; 3] = [
    tagPKIIDInfo {
        szExt: SZ_EXT_JXR.as_ptr(),
        pIIDEnc: std::ptr::addr_of!(IID_PKImageWmpEncode),
        pIIDDec: std::ptr::addr_of!(IID_PKImageWmpDecode),
    },
    tagPKIIDInfo {
        szExt: SZ_EXT_WDP.as_ptr(),
        pIIDEnc: std::ptr::addr_of!(IID_PKImageUnsupported),
        pIIDDec: std::ptr::addr_of!(IID_PKImageWmpDecode),
    },
    tagPKIIDInfo {
        szExt: SZ_EXT_HDP.as_ptr(),
        pIIDEnc: std::ptr::addr_of!(IID_PKImageUnsupported),
        pIIDDec: std::ptr::addr_of!(IID_PKImageWmpDecode),
    },
];

static PIXEL_INFO: [tagPKPixelInfo; 68] = [
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_8,
        cbitUnit: 8,
        grBit: PK_pixfmtNul,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatBlackWhite),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_1,
        cbitUnit: 1,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 1,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatBlackWhite),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_1,
        cbitUnit: 1,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_W0,
        uSamplePerPixel: 1,
        uBitsPerSample: 1,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat8bppGray),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_8,
        cbitUnit: 8,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat16bppGray),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_16,
        cbitUnit: 16,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayFixedPoint),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_16S,
        cbitUnit: 16,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 16,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat16bppGrayHalf),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_16F,
        cbitUnit: 16,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 16,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFixedPoint),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_32S,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 32,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppGrayFloat),
        cChannel: 1,
        cfColorFormat: Y_ONLY,
        bdBitDepth: BD_32F,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_B0,
        uSamplePerPixel: 1,
        uBitsPerSample: 32,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 24,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 24,
        grBit: PK_pixfmtBGR,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGB),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGR),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtBGR,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGB),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16,
        cbitUnit: 48,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBFixedPoint),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16S,
        cbitUnit: 48,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 16,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat48bppRGBHalf),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16F,
        cbitUnit: 48,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 16,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBFixedPoint),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16S,
        cbitUnit: 64,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 16,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBHalf),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16F,
        cbitUnit: 64,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 16,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFixedPoint),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32S,
        cbitUnit: 96,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 32,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat96bppRGBFloat),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32F,
        cbitUnit: 96,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 32,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFixedPoint),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32S,
        cbitUnit: 128,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 32,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBFloat),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32F,
        cbitUnit: 128,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 32,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppBGRA),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtHasAlpha | PK_pixfmtBGR,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBA),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBA),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16,
        cbitUnit: 64,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAFixedPoint),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16S,
        cbitUnit: 64,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppRGBAHalf),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16F,
        cbitUnit: 64,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFixedPoint),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32S,
        cbitUnit: 128,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 32,
        uSampleFormat: 2,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bppRGBAFloat),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32F,
        cbitUnit: 128,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 32,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppPBGRA),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtHasAlpha | PK_pixfmtPreMul | PK_pixfmtBGR,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppPRGBA),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtHasAlpha | PK_pixfmtPreMul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppPRGBA),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_16,
        cbitUnit: 64,
        grBit: PK_pixfmtHasAlpha | PK_pixfmtPreMul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bppPRGBAFloat),
        cChannel: 4,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_32F,
        cbitUnit: 128,
        grBit: PK_pixfmtHasAlpha | PK_pixfmtPreMul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 4,
        uBitsPerSample: 32,
        uSampleFormat: 3,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB555),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_5,
        cbitUnit: 16,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 5,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat16bppRGB565),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_565,
        cbitUnit: 16,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 6,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGB101010),
        cChannel: 3,
        cfColorFormat: CF_RGB,
        bdBitDepth: BD_10,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGB,
        uSamplePerPixel: 3,
        uBitsPerSample: 10,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppCMYK),
        cChannel: 4,
        cfColorFormat: CMYK,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_CMYK,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat40bppCMYKAlpha),
        cChannel: 5,
        cfColorFormat: CMYK,
        bdBitDepth: BD_8,
        cbitUnit: 40,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_CMYK,
        uSamplePerPixel: 5,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bppCMYK),
        cChannel: 4,
        cfColorFormat: CMYK,
        bdBitDepth: BD_16,
        cbitUnit: 64,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_CMYK,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat80bppCMYKAlpha),
        cChannel: 5,
        cfColorFormat: CMYK,
        bdBitDepth: BD_16,
        cbitUnit: 80,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_CMYK,
        uSamplePerPixel: 5,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat24bpp3Channels),
        cChannel: 3,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 24,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 3,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bpp4Channels),
        cChannel: 4,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat40bpp5Channels),
        cChannel: 5,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 40,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 5,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat48bpp6Channels),
        cChannel: 6,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 48,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 6,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat56bpp7Channels),
        cChannel: 7,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 56,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 7,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bpp8Channels),
        cChannel: 8,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 64,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 8,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bpp3ChannelsAlpha),
        cChannel: 4,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat40bpp4ChannelsAlpha),
        cChannel: 5,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 40,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 5,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat48bpp5ChannelsAlpha),
        cChannel: 6,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 48,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 6,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat56bpp6ChannelsAlpha),
        cChannel: 7,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 56,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 7,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bpp7ChannelsAlpha),
        cChannel: 8,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 64,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 8,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat72bpp8ChannelsAlpha),
        cChannel: 9,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_8,
        cbitUnit: 72,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 9,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat48bpp3Channels),
        cChannel: 3,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 48,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 3,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bpp4Channels),
        cChannel: 4,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 64,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat80bpp5Channels),
        cChannel: 5,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 80,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 5,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat96bpp6Channels),
        cChannel: 6,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 96,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 6,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat112bpp7Channels),
        cChannel: 7,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 112,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 7,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bpp8Channels),
        cChannel: 8,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 128,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 8,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat64bpp3ChannelsAlpha),
        cChannel: 4,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 64,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 4,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat80bpp4ChannelsAlpha),
        cChannel: 5,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 80,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 5,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat96bpp5ChannelsAlpha),
        cChannel: 6,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 96,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 6,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat112bpp6ChannelsAlpha),
        cChannel: 7,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 112,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 7,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat128bpp7ChannelsAlpha),
        cChannel: 8,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 128,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 8,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat144bpp8ChannelsAlpha),
        cChannel: 9,
        cfColorFormat: NCOMPONENT,
        bdBitDepth: BD_16,
        cbitUnit: 144,
        grBit: PK_pixfmtHasAlpha,
        uInterpretation: PK_PI_NCH,
        uSamplePerPixel: 9,
        uBitsPerSample: 16,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat32bppRGBE),
        cChannel: 4,
        cfColorFormat: CF_RGBE,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: PK_PI_RGBE,
        uSamplePerPixel: 4,
        uBitsPerSample: 8,
        uSampleFormat: 1,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat12bppYUV420),
        cChannel: 3,
        cfColorFormat: YUV_420,
        bdBitDepth: BD_8,
        cbitUnit: 48,
        grBit: PK_pixfmtNul,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat16bppYUV422),
        cChannel: 3,
        cfColorFormat: YUV_422,
        bdBitDepth: BD_8,
        cbitUnit: 32,
        grBit: PK_pixfmtNul,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    },
    tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat24bppYUV444),
        cChannel: 3,
        cfColorFormat: YUV_444,
        bdBitDepth: BD_8,
        cbitUnit: 24,
        grBit: PK_pixfmtNul,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    },
];

/// Original function: `PKAlloc` at `original/jxrlib/jxrgluelib/JXRGlue.c:46`.
pub unsafe fn pk_alloc(ppv: *mut *mut libc::c_void, cb: usize) -> ERR {
    *ppv = libc::calloc(1, cb);
    if (*ppv).is_null() {
        WMP_errOutOfMemory
    } else {
        WMP_errSuccess
    }
}

/// Original function: `PKFree` at `original/jxrlib/jxrgluelib/JXRGlue.c:53`.
pub unsafe fn pk_free(ppv: *mut *mut libc::c_void) -> ERR {
    if !ppv.is_null() {
        libc::free(*ppv);
        *ppv = std::ptr::null_mut();
    }
    WMP_errSuccess
}

/// Original function: `PKAllocAligned` at `original/jxrlib/jxrgluelib/JXRGlue.c:64`.
pub unsafe fn pk_alloc_aligned(ppv: *mut *mut libc::c_void, cb: usize, iAlign: usize) -> ERR {
    let ptr_size = std::mem::size_of::<*mut libc::c_void>();
    let c_cbBlockSize = cb
        .wrapping_add(ptr_size)
        .wrapping_add(iAlign)
        .wrapping_sub(1);

    *ppv = std::ptr::null_mut();
    let pOrigPtr = libc::calloc(1, c_cbBlockSize) as *mut u8;
    if pOrigPtr.is_null() {
        return WMP_errOutOfMemory;
    }

    let mut iAlignmentCorrection = iAlign - ((pOrigPtr as usize) % iAlign);
    if iAlignmentCorrection < ptr_size {
        iAlignmentCorrection += iAlign;
    }

    debug_assert!(iAlignmentCorrection >= ptr_size);
    debug_assert!(iAlignmentCorrection + cb <= c_cbBlockSize);

    let pReturnedPtr = pOrigPtr.add(iAlignmentCorrection);
    *(pReturnedPtr.sub(ptr_size) as *mut *mut u8) = pOrigPtr;

    debug_assert_eq!((pReturnedPtr as usize) % iAlign, 0);
    *ppv = pReturnedPtr.cast::<libc::c_void>();
    WMP_errSuccess
}

/// Original function: `PKFreeAligned` at `original/jxrlib/jxrgluelib/JXRGlue.c:92`.
pub unsafe fn pk_free_aligned(ppv: *mut *mut libc::c_void) -> ERR {
    if !ppv.is_null() && !(*ppv).is_null() {
        let ppOrigPtr =
            ((*ppv).cast::<u8>()).sub(std::mem::size_of::<*mut libc::c_void>()) as *mut *mut u8;
        debug_assert!((*ppOrigPtr) <= ppOrigPtr.cast::<u8>());
        libc::free((*ppOrigPtr).cast::<libc::c_void>());
        *ppv = std::ptr::null_mut();
    }
    WMP_errSuccess
}

/// Original function: `PKStrnicmp` at `original/jxrlib/jxrgluelib/JXRGlue.c:106`.
pub unsafe fn pk_strnicmp(
    mut s1: *const libc::c_char,
    mut s2: *const libc::c_char,
    mut c: usize,
) -> libc::c_int {
    while libc::tolower(*s1 as libc::c_int) == libc::tolower(*s2 as libc::c_int)
        && *s1 != 0
        && *s2 != 0
        && c != 0
    {
        s1 = s1.add(1);
        s2 = s2.add(1);
        c -= 1;
    }
    if c != 0 {
        (*s1 as libc::c_int) - (*s2 as libc::c_int)
    } else {
        0
    }
}

/// Original function: `PixelFormatLookup` at `original/jxrlib/jxrgluelib/JXRGlue.c:217`.
pub unsafe fn pixel_format_lookup(pPI: *mut tagPKPixelInfo, uLookupType: U8) -> ERR {
    let mut i: usize = 0;

    while i < PIXEL_INFO.len() {
        if LOOKUP_FORWARD == uLookupType {
            if is_equal_guid((*pPI).pGUIDPixFmt, PIXEL_INFO[i].pGUIDPixFmt) != 0 {
                *pPI = PIXEL_INFO[i];
                return WMP_errSuccess;
            }
        } else if LOOKUP_BACKWARD_TIF == uLookupType
            && (*pPI).uSamplePerPixel == PIXEL_INFO[i].uSamplePerPixel
            && (*pPI).uBitsPerSample == PIXEL_INFO[i].uBitsPerSample
            && (*pPI).uSampleFormat == PIXEL_INFO[i].uSampleFormat
            && (*pPI).uInterpretation == PIXEL_INFO[i].uInterpretation
            && ((*pPI).grBit & (PK_pixfmtHasAlpha | PK_pixfmtPreMul))
                == (PIXEL_INFO[i].grBit & (PK_pixfmtHasAlpha | PK_pixfmtPreMul))
        {
            *pPI = PIXEL_INFO[i];
            return WMP_errSuccess;
        }
        i += 1;
    }
    WMP_errUnsupportedFormat
}

/// Original function: `GetPixelFormatFromHash` at `original/jxrlib/jxrgluelib/JXRGlue.c:256`.
pub unsafe fn get_pixel_format_from_hash(uPFHash: U8) -> *const PKPixelFormatGUID {
    let mut i: libc::c_int = 0;

    while i < PIXEL_INFO.len() as libc::c_int {
        if (*PIXEL_INFO[i as usize].pGUIDPixFmt).Data4[7] == uPFHash {
            return PIXEL_INFO[i as usize].pGUIDPixFmt;
        }
        i += 1;
    }
    std::ptr::null()
}

/// Original function: `GetIIDInfo` at `original/jxrlib/jxrgluelib/JXRGlue.c:278`.
pub unsafe fn get_iid_info(szExt: *const libc::c_char, ppInfo: *mut *const tagPKIIDInfo) -> ERR {
    *ppInfo = std::ptr::null();
    let mut i = 0;

    while i < IID_INFO.len() {
        if pk_strnicmp(szExt, IID_INFO[i].szExt, libc::strlen(IID_INFO[i].szExt)) == 0 {
            *ppInfo = std::ptr::addr_of!(IID_INFO[i]);
            return WMP_errSuccess;
        }
        i += 1;
    }

    WMP_errUnsupportedFormat
}

/// Original function: `GetImageEncodeIID` at `original/jxrlib/jxrgluelib/JXRGlue.c:305`.
pub unsafe fn get_image_encode_iid(szExt: *const libc::c_char, ppIID: *mut *const PKIID) -> ERR {
    let err: ERR;
    let mut pInfo: *const tagPKIIDInfo = std::ptr::null();

    err = get_iid_info(szExt, std::ptr::addr_of_mut!(pInfo));
    if err < 0 {
        return err;
    }
    *ppIID = (*pInfo).pIIDEnc;

    err
}

/// Original function: `GetImageDecodeIID` at `original/jxrlib/jxrgluelib/JXRGlue.c:318`.
pub unsafe fn get_image_decode_iid(szExt: *const libc::c_char, ppIID: *mut *const PKIID) -> ERR {
    let err: ERR;
    let mut pInfo: *const tagPKIIDInfo = std::ptr::null();

    err = get_iid_info(szExt, std::ptr::addr_of_mut!(pInfo));
    if err < 0 {
        return err;
    }
    *ppIID = (*pInfo).pIIDDec;

    err
}

/// Original function: `PKCreateFactory_CreateStream` at `original/jxrlib/jxrgluelib/JXRGlue.c:334`.
pub unsafe fn pk_create_factory_create_stream(ppStream: *mut *mut tagPKStream) -> ERR {
    let err = pk_alloc(
        ppStream.cast::<*mut libc::c_void>(),
        std::mem::size_of::<tagPKStream>(),
    );
    if err < 0 {
        return err;
    }

    err
}

/// Original function: `PKCreateFactory_Release` at `original/jxrlib/jxrgluelib/JXRGlue.c:344`.
pub unsafe fn pk_create_factory_release(ppFactory: *mut *mut tagPKFactory) -> ERR {
    let err = pk_free(ppFactory.cast::<*mut libc::c_void>());
    if err < 0 {
        return err;
    }

    err
}

/// Original function: `PKCreateFactory` at `original/jxrlib/jxrgluelib/JXRGlue.c:355`.
pub unsafe fn pk_create_factory(ppFactory: *mut *mut tagPKFactory, _uVersion: U32) -> ERR {
    let err = pk_alloc(
        ppFactory.cast::<*mut libc::c_void>(),
        std::mem::size_of::<tagPKFactory>(),
    );
    if err < 0 {
        return err;
    }
    let pFactory = *ppFactory;

    (*pFactory).CreateStream = Some(pk_create_factory_create_stream);
    (*pFactory).CreateStreamFromFilename = Some(create_ws_file);
    (*pFactory).CreateStreamFromMemory = Some(create_ws_memory);
    (*pFactory).Release = Some(pk_create_factory_release);

    err
}

/// Original function: `PKCodecFactory_CreateCodec` at `original/jxrlib/jxrgluelib/JXRGlue.c:380`.
pub unsafe fn pk_codec_factory_create_codec(iid: *const PKIID, ppv: *mut *mut libc::c_void) -> ERR {
    let err: ERR;

    if IID_PKImageWmpEncode == *iid {
        err = pk_image_encode_create_wmp(ppv.cast::<*mut tagPKImageEncode>());
    } else if IID_PKImageWmpDecode == *iid {
        err = pk_image_decode_create_wmp(ppv.cast::<*mut tagPKImageDecode>());
    } else {
        err = WMP_errUnsupportedFormat;
    }

    err
}

/// Original function: `PKCodecFactory_CreateDecoderFromFile` at `original/jxrlib/jxrgluelib/JXRGlue.c:401`.
pub unsafe fn pk_codec_factory_create_decoder_from_file(
    szFilename: *const libc::c_char,
    ppDecoder: *mut *mut tagPKImageDecode,
) -> ERR {
    let mut pIID: *const PKIID = std::ptr::null();
    let mut pStream: *mut WMPStream = std::ptr::null_mut();
    let pDecoder: *mut tagPKImageDecode;

    let pExt = libc::strrchr(szFilename, b'.' as libc::c_int);
    if pExt.is_null() {
        return WMP_errUnsupportedFormat;
    }

    let mut err = get_image_decode_iid(pExt, std::ptr::addr_of_mut!(pIID));
    if err != WMP_errSuccess {
        return err;
    }

    err = create_ws_file(
        std::ptr::addr_of_mut!(pStream),
        szFilename,
        b"rb\0".as_ptr().cast::<libc::c_char>(),
    );
    if err != WMP_errSuccess {
        return err;
    }

    err = pk_codec_factory_create_codec(pIID, ppDecoder.cast::<*mut libc::c_void>());
    if err != WMP_errSuccess {
        return err;
    }
    pDecoder = *ppDecoder;

    err = ((*pDecoder).Initialize.unwrap_unchecked())(pDecoder, pStream);
    if err != WMP_errSuccess {
        return err;
    }
    (*pDecoder).fStreamOwner = TRUE;

    err
}

/// Original function: `PKCodecFactory_CreateFormatConverter` at `original/jxrlib/jxrgluelib/JXRGlue.c:433`.
pub unsafe fn pk_codec_factory_create_format_converter(
    ppFConverter: *mut *mut tagPKFormatConverter,
) -> ERR {
    let err;

    err = pk_alloc(
        ppFConverter.cast::<*mut libc::c_void>(),
        std::mem::size_of::<tagPKFormatConverter>(),
    );
    if err != WMP_errSuccess {
        return err;
    }
    let pFC = *ppFConverter;

    (*pFC).Initialize = Some(pk_format_converter_initialize);
    (*pFC).InitializeConvert = Some(pk_format_converter_initialize_convert);
    (*pFC).GetPixelFormat = Some(pk_format_converter_get_pixel_format);
    (*pFC).GetSourcePixelFormat = Some(pk_format_converter_get_source_pixel_format);
    (*pFC).GetSize = Some(pk_format_converter_get_size);
    (*pFC).GetResolution = Some(pk_format_converter_get_resolution);
    (*pFC).Copy = Some(pk_format_converter_copy);
    (*pFC).Convert = Some(pk_format_converter_convert);
    (*pFC).Release = Some(pk_format_converter_release);

    err
}

/// Original function: `PKCreateCodecFactory_Release` at `original/jxrlib/jxrgluelib/JXRGlue.c:455`.
pub unsafe fn pk_create_codec_factory_release(ppCFactory: *mut *mut tagPKCodecFactory) -> ERR {
    let err;

    err = pk_free(ppCFactory.cast::<*mut libc::c_void>());

    err
}

/// Original function: `PKCreateCodecFactory` at `original/jxrlib/jxrgluelib/JXRGlue.c:465`.
pub unsafe fn pk_create_codec_factory(
    ppCFactory: *mut *mut tagPKCodecFactory,
    _uVersion: U32,
) -> ERR {
    let err;

    err = pk_alloc(
        ppCFactory.cast::<*mut libc::c_void>(),
        std::mem::size_of::<tagPKCodecFactory>(),
    );
    if err != WMP_errSuccess {
        return err;
    }
    let pCFactory = *ppCFactory;

    (*pCFactory).CreateCodec = Some(pk_codec_factory_create_codec);
    (*pCFactory).CreateDecoderFromFile = Some(pk_codec_factory_create_decoder_from_file);
    (*pCFactory).CreateFormatConverter = Some(pk_codec_factory_create_format_converter);
    (*pCFactory).Release = Some(pk_create_codec_factory_release);

    err
}

/// Original function: `PKImageEncode_Initialize` at `original/jxrlib/jxrgluelib/JXRGlue.c:488`.
pub unsafe fn pk_image_encode_initialize(
    pIE: *mut tagPKImageEncode,
    pStream: *mut WMPStream,
    _pvParam: *mut libc::c_void,
    _cbParam: usize,
) -> ERR {
    let err;

    (*pIE).pStream = pStream;
    (*pIE).guidPixFormat = GUID_PKPixelFormatDontCare;
    (*pIE).fResX = 96.0;
    (*pIE).fResY = 96.0;
    (*pIE).cFrame = 1;

    err = ((*(*pIE).pStream).GetPos.unwrap_unchecked())((*pIE).pStream, &mut (*pIE).offStart);

    err
}

/// Original function: `PKImageEncode_Terminate` at `original/jxrlib/jxrgluelib/JXRGlue.c:512`.
pub unsafe fn pk_image_encode_terminate(_pIE: *mut tagPKImageEncode) -> ERR {
    WMP_errSuccess
}

/// Original function: `PKImageEncode_SetPixelFormat` at `original/jxrlib/jxrgluelib/JXRGlue.c:519`.
pub unsafe fn pk_image_encode_set_pixel_format(
    pIE: *mut tagPKImageEncode,
    enPixelFormat: PKPixelFormatGUID,
) -> ERR {
    (*pIE).guidPixFormat = enPixelFormat;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_SetSize` at `original/jxrlib/jxrgluelib/JXRGlue.c:528`.
pub unsafe fn pk_image_encode_set_size(
    pIE: *mut tagPKImageEncode,
    iWidth: I32,
    iHeight: I32,
) -> ERR {
    let err = WMP_errSuccess;

    (*pIE).uWidth = iWidth as U32;
    (*pIE).uHeight = iHeight as U32;

    err
}

/// Original function: `PKImageEncode_SetResolution` at `original/jxrlib/jxrgluelib/JXRGlue.c:541`.
pub unsafe fn pk_image_encode_set_resolution(
    pIE: *mut tagPKImageEncode,
    fResX: Float,
    fResY: Float,
) -> ERR {
    (*pIE).fResX = fResX;
    (*pIE).fResY = fResY;

    WMP_errSuccess
}

/// Original function: `PKImageEncode_SetColorContext` at `original/jxrlib/jxrgluelib/JXRGlue.c:552`.
pub unsafe fn pk_image_encode_set_color_context(
    _pIE: *mut tagPKImageEncode,
    _pbColorContext: *const U8,
    _cbColorContext: U32,
) -> ERR {
    WMP_errNotYetImplemented
}

/// Original function: `PKImageEncode_SetDescriptiveMetadata` at `original/jxrlib/jxrgluelib/JXRGlue.c:563`.
pub unsafe fn pk_image_encode_set_descriptive_metadata(
    _pIE: *mut tagPKImageEncode,
    _pDescMetadata: *const DESCRIPTIVEMETADATA,
) -> ERR {
    WMP_errNotYetImplemented
}

/// Original function: `PKImageEncode_WritePixels` at `original/jxrlib/jxrgluelib/JXRGlue.c:570`.
pub unsafe fn pk_image_encode_write_pixels(
    _pIE: *mut tagPKImageEncode,
    _cLine: U32,
    _pbPixels: *mut U8,
    _cbStride: U32,
) -> ERR {
    WMP_errAbstractMethod
}

/// Original function: `PKImageEncode_WriteSource` at `original/jxrlib/jxrgluelib/JXRGlue.c:583`.
pub unsafe fn pk_image_encode_write_source(
    pIE: *mut tagPKImageEncode,
    pFC: *mut tagPKFormatConverter,
    pRect: *mut tagPKRect,
) -> ERR {
    let mut enPFFrom = GUID_PKPixelFormatDontCare;
    let mut enPFTo = GUID_PKPixelFormatDontCare;

    let mut pPIFrom = tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        cChannel: 0,
        cfColorFormat: 0,
        bdBitDepth: 0,
        cbitUnit: 0,
        grBit: 0,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    };
    let mut pPITo = tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        cChannel: 0,
        cfColorFormat: 0,
        bdBitDepth: 0,
        cbitUnit: 0,
        grBit: 0,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    };

    let cbStrideTo: U32;
    let cbStrideFrom: U32;
    let cbStride: U32;

    let mut pb: *mut U8 = std::ptr::null_mut();

    let mut err =
        ((*pFC).GetSourcePixelFormat.unwrap_unchecked())(pFC, std::ptr::addr_of_mut!(enPFFrom));
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }
    err = ((*pFC).GetPixelFormat.unwrap_unchecked())(pFC, std::ptr::addr_of_mut!(enPFTo));
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }
    if is_equal_guid(
        std::ptr::addr_of!((*pIE).guidPixFormat),
        std::ptr::addr_of!(enPFTo),
    ) == 0
    {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return WMP_errUnsupportedFormat;
    }

    pPIFrom.pGUIDPixFmt = std::ptr::addr_of!(enPFFrom);
    err = pixel_format_lookup(std::ptr::addr_of_mut!(pPIFrom), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }

    pPITo.pGUIDPixFmt = std::ptr::addr_of!(enPFTo);
    err = pixel_format_lookup(std::ptr::addr_of_mut!(pPITo), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }

    cbStrideFrom = if BD_1 == pPIFrom.bdBitDepth {
        ((pPIFrom.cbitUnit * (*pRect).Width as U32 + 7) >> 3) as U32
    } else {
        (((pPIFrom.cbitUnit + 7) >> 3) * (*pRect).Width as U32) as U32
    } >> if pPIFrom.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat12bppYUV420)
        || pPIFrom.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat16bppYUV422)
    {
        1
    } else {
        0
    };

    cbStrideTo = if BD_1 == pPITo.bdBitDepth {
        ((pPITo.cbitUnit * (*pIE).uWidth + 7) >> 3) as U32
    } else {
        (((pPITo.cbitUnit + 7) >> 3) * (*pIE).uWidth) as U32
    } >> if pPITo.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat12bppYUV420)
        || pPITo.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat16bppYUV422)
    {
        1
    } else {
        0
    };

    cbStride = if cbStrideFrom > cbStrideTo {
        cbStrideFrom
    } else {
        cbStrideTo
    };

    err = pk_alloc_aligned(
        std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>(),
        cbStride as usize * (*pRect).Height as usize,
        128,
    );
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }

    err = ((*pFC).Copy.unwrap_unchecked())(pFC, pRect, pb, cbStride);
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }

    err = ((*pIE).WritePixels.unwrap_unchecked())(pIE, (*pRect).Height as U32, pb, cbStride);
    pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
    if err != WMP_errSuccess {
        return err;
    }

    WMP_errSuccess
}

/// Original function: `PKImageEncode_WritePixelsBandedBegin` at `original/jxrlib/jxrgluelib/JXRGlue.c:644`.
pub unsafe fn pk_image_encode_write_pixels_banded_begin(
    _pEncoder: *mut tagPKImageEncode,
    _pPATempFile: *mut WMPStream,
) -> ERR {
    WMP_errAbstractMethod
}

/// Original function: `PKImageEncode_WritePixelsBanded` at `original/jxrlib/jxrgluelib/JXRGlue.c:651`.
pub unsafe fn pk_image_encode_write_pixels_banded(
    _pEncoder: *mut tagPKImageEncode,
    _cLines: U32,
    _pbPixels: *mut U8,
    _cbStride: U32,
    _fLastCall: Bool,
) -> ERR {
    WMP_errAbstractMethod
}

/// Original function: `PKImageEncode_WritePixelsBandedEnd` at `original/jxrlib/jxrgluelib/JXRGlue.c:661`.
pub unsafe fn pk_image_encode_write_pixels_banded_end(_pEncoder: *mut tagPKImageEncode) -> ERR {
    WMP_errAbstractMethod
}

/// Original function: `PKImageEncode_Transcode` at `original/jxrlib/jxrgluelib/JXRGlue.c:668`.
pub unsafe fn pk_image_encode_transcode(
    pIE: *mut tagPKImageEncode,
    pFC: *mut tagPKFormatConverter,
    pRect: *mut tagPKRect,
) -> ERR {
    let mut enPFFrom = GUID_PKPixelFormatDontCare;
    let mut enPFTo = GUID_PKPixelFormatDontCare;

    let mut pPIFrom = tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        cChannel: 0,
        cfColorFormat: 0,
        bdBitDepth: 0,
        cbitUnit: 0,
        grBit: 0,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    };
    let mut pPITo = tagPKPixelInfo {
        pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
        cChannel: 0,
        cfColorFormat: 0,
        bdBitDepth: 0,
        cbitUnit: 0,
        grBit: 0,
        uInterpretation: 0,
        uSamplePerPixel: 0,
        uBitsPerSample: 0,
        uSampleFormat: 0,
    };

    let cbStrideTo: U32;
    let cbStrideFrom: U32;
    let cbStride: U32;
    let mut pb: *mut U8 = std::ptr::null_mut();
    let mut cParam = tagCWMTranscodingParam::default();

    let mut err =
        ((*pFC).GetSourcePixelFormat.unwrap_unchecked())(pFC, std::ptr::addr_of_mut!(enPFFrom));
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }
    err = ((*pFC).GetPixelFormat.unwrap_unchecked())(pFC, std::ptr::addr_of_mut!(enPFTo));
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }
    if is_equal_guid(
        std::ptr::addr_of!((*pIE).guidPixFormat),
        std::ptr::addr_of!(enPFTo),
    ) == 0
    {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return WMP_errUnsupportedFormat;
    }

    pPIFrom.pGUIDPixFmt = std::ptr::addr_of!(enPFFrom);
    err = pixel_format_lookup(std::ptr::addr_of_mut!(pPIFrom), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }

    pPITo.pGUIDPixFmt = std::ptr::addr_of!(enPFTo);
    err = pixel_format_lookup(std::ptr::addr_of_mut!(pPITo), LOOKUP_FORWARD);
    if err != WMP_errSuccess {
        pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
        return err;
    }

    cbStrideFrom = if BD_1 == pPIFrom.bdBitDepth {
        ((pPIFrom.cbitUnit.wrapping_mul((*pRect).Width as U32) + 7) >> 3) as U32
    } else {
        (((pPIFrom.cbitUnit + 7) >> 3).wrapping_mul((*pRect).Width as U32)) as U32
    } >> if pPIFrom.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat12bppYUV420)
        || pPIFrom.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat16bppYUV422)
    {
        1
    } else {
        0
    };

    cbStrideTo = if BD_1 == pPITo.bdBitDepth {
        ((pPITo.cbitUnit.wrapping_mul((*pIE).uWidth) + 7) >> 3) as U32
    } else {
        (((pPITo.cbitUnit + 7) >> 3).wrapping_mul((*pIE).uWidth)) as U32
    } >> if pPITo.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat12bppYUV420)
        || pPITo.pGUIDPixFmt == std::ptr::addr_of!(GUID_PKPixelFormat16bppYUV422)
    {
        1
    } else {
        0
    };

    cbStride = if cbStrideFrom > cbStrideTo {
        cbStrideFrom
    } else {
        cbStrideTo
    };

    if (*pIE).bWMP != 0 {
        cParam.cLeftX = (*(*pFC).pDecoder).WMP.wmiI.cROILeftX;
        cParam.cTopY = (*(*pFC).pDecoder).WMP.wmiI.cROITopY;
        cParam.cWidth = (*(*pFC).pDecoder).WMP.wmiI.cROIWidth;
        cParam.cHeight = (*(*pFC).pDecoder).WMP.wmiI.cROIHeight;
        cParam.oOrientation = (*(*pFC).pDecoder).WMP.wmiI.oOrientation;
        cParam.uAlphaMode = (*(*pFC).pDecoder).WMP.wmiSCP.uAlphaMode;
        cParam.bfBitstreamFormat = (*(*pFC).pDecoder).WMP.wmiSCP.bfBitstreamFormat;
        cParam.sbSubband = (*(*pFC).pDecoder).WMP.wmiSCP.sbSubband;
        cParam.bIgnoreOverlap = (*(*pFC).pDecoder).WMP.bIgnoreOverlap;

        err = ((*pIE).Transcode.unwrap_unchecked())(pIE, (*pFC).pDecoder, &mut cParam);
        if err != WMP_errSuccess {
            pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
            return err;
        }
    } else {
        err = pk_alloc_aligned(
            std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>(),
            cbStride as usize * (*pRect).Height as usize,
            128,
        );
        if err != WMP_errSuccess {
            pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
            return err;
        }

        err = ((*pFC).Copy.unwrap_unchecked())(pFC, pRect, pb, cbStride);
        if err != WMP_errSuccess {
            pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
            return err;
        }

        err = ((*pIE).WritePixels.unwrap_unchecked())(pIE, (*pRect).Height as U32, pb, cbStride);
        if err != WMP_errSuccess {
            pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
            return err;
        }
    }

    pk_free_aligned(std::ptr::addr_of_mut!(pb).cast::<*mut libc::c_void>());
    WMP_errSuccess
}

/// Original function: `PKImageEncode_CreateNewFrame` at `original/jxrlib/jxrgluelib/JXRGlue.c:744`.
pub unsafe fn pk_image_encode_create_new_frame(
    _pIE: *mut tagPKImageEncode,
    _pvParam: *mut libc::c_void,
    _cbParam: usize,
) -> ERR {
    WMP_errSuccess
}

/// Original function: `PKImageEncode_Release` at `original/jxrlib/jxrgluelib/JXRGlue.c:756`.
pub unsafe fn pk_image_encode_release(ppIE: *mut *mut tagPKImageEncode) -> ERR {
    let pIE = *ppIE;
    ((*(*pIE).pStream).Close.unwrap_unchecked())(&mut (*pIE).pStream);

    pk_free(ppIE.cast::<*mut libc::c_void>())
}

/// Original function: `PKImageEncode_Create` at `original/jxrlib/jxrgluelib/JXRGlue.c:765`.
pub unsafe fn pk_image_encode_create(ppIE: *mut *mut tagPKImageEncode) -> ERR {
    let err;
    let pIE;

    err = pk_alloc(
        ppIE.cast::<*mut libc::c_void>(),
        std::mem::size_of::<tagPKImageEncode>(),
    );
    if err != WMP_errSuccess {
        return err;
    }

    pIE = *ppIE;
    (*pIE).Initialize = Some(pk_image_encode_initialize);
    (*pIE).Terminate = Some(pk_image_encode_terminate);
    (*pIE).SetPixelFormat = Some(pk_image_encode_set_pixel_format);
    (*pIE).SetSize = Some(pk_image_encode_set_size);
    (*pIE).SetResolution = Some(pk_image_encode_set_resolution);
    (*pIE).SetColorContext = Some(pk_image_encode_set_color_context);
    (*pIE).SetDescriptiveMetadata = Some(pk_image_encode_set_descriptive_metadata);
    (*pIE).WritePixels = Some(pk_image_encode_write_pixels);
    (*pIE).WritePixelsBandedBegin = Some(pk_image_encode_write_pixels_banded_begin);
    (*pIE).WritePixelsBanded = Some(pk_image_encode_write_pixels_banded);
    (*pIE).WritePixelsBandedEnd = Some(pk_image_encode_write_pixels_banded_end);
    (*pIE).CreateNewFrame = Some(pk_image_encode_create_new_frame);
    (*pIE).Release = Some(pk_image_encode_release);
    (*pIE).bWMP = FALSE;

    err
}

/// Original function: `PKImageDecode_Initialize` at `original/jxrlib/jxrgluelib/JXRGlue.c:799`.
pub unsafe fn pk_image_decode_initialize(
    pID: *mut tagPKImageDecode,
    pStream: *mut WMPStream,
) -> ERR {
    let err;

    (*pID).pStream = pStream;
    (*pID).guidPixFormat = GUID_PKPixelFormatDontCare;
    (*pID).fResX = 96.0;
    (*pID).fResY = 96.0;
    (*pID).cFrame = 1;

    err = ((*(*pID).pStream).GetPos.unwrap_unchecked())((*pID).pStream, &mut (*pID).offStart);
    if err != WMP_errSuccess {
        return WMP_errSuccess;
    }

    (*pID).WMP.wmiDEMisc = tagWmpDEMisc::default();

    WMP_errSuccess
}

/// Original function: `PKImageDecode_GetPixelFormat` at `original/jxrlib/jxrgluelib/JXRGlue.c:819`.
pub unsafe fn pk_image_decode_get_pixel_format(
    pID: *mut tagPKImageDecode,
    pPF: *mut PKPixelFormatGUID,
) -> ERR {
    *pPF = (*pID).guidPixFormat;

    WMP_errSuccess
}

/// Original function: `PKImageDecode_GetSize` at `original/jxrlib/jxrgluelib/JXRGlue.c:828`.
pub unsafe fn pk_image_decode_get_size(
    pID: *mut tagPKImageDecode,
    piWidth: *mut I32,
    piHeight: *mut I32,
) -> ERR {
    *piWidth = (*pID).uWidth as I32;
    *piHeight = (*pID).uHeight as I32;

    WMP_errSuccess
}

/// Original function: `PKImageDecode_GetResolution` at `original/jxrlib/jxrgluelib/JXRGlue.c:839`.
pub unsafe fn pk_image_decode_get_resolution(
    pID: *mut tagPKImageDecode,
    pfResX: *mut Float,
    pfResY: *mut Float,
) -> ERR {
    *pfResX = (*pID).fResX;
    *pfResY = (*pID).fResY;

    WMP_errSuccess
}

/// Original function: `PKImageDecode_GetColorContext` at `original/jxrlib/jxrgluelib/JXRGlue.c:850`.
pub unsafe fn pk_image_decode_get_color_context(
    _pID: *mut tagPKImageDecode,
    _pbColorContext: *mut U8,
    _pcbColorContext: *mut U32,
) -> ERR {
    WMP_errNotYetImplemented
}

/// Original function: `PKImageDecode_GetDescriptiveMetadata` at `original/jxrlib/jxrgluelib/JXRGlue.c:858`.
pub unsafe fn pk_image_decode_get_descriptive_metadata(
    _pIE: *mut tagPKImageDecode,
    _pDescMetadata: *mut DESCRIPTIVEMETADATA,
) -> ERR {
    WMP_errNotYetImplemented
}

/// Original function: `PKImageDecode_Copy` at `original/jxrlib/jxrgluelib/JXRGlue.c:865`.
pub unsafe fn pk_image_decode_copy(
    _pID: *mut tagPKImageDecode,
    _pRect: *const tagPKRect,
    _pb: *mut U8,
    _cbStride: U32,
) -> ERR {
    WMP_errAbstractMethod
}

/// Original function: `PKImageDecode_GetFrameCount` at `original/jxrlib/jxrgluelib/JXRGlue.c:878`.
pub unsafe fn pk_image_decode_get_frame_count(
    pID: *mut tagPKImageDecode,
    puCount: *mut U32,
) -> ERR {
    *puCount = (*pID).cFrame;

    WMP_errSuccess
}

/// Original function: `PKImageDecode_SelectFrame` at `original/jxrlib/jxrgluelib/JXRGlue.c:887`.
pub unsafe fn pk_image_decode_select_frame(_pID: *mut tagPKImageDecode, _uFrame: U32) -> ERR {
    WMP_errSuccess
}

/// Original function: `PKImageDecode_Release` at `original/jxrlib/jxrgluelib/JXRGlue.c:897`.
pub unsafe fn pk_image_decode_release(ppID: *mut *mut tagPKImageDecode) -> ERR {
    let pID = *ppID;

    if (*pID).fStreamOwner != 0 {
        ((*(*pID).pStream).Close.unwrap_unchecked())(&mut (*pID).pStream);
    }

    pk_free(ppID.cast::<*mut libc::c_void>())
}

/// Original function: `PKImageDecode_Create` at `original/jxrlib/jxrgluelib/JXRGlue.c:907`.
pub unsafe fn pk_image_decode_create(ppID: *mut *mut tagPKImageDecode) -> ERR {
    let err;

    err = pk_alloc(
        ppID.cast::<*mut libc::c_void>(),
        std::mem::size_of::<tagPKImageDecode>(),
    );
    if err != WMP_errSuccess {
        return err;
    }

    let pID = *ppID;
    (*pID).Initialize = Some(pk_image_decode_initialize);
    (*pID).GetPixelFormat = Some(pk_image_decode_get_pixel_format);
    (*pID).GetSize = Some(pk_image_decode_get_size);
    (*pID).GetResolution = Some(pk_image_decode_get_resolution);
    (*pID).GetColorContext = Some(pk_image_decode_get_color_context);
    (*pID).GetDescriptiveMetadata = Some(pk_image_decode_get_descriptive_metadata);
    (*pID).Copy = Some(pk_image_decode_copy);
    (*pID).GetFrameCount = Some(pk_image_decode_get_frame_count);
    (*pID).SelectFrame = Some(pk_image_decode_select_frame);
    (*pID).Release = Some(pk_image_decode_release);

    err
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static PFC_COPY_CALLS: AtomicU32 = AtomicU32::new(0);
    static PFC_CONVERT_CALLS: AtomicU32 = AtomicU32::new(0);
    static DECODE_CLOSE_CALLS: AtomicU32 = AtomicU32::new(0);
    static ENCODE_CLOSE_CALLS: AtomicU32 = AtomicU32::new(0);
    use crate::image::sys::strcodec::close_ws_memory;
    use crate::{
        WMP_errAbstractMethod, WMP_errNotYetImplemented, WMP_errOutOfMemory, WMP_errSuccess,
        WMP_errUnsupportedFormat, TRUE,
    };

    #[test]
    fn pkalloc_zero_initializes_and_pkfree_nulls_pointer() {
        let mut ptr: *mut libc::c_void = std::ptr::null_mut();

        unsafe {
            assert_eq!(pk_alloc(&mut ptr, 16), WMP_errSuccess);
            assert!(!ptr.is_null());
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), 16);
            assert!(bytes.iter().all(|&byte| byte == 0));

            assert_eq!(pk_free(&mut ptr), WMP_errSuccess);
            assert!(ptr.is_null());
            assert_eq!(pk_free(std::ptr::null_mut()), WMP_errSuccess);
        }
    }

    #[test]
    fn pkalloc_aligned_returns_aligned_zeroed_pointer_and_frees_base() {
        let mut ptr: *mut libc::c_void = std::ptr::null_mut();

        unsafe {
            assert_eq!(pk_alloc_aligned(&mut ptr, 33, 32), WMP_errSuccess);
            assert!(!ptr.is_null());
            assert_eq!((ptr as usize) % 32, 0);
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), 33);
            assert!(bytes.iter().all(|&byte| byte == 0));

            let hidden =
                ptr.cast::<u8>()
                    .sub(std::mem::size_of::<*mut libc::c_void>()) as *mut *mut u8;
            assert!(!(*hidden).is_null());
            assert!((*hidden) <= hidden.cast::<u8>());

            assert_eq!(pk_free_aligned(&mut ptr), WMP_errSuccess);
            assert!(ptr.is_null());
            assert_eq!(pk_free_aligned(std::ptr::null_mut()), WMP_errSuccess);
        }
    }

    #[test]
    fn pkstrnicmp_matches_c_loop_and_raw_difference() {
        let same_case = b"AbCd\0";
        let other_case = b"aBcE\0";
        let shorter = b"abc\0";

        unsafe {
            assert_eq!(
                pk_strnicmp(
                    same_case.as_ptr().cast::<libc::c_char>(),
                    other_case.as_ptr().cast::<libc::c_char>(),
                    3,
                ),
                0
            );
            assert_eq!(
                pk_strnicmp(
                    same_case.as_ptr().cast::<libc::c_char>(),
                    other_case.as_ptr().cast::<libc::c_char>(),
                    4,
                ),
                b'd' as libc::c_int - b'E' as libc::c_int
            );
            assert_eq!(
                pk_strnicmp(
                    same_case.as_ptr().cast::<libc::c_char>(),
                    shorter.as_ptr().cast::<libc::c_char>(),
                    10,
                ),
                b'd' as libc::c_int
            );
        }
    }

    #[test]
    fn pkalloc_reports_out_of_memory_for_impossible_size() {
        let mut ptr = std::ptr::null_mut();

        unsafe {
            assert_eq!(pk_alloc(&mut ptr, usize::MAX), WMP_errOutOfMemory);
            assert!(ptr.is_null());
        }
    }

    #[test]
    fn pk_create_factory_create_stream_allocates_zeroed_pkstream() {
        let mut stream: *mut tagPKStream = std::ptr::null_mut();

        unsafe {
            assert_eq!(pk_create_factory_create_stream(&mut stream), WMP_errSuccess);
            assert!(!stream.is_null());
            assert!((*stream).InitializeFromFilename.is_none());
            assert!((*stream).Release.is_none());
            assert!((*stream).fp.is_null());

            assert_eq!(
                pk_free((&mut stream as *mut *mut tagPKStream).cast::<*mut libc::c_void>()),
                WMP_errSuccess
            );
            assert!(stream.is_null());
        }
    }

    #[test]
    fn pk_create_factory_sets_stream_callbacks_and_release_frees_factory() {
        let mut factory: *mut tagPKFactory = std::ptr::null_mut();
        let mut backing = [1_u8, 2, 3];
        let mut stream: *mut WMPStream = std::ptr::null_mut();

        unsafe {
            assert_eq!(pk_create_factory(&mut factory, 0x1234), WMP_errSuccess);
            assert!(!factory.is_null());
            assert!((*factory).CreateStream.is_some());
            assert!((*factory).CreateStreamFromFilename.is_some());
            assert!((*factory).CreateStreamFromMemory.is_some());
            assert!((*factory).Release.is_some());

            assert_eq!(
                ((*factory).CreateStreamFromMemory.unwrap_unchecked())(
                    &mut stream,
                    backing.as_mut_ptr().cast(),
                    backing.len(),
                ),
                WMP_errSuccess
            );
            assert!(!stream.is_null());
            assert_eq!((*stream).state.buf.cbBuf, backing.len());
            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
            assert!(stream.is_null());

            assert_eq!(
                ((*factory).Release.unwrap_unchecked())(&mut factory),
                WMP_errSuccess
            );
            assert!(factory.is_null());
        }
    }

    #[test]
    fn pk_codec_factory_create_format_converter_sets_callbacks_and_release_frees_converter() {
        let mut converter: *mut tagPKFormatConverter = std::ptr::null_mut();

        unsafe {
            assert_eq!(
                pk_codec_factory_create_format_converter(&mut converter),
                WMP_errSuccess
            );
            assert!(!converter.is_null());
            assert!((*converter).Initialize.is_some());
            assert!((*converter).InitializeConvert.is_some());
            assert!((*converter).GetPixelFormat.is_some());
            assert!((*converter).GetSourcePixelFormat.is_some());
            assert!((*converter).GetSize.is_some());
            assert!((*converter).GetResolution.is_some());
            assert!((*converter).Copy.is_some());
            assert!((*converter).Convert.is_some());
            assert!((*converter).Release.is_some());

            assert_eq!(
                ((*converter).Release.unwrap_unchecked())(&mut converter),
                WMP_errSuccess
            );
            assert!(converter.is_null());
        }
    }

    #[test]
    fn pk_create_codec_factory_sets_codec_callbacks_and_release_frees_factory() {
        let mut factory: *mut tagPKCodecFactory = std::ptr::null_mut();
        let mut converter: *mut tagPKFormatConverter = std::ptr::null_mut();

        unsafe {
            assert_eq!(
                pk_create_codec_factory(&mut factory, 0x1234),
                WMP_errSuccess
            );
            assert!(!factory.is_null());
            assert!((*factory).CreateCodec.is_some());
            assert!((*factory).CreateDecoderFromFile.is_some());
            assert!((*factory).CreateFormatConverter.is_some());
            assert!((*factory).Release.is_some());

            assert_eq!(
                ((*factory).CreateFormatConverter.unwrap_unchecked())(&mut converter),
                WMP_errSuccess
            );
            assert!(!converter.is_null());
            assert_eq!(
                ((*converter).Release.unwrap_unchecked())(&mut converter),
                WMP_errSuccess
            );

            assert_eq!(
                ((*factory).Release.unwrap_unchecked())(&mut factory),
                WMP_errSuccess
            );
            assert!(factory.is_null());
        }
    }

    #[test]
    fn pk_format_converter_getters_delegate_to_decoder_and_copy_then_convert() {
        PFC_COPY_CALLS.store(0, Ordering::SeqCst);
        PFC_CONVERT_CALLS.store(0, Ordering::SeqCst);

        let mut decoder = tagPKImageDecode {
            Initialize: None,
            GetPixelFormat: Some(|_pID, pPF| {
                unsafe {
                    *pPF = GUID_PKPixelFormat24bppRGB;
                }
                WMP_errSuccess
            }),
            GetSize: Some(|_pID, piWidth, piHeight| {
                unsafe {
                    *piWidth = 640;
                    *piHeight = 480;
                }
                WMP_errSuccess
            }),
            GetResolution: Some(|_pID, pfrX, pfrY| {
                unsafe {
                    *pfrX = 72.0;
                    *pfrY = 96.0;
                }
                WMP_errSuccess
            }),
            GetColorContext: None,
            GetDescriptiveMetadata: None,
            GetRawStream: None,
            Copy: Some(|_pID, _pRect, pb, cbStride| {
                PFC_COPY_CALLS.fetch_add(1, Ordering::SeqCst);
                unsafe {
                    *pb = cbStride as U8;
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
            Convert: Some(|_pFC, _pRect, pb, _cbStride| {
                PFC_CONVERT_CALLS.fetch_add(1, Ordering::SeqCst);
                unsafe {
                    *pb = (*pb).wrapping_add(1);
                }
                WMP_errSuccess
            }),
            Release: None,
            pDecoder: &mut decoder,
            enPixelFormat: GUID_PKPixelFormat32bppBGRA,
        };
        let mut pixel_format = GUID_PKPixelFormatDontCare;
        let mut width = 0;
        let mut height = 0;
        let mut res_x = 0.0;
        let mut res_y = 0.0;
        let rect = tagPKRect::default();
        let mut byte = 0;

        unsafe {
            assert_eq!(
                pk_format_converter_get_pixel_format(&mut converter, &mut pixel_format),
                WMP_errSuccess
            );
            assert!(is_equal_guid(&pixel_format, &GUID_PKPixelFormat32bppBGRA) != 0);

            assert_eq!(
                pk_format_converter_get_source_pixel_format(&mut converter, &mut pixel_format),
                WMP_errSuccess
            );
            assert!(is_equal_guid(&pixel_format, &GUID_PKPixelFormat24bppRGB) != 0);

            assert_eq!(
                pk_format_converter_get_size(&mut converter, &mut width, &mut height),
                WMP_errSuccess
            );
            assert_eq!((width, height), (640, 480));

            assert_eq!(
                pk_format_converter_get_resolution(&mut converter, &mut res_x, &mut res_y),
                WMP_errSuccess
            );
            assert_eq!((res_x, res_y), (72.0, 96.0));

            assert_eq!(
                pk_format_converter_copy(&mut converter, &rect, &mut byte, 7),
                WMP_errSuccess
            );
            assert_eq!(byte, 8);
            assert_eq!(PFC_COPY_CALLS.load(Ordering::SeqCst), 1);
            assert_eq!(PFC_CONVERT_CALLS.load(Ordering::SeqCst), 1);

            assert_eq!(
                pk_format_converter_convert(&mut converter, &rect, &mut byte, 7),
                WMP_errSuccess
            );
        }
    }

    #[test]
    fn pk_image_encode_create_sets_callbacks_and_base_methods_update_fields() {
        let mut encoder: *mut tagPKImageEncode = std::ptr::null_mut();
        let mut backing = [0_u8; 8];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut pixel = 0_u8;

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 5),
                WMP_errSuccess
            );

            assert_eq!(pk_image_encode_create(&mut encoder), WMP_errSuccess);
            assert!(!encoder.is_null());
            assert!((*encoder).Initialize.is_some());
            assert!((*encoder).Terminate.is_some());
            assert!((*encoder).SetPixelFormat.is_some());
            assert!((*encoder).SetSize.is_some());
            assert!((*encoder).SetResolution.is_some());
            assert!((*encoder).SetColorContext.is_some());
            assert!((*encoder).SetDescriptiveMetadata.is_some());
            assert!((*encoder).WritePixels.is_some());
            assert!((*encoder).WriteSource.is_none());
            assert!((*encoder).WritePixelsBandedBegin.is_some());
            assert!((*encoder).WritePixelsBanded.is_some());
            assert!((*encoder).WritePixelsBandedEnd.is_some());
            assert!((*encoder).Transcode.is_none());
            assert!((*encoder).CreateNewFrame.is_some());
            assert!((*encoder).Release.is_some());
            assert_eq!((*encoder).bWMP, FALSE);

            assert_eq!(
                ((*encoder).Initialize.unwrap_unchecked())(
                    encoder,
                    stream,
                    std::ptr::null_mut(),
                    0,
                ),
                WMP_errSuccess
            );
            assert_eq!((*encoder).pStream, stream);
            assert_eq!((*encoder).offStart, 5);
            assert!(is_equal_guid(&(*encoder).guidPixFormat, &GUID_PKPixelFormatDontCare) != 0);
            assert_eq!((*encoder).fResX, 96.0);
            assert_eq!((*encoder).fResY, 96.0);
            assert_eq!((*encoder).cFrame, 1);

            assert_eq!(
                ((*encoder).SetPixelFormat.unwrap_unchecked())(encoder, GUID_PKPixelFormat24bppRGB,),
                WMP_errSuccess
            );
            assert!(is_equal_guid(&(*encoder).guidPixFormat, &GUID_PKPixelFormat24bppRGB) != 0);

            assert_eq!(
                ((*encoder).SetSize.unwrap_unchecked())(encoder, -1, 240),
                WMP_errSuccess
            );
            assert_eq!((*encoder).uWidth, u32::MAX);
            assert_eq!((*encoder).uHeight, 240);

            assert_eq!(
                ((*encoder).SetResolution.unwrap_unchecked())(encoder, 72.0, 144.0),
                WMP_errSuccess
            );
            assert_eq!((*encoder).fResX, 72.0);
            assert_eq!((*encoder).fResY, 144.0);

            assert_eq!(
                ((*encoder).Terminate.unwrap_unchecked())(encoder),
                WMP_errSuccess
            );
            assert_eq!(
                ((*encoder).SetColorContext.unwrap_unchecked())(encoder, &pixel, 1),
                WMP_errNotYetImplemented
            );
            assert_eq!(
                ((*encoder).SetDescriptiveMetadata.unwrap_unchecked())(encoder, std::ptr::null(),),
                WMP_errNotYetImplemented
            );
            assert_eq!(
                ((*encoder).WritePixels.unwrap_unchecked())(encoder, 1, &mut pixel, 1),
                WMP_errAbstractMethod
            );
            assert_eq!(
                ((*encoder).WritePixelsBandedBegin.unwrap_unchecked())(encoder, stream),
                WMP_errAbstractMethod
            );
            assert_eq!(
                ((*encoder).WritePixelsBanded.unwrap_unchecked())(encoder, 1, &mut pixel, 1, TRUE),
                WMP_errAbstractMethod
            );
            assert_eq!(
                ((*encoder).WritePixelsBandedEnd.unwrap_unchecked())(encoder),
                WMP_errAbstractMethod
            );
            assert_eq!(
                ((*encoder).CreateNewFrame.unwrap_unchecked())(encoder, std::ptr::null_mut(), 0,),
                WMP_errSuccess
            );

            assert_eq!(
                ((*encoder).Release.unwrap_unchecked())(&mut encoder),
                WMP_errSuccess
            );
            assert!(encoder.is_null());
        }
    }

    #[test]
    fn pk_image_encode_release_closes_stream_before_freeing_encoder() {
        ENCODE_CLOSE_CALLS.store(0, Ordering::SeqCst);

        let mut encoder: *mut tagPKImageEncode = std::ptr::null_mut();
        let mut stream = WMPStream {
            state: crate::image::sys::windowsmediaphoto::WMPStreamState {
                pvObj: std::ptr::null_mut(),
            },
            fMem: 0,
            Close: Some(|ppWS| {
                ENCODE_CLOSE_CALLS.fetch_add(1, Ordering::SeqCst);
                unsafe {
                    *ppWS = std::ptr::null_mut();
                }
                WMP_errSuccess
            }),
            EOS: None,
            Read: None,
            Write: None,
            SetPos: None,
            GetPos: None,
        };

        unsafe {
            assert_eq!(pk_image_encode_create(&mut encoder), WMP_errSuccess);
            (*encoder).pStream = &mut stream;

            assert_eq!(pk_image_encode_release(&mut encoder), WMP_errSuccess);
            assert!(encoder.is_null());
            assert_eq!(ENCODE_CLOSE_CALLS.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn pk_image_decode_create_sets_callbacks_and_accessors_return_base_fields() {
        let mut decoder: *mut tagPKImageDecode = std::ptr::null_mut();
        let mut backing = [0_u8; 8];
        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let mut pixel_format = GUID_PKPixelFormatDontCare;
        let mut width = 0;
        let mut height = 0;
        let mut res_x = 0.0;
        let mut res_y = 0.0;
        let mut frame_count = 0;

        unsafe {
            assert_eq!(
                create_ws_memory(&mut stream, backing.as_mut_ptr().cast(), backing.len()),
                WMP_errSuccess
            );
            assert_eq!(
                ((*stream).SetPos.unwrap_unchecked())(stream, 3),
                WMP_errSuccess
            );

            assert_eq!(pk_image_decode_create(&mut decoder), WMP_errSuccess);
            assert!(!decoder.is_null());
            assert!((*decoder).Initialize.is_some());
            assert!((*decoder).GetPixelFormat.is_some());
            assert!((*decoder).GetSize.is_some());
            assert!((*decoder).GetResolution.is_some());
            assert!((*decoder).GetColorContext.is_some());
            assert!((*decoder).GetDescriptiveMetadata.is_some());
            assert!((*decoder).Copy.is_some());
            assert!((*decoder).GetFrameCount.is_some());
            assert!((*decoder).SelectFrame.is_some());
            assert!((*decoder).Release.is_some());
            assert!((*decoder).GetRawStream.is_none());

            (*decoder).uWidth = 320;
            (*decoder).uHeight = 240;
            (*decoder).WMP.wmiDEMisc.uImageOffset = 99;

            assert_eq!(
                ((*decoder).Initialize.unwrap_unchecked())(decoder, stream),
                WMP_errSuccess
            );
            assert_eq!((*decoder).pStream, stream);
            assert_eq!((*decoder).offStart, 3);
            assert_eq!((*decoder).fResX, 96.0);
            assert_eq!((*decoder).fResY, 96.0);
            assert_eq!((*decoder).cFrame, 1);
            assert_eq!((*decoder).WMP.wmiDEMisc.uImageOffset, 0);

            assert_eq!(
                ((*decoder).GetPixelFormat.unwrap_unchecked())(decoder, &mut pixel_format),
                WMP_errSuccess
            );
            assert!(is_equal_guid(&pixel_format, &GUID_PKPixelFormatDontCare) != 0);

            assert_eq!(
                ((*decoder).GetSize.unwrap_unchecked())(decoder, &mut width, &mut height),
                WMP_errSuccess
            );
            assert_eq!((width, height), (320, 240));

            assert_eq!(
                ((*decoder).GetResolution.unwrap_unchecked())(decoder, &mut res_x, &mut res_y),
                WMP_errSuccess
            );
            assert_eq!((res_x, res_y), (96.0, 96.0));

            assert_eq!(
                ((*decoder).GetFrameCount.unwrap_unchecked())(decoder, &mut frame_count),
                WMP_errSuccess
            );
            assert_eq!(frame_count, 1);

            assert_eq!(
                ((*decoder).GetColorContext.unwrap_unchecked())(
                    decoder,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ),
                WMP_errNotYetImplemented
            );
            assert_eq!(
                ((*decoder).GetDescriptiveMetadata.unwrap_unchecked())(
                    decoder,
                    std::ptr::null_mut(),
                ),
                WMP_errNotYetImplemented
            );
            assert_eq!(
                ((*decoder).Copy.unwrap_unchecked())(
                    decoder,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    0,
                ),
                WMP_errAbstractMethod
            );
            assert_eq!(
                ((*decoder).SelectFrame.unwrap_unchecked())(decoder, 7),
                WMP_errSuccess
            );

            assert_eq!(
                ((*decoder).Release.unwrap_unchecked())(&mut decoder),
                WMP_errSuccess
            );
            assert!(decoder.is_null());
            assert_eq!(close_ws_memory(&mut stream), WMP_errSuccess);
        }
    }

    #[test]
    fn pk_image_decode_release_closes_owned_stream_before_freeing_decoder() {
        DECODE_CLOSE_CALLS.store(0, Ordering::SeqCst);

        let mut decoder: *mut tagPKImageDecode = std::ptr::null_mut();
        let mut stream = WMPStream {
            state: crate::image::sys::windowsmediaphoto::WMPStreamState {
                pvObj: std::ptr::null_mut(),
            },
            fMem: 0,
            Close: Some(|ppWS| {
                DECODE_CLOSE_CALLS.fetch_add(1, Ordering::SeqCst);
                unsafe {
                    *ppWS = std::ptr::null_mut();
                }
                WMP_errSuccess
            }),
            EOS: None,
            Read: None,
            Write: None,
            SetPos: None,
            GetPos: None,
        };

        unsafe {
            assert_eq!(pk_image_decode_create(&mut decoder), WMP_errSuccess);
            (*decoder).pStream = &mut stream;
            (*decoder).fStreamOwner = TRUE;

            assert_eq!(pk_image_decode_release(&mut decoder), WMP_errSuccess);
            assert!(decoder.is_null());
            assert_eq!(DECODE_CLOSE_CALLS.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn iid_info_matches_known_extensions_by_prefix_case_insensitive() {
        let ext = b".JXR-extra\0";
        let mut info: *const tagPKIIDInfo = std::ptr::null();

        unsafe {
            assert_eq!(
                get_iid_info(ext.as_ptr().cast::<libc::c_char>(), &mut info),
                WMP_errSuccess
            );
            assert!(!info.is_null());
            assert_eq!(*(*info).pIIDEnc, IID_PKImageWmpEncode);
            assert_eq!(*(*info).pIIDDec, IID_PKImageWmpDecode);
        }
    }

    #[test]
    fn image_iid_accessors_return_static_encode_and_decode_iids() {
        let wdp = b".wdp\0";
        let hdp = b".hdp\0";
        let mut iid: *const PKIID = std::ptr::null();

        unsafe {
            assert_eq!(
                get_image_encode_iid(wdp.as_ptr().cast::<libc::c_char>(), &mut iid),
                WMP_errSuccess
            );
            assert_eq!(*iid, IID_PKImageUnsupported);

            assert_eq!(
                get_image_decode_iid(hdp.as_ptr().cast::<libc::c_char>(), &mut iid),
                WMP_errSuccess
            );
            assert_eq!(*iid, IID_PKImageWmpDecode);
        }
    }

    #[test]
    fn iid_info_reports_unsupported_extension_and_clears_info() {
        let ext = b".png\0";
        let mut info: *const tagPKIIDInfo = std::ptr::dangling();
        let mut iid: *const PKIID = std::ptr::dangling();

        unsafe {
            assert_eq!(
                get_iid_info(ext.as_ptr().cast::<libc::c_char>(), &mut info),
                WMP_errUnsupportedFormat
            );
            assert!(info.is_null());
            assert_eq!(
                get_image_decode_iid(ext.as_ptr().cast::<libc::c_char>(), &mut iid),
                WMP_errUnsupportedFormat
            );
        }
    }

    #[test]
    fn pixel_format_lookup_forward_replaces_guid_probe_with_table_entry() {
        let mut info = tagPKPixelInfo {
            pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR),
            cChannel: 99,
            cfColorFormat: -1,
            bdBitDepth: -1,
            cbitUnit: 99,
            grBit: 99,
            uInterpretation: 99,
            uSamplePerPixel: 99,
            uBitsPerSample: 99,
            uSampleFormat: 99,
        };

        unsafe {
            assert_eq!(
                pixel_format_lookup(&mut info, LOOKUP_FORWARD),
                WMP_errSuccess
            );
            assert_eq!(
                info.pGUIDPixFmt,
                std::ptr::addr_of!(GUID_PKPixelFormat24bppBGR)
            );
            assert_eq!(info.cChannel, 3);
            assert_eq!(info.cfColorFormat, CF_RGB);
            assert_eq!(info.bdBitDepth, BD_8);
            assert_eq!(info.cbitUnit, 24);
            assert_eq!(info.grBit, PK_pixfmtBGR);
            assert_eq!(info.uInterpretation, PK_PI_RGB);
        }
    }

    #[test]
    fn pixel_format_lookup_backward_uses_tiff_fields_and_alpha_premul_bits() {
        let mut black_white = tagPKPixelInfo {
            pGUIDPixFmt: std::ptr::null(),
            cChannel: 0,
            cfColorFormat: 0,
            bdBitDepth: 0,
            cbitUnit: 0,
            grBit: PK_pixfmtNul,
            uInterpretation: PK_PI_W0,
            uSamplePerPixel: 1,
            uBitsPerSample: 1,
            uSampleFormat: 1,
        };
        let mut premul = tagPKPixelInfo {
            pGUIDPixFmt: std::ptr::null(),
            cChannel: 0,
            cfColorFormat: 0,
            bdBitDepth: 0,
            cbitUnit: 0,
            grBit: PK_pixfmtHasAlpha | PK_pixfmtPreMul,
            uInterpretation: PK_PI_RGB,
            uSamplePerPixel: 4,
            uBitsPerSample: 8,
            uSampleFormat: 1,
        };

        unsafe {
            assert_eq!(
                pixel_format_lookup(&mut black_white, LOOKUP_BACKWARD_TIF),
                WMP_errSuccess
            );
            assert_eq!(
                black_white.pGUIDPixFmt,
                std::ptr::addr_of!(GUID_PKPixelFormatBlackWhite)
            );
            assert_eq!(black_white.uInterpretation, PK_PI_W0);

            assert_eq!(
                pixel_format_lookup(&mut premul, LOOKUP_BACKWARD_TIF),
                WMP_errSuccess
            );
            assert_eq!(
                premul.pGUIDPixFmt,
                std::ptr::addr_of!(GUID_PKPixelFormat32bppPBGRA)
            );
            assert_eq!(
                premul.grBit,
                PK_pixfmtHasAlpha | PK_pixfmtPreMul | PK_pixfmtBGR
            );
        }
    }

    #[test]
    fn pixel_format_lookup_reports_unsupported_and_hash_scan_returns_first_match() {
        let mut unsupported = tagPKPixelInfo {
            pGUIDPixFmt: std::ptr::addr_of!(GUID_PKPixelFormatDontCare),
            cChannel: 0,
            cfColorFormat: 0,
            bdBitDepth: 0,
            cbitUnit: 0,
            grBit: PK_pixfmtNul,
            uInterpretation: 77,
            uSamplePerPixel: 77,
            uBitsPerSample: 77,
            uSampleFormat: 77,
        };

        unsafe {
            assert_eq!(
                pixel_format_lookup(&mut unsupported, LOOKUP_BACKWARD_TIF),
                WMP_errUnsupportedFormat
            );
            assert_eq!(
                get_pixel_format_from_hash(0x0d),
                std::ptr::addr_of!(GUID_PKPixelFormat24bppRGB)
            );
            assert_eq!(
                get_pixel_format_from_hash(0x05),
                std::ptr::addr_of!(GUID_PKPixelFormatBlackWhite)
            );
            assert!(get_pixel_format_from_hash(0xfe).is_null());
        }
    }
}
