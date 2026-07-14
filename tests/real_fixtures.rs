use jpegxr_translated::common::include::guiddef::is_equal_guid;
use jpegxr_translated::image::sys::strcodec::create_ws_file;
use jpegxr_translated::image::sys::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMTranscodingParam, WMPStream,
};
use jpegxr_translated::jxrgluelib::jxrglue::{
    pixel_format_lookup, pk_codec_factory_create_decoder_from_file, tagPKImageDecode,
    tagPKImageEncode, tagPKPixelInfo, tagPKRect, GUID_PKPixelFormatDontCare, LOOKUP_FORWARD,
    YUV_444,
};
use jpegxr_translated::jxrgluelib::jxrglue_jxr::pk_image_encode_create_wmp;
use jpegxr_translated::WMP_errSuccess;
use std::ffi::CString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

fn collect_jxr_paths(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("failed to read fixture directory {}: {err}", dir.display()))
    {
        let path = entry.expect("fixture directory entry").path();
        if path.is_dir() {
            collect_jxr_paths(&path, paths);
        } else if path.extension().is_some_and(|ext| ext == "jxr") {
            paths.push(path);
        }
    }
}

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("data")
}

fn all_fixture_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    collect_jxr_paths(&fixture_root(), &mut paths);
    paths.sort();
    paths
}

fn top_level_fixture_paths() -> Vec<PathBuf> {
    let mut paths = fs::read_dir(fixture_root())
        .expect("fixtures/data should exist")
        .map(|entry| entry.expect("fixture directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jxr"))
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

unsafe fn open_decoder(path: &Path) -> *mut tagPKImageDecode {
    let c_path = CString::new(path.to_string_lossy().as_bytes())
        .unwrap_or_else(|_| panic!("fixture path contains NUL: {}", path.display()));
    let mut decoder: *mut tagPKImageDecode = std::ptr::null_mut();

    assert_eq!(
        pk_codec_factory_create_decoder_from_file(c_path.as_ptr(), &mut decoder),
        WMP_errSuccess,
        "decoder create/init failed for {}",
        path.display()
    );
    assert!(
        !decoder.is_null(),
        "decoder pointer is null for {}",
        path.display()
    );

    decoder
}

#[test]
fn real_jxr_fixtures_open_and_publish_metadata() {
    let fixtures = all_fixture_paths();
    assert!(!fixtures.is_empty(), "expected real JPEG-XR fixtures");

    for path in fixtures {
        unsafe {
            let mut decoder = open_decoder(&path);

            let mut width = 0;
            let mut height = 0;
            assert_eq!(
                ((*decoder).GetSize.unwrap_unchecked())(&mut *decoder, &mut width, &mut height),
                WMP_errSuccess,
                "GetSize failed for {}",
                path.display()
            );
            assert!(width > 0, "zero width for {}", path.display());
            assert!(height > 0, "zero height for {}", path.display());

            let mut pixel_format = GUID_PKPixelFormatDontCare;
            assert_eq!(
                ((*decoder).GetPixelFormat.unwrap_unchecked())(&mut *decoder, &mut pixel_format),
                WMP_errSuccess,
                "GetPixelFormat failed for {}",
                path.display()
            );
            assert_eq!(
                is_equal_guid(&pixel_format, &GUID_PKPixelFormatDontCare),
                0,
                "pixel format was not populated for {}",
                path.display()
            );

            assert_eq!(
                ((*decoder).Release.unwrap_unchecked())(&mut decoder),
                WMP_errSuccess,
                "Release failed for {}",
                path.display()
            );
            assert!(
                decoder.is_null(),
                "decoder was not nulled for {}",
                path.display()
            );
        }
    }
}

#[test]
fn small_real_fixtures_match_upstream_jxrlib_decode_bytes() {
    for path in top_level_fixture_paths() {
        assert_decode_matches_upstream(&path);
    }
}

#[test]
fn first_tile_real_fixtures_match_upstream_jxrlib_decode_bytes() {
    let first_tiles_dir = fixture_root().join("first-tiles");
    let mut paths = Vec::new();
    collect_jxr_paths(&first_tiles_dir, &mut paths);
    paths.sort();
    assert!(!paths.is_empty(), "expected first-tiles JPEG-XR fixtures");

    for path in paths {
        assert_decode_matches_upstream(&path);
    }
}

#[test]
fn czi_extracted_real_fixtures_match_upstream_jxrlib_decode_bytes() {
    let czi_dir = fixture_root().join("czi-openslide-zeiss5-cropped-small");
    let mut paths = Vec::new();
    collect_jxr_paths(&czi_dir, &mut paths);
    paths.sort();
    assert!(!paths.is_empty(), "expected CZI-extracted JPEG-XR fixtures");

    for path in paths {
        assert_decode_matches_upstream(&path);
    }
}

#[test]
fn translated_transcode_output_decodes_like_source_with_upstream_jxrlib() {
    let source = fixture_root().join("sample.jxr");
    let output = std::env::temp_dir().join(format!(
        "jpegxr-translated-transcode-{}-{}.jxr",
        std::process::id(),
        source.file_stem().unwrap().to_string_lossy()
    ));
    let _ = fs::remove_file(&output);

    unsafe {
        let mut decoder = open_decoder(&source);
        let mut width = 0;
        let mut height = 0;
        assert_eq!(
            ((*decoder).GetSize.unwrap_unchecked())(&mut *decoder, &mut width, &mut height),
            WMP_errSuccess,
            "GetSize failed for {}",
            source.display()
        );

        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let output_c = CString::new(output.to_string_lossy().as_bytes())
            .unwrap_or_else(|_| panic!("output path contains NUL: {}", output.display()));
        assert_eq!(
            create_ws_file(&mut stream, output_c.as_ptr(), c"wb+".as_ptr(),),
            WMP_errSuccess,
            "failed to create output stream {}",
            output.display()
        );

        let mut encoder: *mut tagPKImageEncode = std::ptr::null_mut();
        assert_eq!(
            pk_image_encode_create_wmp(&mut encoder),
            WMP_errSuccess,
            "failed to create WMP encoder"
        );
        let mut params = tagCWMIStrCodecParam::default();
        assert_eq!(
            ((*encoder).Initialize.unwrap_unchecked())(
                encoder,
                stream,
                (&mut params as *mut tagCWMIStrCodecParam).cast(),
                std::mem::size_of::<tagCWMIStrCodecParam>(),
            ),
            WMP_errSuccess,
            "encoder Initialize failed"
        );

        let mut transcode = tagCWMTranscodingParam {
            cLeftX: 0,
            cWidth: width as usize,
            cTopY: 0,
            cHeight: height as usize,
            bfBitstreamFormat: (*decoder).WMP.wmiSCP.bfBitstreamFormat,
            uAlphaMode: (*decoder).WMP.wmiSCP.uAlphaMode,
            sbSubband: (*decoder).WMP.wmiSCP.sbSubband,
            oOrientation: (*decoder).WMP.wmiI.oOrientation,
            bIgnoreOverlap: (*decoder).WMP.bIgnoreOverlap,
        };
        assert_eq!(
            ((*encoder).Transcode.unwrap_unchecked())(encoder, decoder, &mut transcode),
            WMP_errSuccess,
            "encoder Transcode failed"
        );
        assert_eq!(
            ((*encoder).Release.unwrap_unchecked())(&mut encoder),
            WMP_errSuccess,
            "encoder Release failed"
        );
        assert!(encoder.is_null(), "encoder was not nulled");
        assert_eq!(
            ((*decoder).Release.unwrap_unchecked())(&mut decoder),
            WMP_errSuccess,
            "decoder Release failed"
        );
        assert!(decoder.is_null(), "decoder was not nulled");
    }

    let (source_size, source_bits, source_pixels) = decode_with_upstream(&source);
    let (output_size, output_bits, output_pixels) = decode_with_upstream(&output);
    assert_eq!(source_size, output_size, "transcoded output size changed");
    assert_eq!(
        source_bits, output_bits,
        "transcoded output bit depth changed"
    );
    assert_eq!(
        source_pixels, output_pixels,
        "transcoded output pixels differ from source"
    );

    let _ = fs::remove_file(output);
}

#[test]
fn translated_encode_output_decodes_with_upstream_jxrlib() {
    let source = fixture_root().join("red.jxr");
    let output = std::env::temp_dir().join(format!(
        "jpegxr-translated-encode-{}-{}.jxr",
        std::process::id(),
        source.file_stem().unwrap().to_string_lossy()
    ));
    let _ = fs::remove_file(&output);

    let (source_size, source_bits, source_pixels) = decode_with_upstream(&source);
    let (width, height) = source_size;
    let stride = width as usize * source_bits.div_ceil(8);
    let mut encoded_pixels = source_pixels.clone();

    unsafe {
        let mut decoder = open_decoder(&source);
        let mut pixel_format = GUID_PKPixelFormatDontCare;
        assert_eq!(
            ((*decoder).GetPixelFormat.unwrap_unchecked())(&mut *decoder, &mut pixel_format),
            WMP_errSuccess,
            "GetPixelFormat failed for {}",
            source.display()
        );
        assert_eq!(
            ((*decoder).Release.unwrap_unchecked())(&mut decoder),
            WMP_errSuccess,
            "decoder Release failed"
        );

        let mut stream: *mut WMPStream = std::ptr::null_mut();
        let output_c = CString::new(output.to_string_lossy().as_bytes())
            .unwrap_or_else(|_| panic!("output path contains NUL: {}", output.display()));
        assert_eq!(
            create_ws_file(&mut stream, output_c.as_ptr(), c"wb+".as_ptr()),
            WMP_errSuccess,
            "failed to create output stream {}",
            output.display()
        );

        let mut encoder: *mut tagPKImageEncode = std::ptr::null_mut();
        assert_eq!(
            pk_image_encode_create_wmp(&mut encoder),
            WMP_errSuccess,
            "failed to create WMP encoder"
        );
        let mut params = tagCWMIStrCodecParam {
            cfColorFormat: YUV_444,
            ..tagCWMIStrCodecParam::default()
        };
        assert_eq!(
            ((*encoder).Initialize.unwrap_unchecked())(
                encoder,
                stream,
                (&mut params as *mut tagCWMIStrCodecParam).cast(),
                std::mem::size_of::<tagCWMIStrCodecParam>(),
            ),
            WMP_errSuccess,
            "encoder Initialize failed"
        );
        assert_eq!(
            ((*encoder).SetPixelFormat.unwrap_unchecked())(encoder, pixel_format),
            WMP_errSuccess,
            "encoder SetPixelFormat failed"
        );
        assert_eq!(
            ((*encoder).SetSize.unwrap_unchecked())(encoder, width, height),
            WMP_errSuccess,
            "encoder SetSize failed"
        );
        assert_eq!(
            ((*encoder).WritePixels.unwrap_unchecked())(
                encoder,
                height as u32,
                encoded_pixels.as_mut_ptr(),
                stride as u32,
            ),
            WMP_errSuccess,
            "encoder WritePixels failed"
        );
        assert_eq!(
            ((*encoder).Release.unwrap_unchecked())(&mut encoder),
            WMP_errSuccess,
            "encoder Release failed"
        );
        assert!(encoder.is_null(), "encoder was not nulled");
    }

    let (output_size, output_bits, output_pixels) = decode_with_upstream(&output);
    assert_eq!(source_size, output_size, "encoded output size changed");
    assert_eq!(source_bits, output_bits, "encoded output bit depth changed");
    assert!(
        !output_pixels.is_empty(),
        "encoded output decoded to no pixels"
    );

    let _ = fs::remove_file(output);
}

fn assert_decode_matches_upstream(path: &Path) {
    unsafe {
        let mut decoder = open_decoder(path);
        let mut width = 0;
        let mut height = 0;
        assert_eq!(
            ((*decoder).GetSize.unwrap_unchecked())(&mut *decoder, &mut width, &mut height),
            WMP_errSuccess,
            "GetSize failed for {}",
            path.display()
        );
        assert!(width > 0 && height > 0, "empty fixture {}", path.display());

        let mut pixel_format = GUID_PKPixelFormatDontCare;
        assert_eq!(
            ((*decoder).GetPixelFormat.unwrap_unchecked())(&mut *decoder, &mut pixel_format),
            WMP_errSuccess,
            "GetPixelFormat failed for {}",
            path.display()
        );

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
            WMP_errSuccess,
            "pixel format lookup failed for {}",
            path.display()
        );
        let bytes_per_pixel = (pixel_info.cbitUnit as usize).div_ceil(8);
        let stride = width as usize * bytes_per_pixel;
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
            WMP_errSuccess,
            "Copy failed for {}",
            path.display()
        );

        let (oracle_size, oracle_bits, oracle_pixels) = decode_with_upstream(path);
        let (oracle_width, oracle_height) = oracle_size;
        assert_eq!(
            (width, height),
            (oracle_width, oracle_height),
            "{}",
            path.display()
        );
        assert_eq!(
            pixel_info.cbitUnit as usize,
            oracle_bits,
            "{}",
            path.display()
        );
        assert_eq!(pixels, oracle_pixels, "{}", path.display());

        assert_eq!(
            ((*decoder).Release.unwrap_unchecked())(&mut decoder),
            WMP_errSuccess,
            "Release failed for {}",
            path.display()
        );
    }
}

fn decode_with_upstream(path: &Path) -> ((i32, i32), usize, Vec<u8>) {
    let mut oracle =
        jpegxr::ImageDecode::with_reader(File::open(path).unwrap_or_else(|err| {
            panic!("failed to open oracle fixture {}: {err}", path.display())
        }))
        .unwrap_or_else(|err| panic!("oracle decode init failed for {}: {err}", path.display()));
    let (width, height) = oracle
        .get_size()
        .unwrap_or_else(|err| panic!("oracle GetSize failed for {}: {err}", path.display()));
    let oracle_info =
        jpegxr::PixelInfo::from_format(oracle.get_pixel_format().unwrap_or_else(|err| {
            panic!("oracle GetPixelFormat failed for {}: {err}", path.display())
        }));
    let bits_per_pixel = oracle_info.bits_per_pixel();
    let stride = width as usize * bits_per_pixel.div_ceil(8);
    let mut pixels = vec![0u8; stride * height as usize];
    oracle
        .copy_all(&mut pixels, stride)
        .unwrap_or_else(|err| panic!("oracle Copy failed for {}: {err}", path.display()));
    ((width, height), bits_per_pixel, pixels)
}
