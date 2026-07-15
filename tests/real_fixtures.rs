use jpegxr::{
    decode_bytes, decode_file, decode_reader, encode_to_path, transcode_file_to_path, Decoder,
};
use std::fs::{self, File};
use std::io::Cursor;
use std::path::{Path, PathBuf};

fn collect_jxr_paths(dir: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("failed to read fixture directory {}: {err}", dir.display()))
    {
        let path = entry.expect("directory entry is readable").path();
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
        .expect("fixture directory is readable")
        .map(|entry| entry.expect("directory entry is readable").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jxr"))
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

#[test]
fn real_jxr_fixtures_open_and_publish_metadata() {
    let fixtures = all_fixture_paths();
    assert!(!fixtures.is_empty(), "expected real JPEG-XR fixtures");

    for path in fixtures {
        let mut decoder = Decoder::open(&path).unwrap_or_else(|err| {
            panic!("decoder create/init failed for {}: {err}", path.display())
        });
        let (width, height) = decoder
            .dimensions()
            .unwrap_or_else(|err| panic!("dimensions failed for {}: {err}", path.display()));
        assert!(width > 0, "zero width for {}", path.display());
        assert!(height > 0, "zero height for {}", path.display());
        let pixel_format = decoder
            .pixel_format()
            .unwrap_or_else(|err| panic!("pixel format failed for {}: {err}", path.display()));
        assert!(
            pixel_format.bits_per_pixel() > 0,
            "pixel format was not populated for {}",
            path.display()
        );
    }
}

#[test]
fn decode_accepts_borrowed_slices_owned_bytes_and_readers() {
    let source = fixture_root().join("sample.jxr");
    let bytes = fs::read(&source).expect("fixture readable");

    let borrowed = Decoder::from_slice(&bytes)
        .expect("borrowed slice decoder")
        .decode()
        .expect("borrowed slice decode");
    let convenience = decode_bytes(&bytes).expect("borrowed bytes convenience decode");
    let owned = Decoder::from_bytes(bytes.clone())
        .expect("owned bytes decoder")
        .decode()
        .expect("owned bytes decode");
    let reader = decode_reader(Cursor::new(bytes)).expect("reader decode");

    assert_eq!(borrowed.dimensions(), convenience.dimensions());
    assert_eq!(borrowed.dimensions(), owned.dimensions());
    assert_eq!(borrowed.dimensions(), reader.dimensions());
    assert_eq!(borrowed.pixel_format(), convenience.pixel_format());
    assert_eq!(borrowed.pixel_format(), owned.pixel_format());
    assert_eq!(borrowed.pixel_format(), reader.pixel_format());
    assert_eq!(borrowed.pixels(), convenience.pixels());
    assert_eq!(borrowed.pixels(), owned.pixels());
    assert_eq!(borrowed.pixels(), reader.pixels());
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
        "jpegxr-pure-rs-transcode-{}-{}.jxr",
        std::process::id(),
        source
            .file_stem()
            .expect("fixture path has a file stem")
            .to_string_lossy()
    ));
    let _ = fs::remove_file(&output);

    transcode_file_to_path(&source, &output)
        .unwrap_or_else(|err| panic!("transcode failed for {}: {err}", source.display()));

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
        "jpegxr-pure-rs-encode-{}-{}.jxr",
        std::process::id(),
        source
            .file_stem()
            .expect("fixture path has a file stem")
            .to_string_lossy()
    ));
    let _ = fs::remove_file(&output);

    let (source_size, source_bits, source_pixels) = decode_with_upstream(&source);
    let (width, height) = source_size;

    let source_image = decode_file(&source).expect("source decodes through translated API");
    assert_eq!(source_image.dimensions(), (width as u32, height as u32));
    encode_to_path(&source_image, &output)
        .unwrap_or_else(|err| panic!("encode failed for {}: {err}", output.display()));

    let (output_size, output_bits, output_pixels) = decode_with_upstream(&output);
    assert_eq!(source_size, output_size, "encoded output size changed");
    assert_eq!(source_bits, output_bits, "encoded output bit depth changed");
    assert_eq!(
        output_pixels.len(),
        source_pixels.len(),
        "encoded output pixel buffer length changed"
    );
    assert!(
        output_pixels.iter().any(|&pixel| pixel != 0),
        "encoded output decoded to all-zero pixels"
    );

    let _ = fs::remove_file(output);
}

fn assert_decode_matches_upstream(path: &Path) {
    let image = decode_file(path)
        .unwrap_or_else(|err| panic!("translated decode failed for {}: {err}", path.display()));
    let (oracle_size, oracle_bits, oracle_pixels) = decode_with_upstream(path);
    let (oracle_width, oracle_height) = oracle_size;
    assert_eq!(
        image.dimensions(),
        (oracle_width as u32, oracle_height as u32),
        "{}",
        path.display()
    );
    assert_eq!(
        image.pixel_format().bits_per_pixel(),
        oracle_bits,
        "{}",
        path.display()
    );
    assert_eq!(image.pixels(), oracle_pixels, "{}", path.display());
}

fn decode_with_upstream(path: &Path) -> ((i32, i32), usize, Vec<u8>) {
    let mut oracle =
        original_jpegxr::ImageDecode::with_reader(File::open(path).unwrap_or_else(|err| {
            panic!("failed to open oracle fixture {}: {err}", path.display())
        }))
        .unwrap_or_else(|err| panic!("oracle decode init failed for {}: {err}", path.display()));
    let (width, height) = oracle
        .get_size()
        .unwrap_or_else(|err| panic!("oracle GetSize failed for {}: {err}", path.display()));
    let oracle_info =
        original_jpegxr::PixelInfo::from_format(oracle.get_pixel_format().unwrap_or_else(|err| {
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
