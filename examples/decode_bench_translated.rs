use jpegxr_translated::common::include::guiddef::is_equal_guid;
use jpegxr_translated::jxrgluelib::jxrglue::{
    pixel_format_lookup, pk_codec_factory_create_decoder_from_file, tagPKImageDecode,
    tagPKPixelInfo, tagPKRect, GUID_PKPixelFormatDontCare, LOOKUP_FORWARD,
};
use jpegxr_translated::WMP_errSuccess;
use std::ffi::CString;
use std::fs;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

fn collect_jxr_paths(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_jxr_paths(&path, paths);
        } else if path.extension().is_some_and(|ext| ext == "jxr") {
            paths.push(path);
        }
    }
}

unsafe fn decode_one(path: &Path) -> usize {
    let c_path = CString::new(path.to_string_lossy().as_bytes()).unwrap();
    let mut decoder: *mut tagPKImageDecode = std::ptr::null_mut();
    assert_eq!(
        pk_codec_factory_create_decoder_from_file(c_path.as_ptr(), &mut decoder),
        WMP_errSuccess
    );
    assert!(!decoder.is_null());

    let mut width = 0;
    let mut height = 0;
    assert_eq!(
        ((*decoder).GetSize.unwrap_unchecked())(&mut *decoder, &mut width, &mut height),
        WMP_errSuccess
    );
    let mut pixel_format = GUID_PKPixelFormatDontCare;
    assert_eq!(
        ((*decoder).GetPixelFormat.unwrap_unchecked())(&mut *decoder, &mut pixel_format),
        WMP_errSuccess
    );
    assert_eq!(is_equal_guid(&pixel_format, &GUID_PKPixelFormatDontCare), 0);

    let mut pixel_info = tagPKPixelInfo {
        pGUIDPixFmt: &pixel_format,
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
    assert_eq!(
        pixel_format_lookup(&mut pixel_info, LOOKUP_FORWARD),
        WMP_errSuccess
    );
    let stride = width as usize * (pixel_info.cbitUnit as usize).div_ceil(8);
    let mut pixels = vec![0u8; stride * height as usize];
    let rect = tagPKRect {
        X: 0,
        Y: 0,
        Width: width,
        Height: height,
    };
    assert_eq!(
        ((*decoder).Copy.unwrap_unchecked())(
            &mut *decoder,
            &rect,
            pixels.as_mut_ptr(),
            stride as u32,
        ),
        WMP_errSuccess
    );
    assert_eq!(
        ((*decoder).Release.unwrap_unchecked())(&mut decoder),
        WMP_errSuccess
    );
    pixels.len()
}

fn main() {
    let iterations = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<usize>().ok())
        .unwrap_or(1);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("data");
    let mut paths = Vec::new();
    collect_jxr_paths(&root, &mut paths);
    paths.sort();

    let saved_stdout = unsafe {
        libc::fflush(std::ptr::null_mut());
        let saved = libc::dup(libc::STDOUT_FILENO);
        let dev_null = fs::File::options().write(true).open("/dev/null").unwrap();
        libc::dup2(dev_null.as_raw_fd(), libc::STDOUT_FILENO);
        saved
    };

    let mut bytes = 0usize;
    for _ in 0..iterations {
        for path in &paths {
            bytes += unsafe { decode_one(path) };
        }
    }

    unsafe {
        libc::fflush(std::ptr::null_mut());
        libc::dup2(saved_stdout, libc::STDOUT_FILENO);
        libc::close(saved_stdout);
    }
    eprintln!(
        "decoder=translated iterations={} files={} decoded_bytes={}",
        iterations,
        paths.len(),
        bytes
    );
}
