#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(clippy::missing_safety_doc)]

//! Faithful Rust translation scaffold for JXRLib JPEG-XR.

pub type Bool = i32;
pub type Char = i8;
pub type Double = f64;
pub type Int = i32;
pub type I8 = i8;
pub type I16 = i16;
pub type I32 = i32;
pub type Long = i64;
pub type PixelC = u8;
pub type PixelI = i32;
pub type UInt = u32;
pub type ULong = u64;
pub type U8 = u8;
pub type U16 = u16;
pub type U32 = u32;
pub type ERR = i32;
pub type ERR_CODE = i32;

pub const FALSE: Bool = 0;
pub const TRUE: Bool = 1;

pub const ICERR_OK: ERR_CODE = 0;
pub const ICERR_ERROR: ERR_CODE = -1;

pub const WMP_errSuccess: ERR = 0;
pub const WMP_errFail: ERR = -1;
pub const WMP_errNotYetImplemented: ERR = -2;
pub const WMP_errAbstractMethod: ERR = -3;
pub const WMP_errOutOfMemory: ERR = -101;
pub const WMP_errFileIO: ERR = -102;
pub const WMP_errBufferOverflow: ERR = -103;
pub const WMP_errInvalidParameter: ERR = -104;
pub const WMP_errInvalidArgument: ERR = -105;
pub const WMP_errUnsupportedFormat: ERR = -106;
pub const WMP_errIncorrectCodecVersion: ERR = -107;
pub const WMP_errIndexNotFound: ERR = -108;
pub const WMP_errOutOfSequence: ERR = -109;
pub const WMP_errNotInitialized: ERR = -110;
pub const WMP_errMustBeMultipleOf16LinesUntilLastCall: ERR = -111;
pub const WMP_errPlanarAlphaBandedEncRequiresTempFile: ERR = -112;
pub const WMP_errAlphaModeCannotBeTranscoded: ERR = -113;
pub const WMP_errIncorrectCodecSubVersion: ERR = -114;

#[derive(Debug, Clone, Copy, Default)]
pub struct CccOpaque;

#[derive(Debug, Clone, Copy, Default)]
pub struct CccTodo;

pub mod common;
pub mod image;
pub mod jxrgluelib;
