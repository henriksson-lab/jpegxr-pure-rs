#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(clippy::missing_safety_doc)]

//! Faithful Rust translation scaffold for JXRLib JPEG-XR.

pub const FALSE: i32 = 0;
pub const TRUE: i32 = 1;

pub const ICERR_OK: i32 = 0;
pub const ICERR_ERROR: i32 = -1;

pub const WMP_errSuccess: i32 = 0;
pub const WMP_errFail: i32 = -1;
pub const WMP_errNotYetImplemented: i32 = -2;
pub const WMP_errAbstractMethod: i32 = -3;
pub const WMP_errOutOfMemory: i32 = -101;
pub const WMP_errFileIO: i32 = -102;
pub const WMP_errBufferOverflow: i32 = -103;
pub const WMP_errInvalidParameter: i32 = -104;
pub const WMP_errInvalidArgument: i32 = -105;
pub const WMP_errUnsupportedFormat: i32 = -106;
pub const WMP_errIncorrectCodecVersion: i32 = -107;
pub const WMP_errIndexNotFound: i32 = -108;
pub const WMP_errOutOfSequence: i32 = -109;
pub const WMP_errNotInitialized: i32 = -110;
pub const WMP_errMustBeMultipleOf16LinesUntilLastCall: i32 = -111;
pub const WMP_errPlanarAlphaBandedEncRequiresTempFile: i32 = -112;
pub const WMP_errAlphaModeCannotBeTranscoded: i32 = -113;
pub const WMP_errIncorrectCodecSubVersion: i32 = -114;

pub mod common;
pub mod image;
pub mod jxrgluelib;
