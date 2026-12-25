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
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("transcode.jxr");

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

    let bytes = jpegxr::transcode_bytes_to_vec(&fs::read(&source).unwrap()).unwrap();
    assert_eq!(bytes, fs::read(&output).unwrap());
}

#[test]
fn translated_encode_output_decodes_with_upstream_jxrlib() {
    let source = fixture_root().join("red.jxr");
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("encode.jxr");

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

    let bytes = jpegxr::encode_to_vec(&source_image).unwrap();
    assert_eq!(bytes, fs::read(&output).unwrap());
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
    let mut expected = oracle_pixels;
    if image.pixel_format().has_alpha() && oracle_bits == 32 {
        let bytes = fs::read(path).unwrap();
        if let Some(alpha) = decode_separate_alpha(&bytes, expected.len() / 4) {
            for (pixel, a) in expected.chunks_exact_mut(4).zip(alpha) {
                pixel[3] = a;
            }
        }
    }
    assert_eq!(image.pixels(), expected, "{}", path.display());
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

// JXRLib's default Copy leaves the alpha channel untouched. Decode the
// separate 8-bit plane as a grayscale image with the same dimensions.
fn decode_separate_alpha(bytes: &[u8], pixels: usize) -> Option<Vec<u8>> {
    let (offset, _) = alpha_location(bytes)?;
    let mut gray = bytes.to_vec();
    let guid = directory_value(bytes, 0xbc01).unwrap();
    gray[guid + 15] = 0x08; // GUID_PKPixelFormat8bppGray
    let size = bytes.len() - offset;
    let range = directory_range(&gray);
    for entry in gray[range].chunks_exact_mut(12) {
        let value = match u16::from_le_bytes([entry[0], entry[1]]) {
            0xbcc0 => offset,
            0xbcc1 => size,
            0xbcc2 | 0xbcc3 => 0,
            _ => continue,
        };
        entry[8..].copy_from_slice(&(value as u32).to_le_bytes());
    }
    let mut file = tempfile::tempfile().unwrap();
    std::io::Write::write_all(&mut file, &gray).unwrap();
    std::io::Seek::rewind(&mut file).unwrap();
    let mut oracle = original_jpegxr::ImageDecode::with_reader(file).unwrap();
    let (width, height) = oracle.get_size().unwrap();
    assert_eq!(width as usize * height as usize, pixels);
    let mut alpha = vec![0; pixels];
    oracle.copy_all(&mut alpha, width as usize).unwrap();
    Some(alpha)
}

fn directory_range(bytes: &[u8]) -> std::ops::Range<usize> {
    let start = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(bytes[start..start + 2].try_into().unwrap()) as usize;
    start + 2..start + 2 + count * 12
}

fn directory_value(bytes: &[u8], tag: u16) -> Option<usize> {
    bytes[directory_range(bytes)]
        .chunks_exact(12)
        .find(|entry| entry[..2] == tag.to_le_bytes())
        .map(|entry| u32::from_le_bytes(entry[8..].try_into().unwrap()) as usize)
}

fn alpha_location(bytes: &[u8]) -> Option<(usize, usize)> {
    Some((
        directory_value(bytes, 0xbcc2)?,
        directory_value(bytes, 0xbcc3)?,
    ))
}

#[test]
fn transcode_preserves_binary_metadata_and_primary_stream_size() {
    let source = fs::read(fixture_root().join("sample.jxr")).unwrap();
    let mut profile = vec![0; 132];
    profile[..4].copy_from_slice(&132u32.to_be_bytes());
    profile[36..40].copy_from_slice(b"acsp");
    for (tag, typ, payload) in [
        (0x8773u16, 7u16, &[0, 1, 0, 2][..]),
        (0x8773, 7, &profile[..]),
        (0x02bc, 1, b"<x/>"),
        (0x02bc, 1, b"<dc:format>image/jxr</dc:format>"),
        (0x83bb, 4, b"\x1c\x02\x05\x00\x03abc"),
        (0x8649, 1, b"8BIM\x04\x04\x00\x00\x00\x00\x00\x00"),
    ] {
        let mut input = source.clone();
        let offset = input.len().next_multiple_of(2) as u32;
        let count = if typ == 4 {
            payload.len() / 4
        } else {
            payload.len()
        };
        let entry = insert_metadata_entry(&mut input, tag, typ, count as u32);
        if payload.len() <= 4 {
            entry[..payload.len()].copy_from_slice(payload);
        } else {
            entry.copy_from_slice(&offset.to_le_bytes());
            input.resize(offset as usize, 0);
            input.extend_from_slice(payload);
        }

        let output = jpegxr::transcode_bytes_to_vec(&input).unwrap();
        let start = directory_value(&output, 0xbcc0).unwrap();
        let len = directory_value(&output, 0xbcc1).unwrap();
        assert_eq!(
            start + len,
            directory_value(&output, 0xbcc2).unwrap_or(output.len())
        );
        let entry = output[directory_range(&output)]
            .chunks_exact(12)
            .find(|entry| entry[..2] == tag.to_le_bytes())
            .unwrap();
        assert_eq!(&entry[4..8], &(payload.len() as u32).to_le_bytes());
        if payload.len() <= 4 {
            assert_eq!(&entry[8..], payload);
        } else {
            let pos = directory_value(&output, tag).unwrap();
            assert_eq!(&output[pos..pos + payload.len()], payload);
        }
    }
}

#[test]
fn planar_alpha_survives_encoding_and_transcoding() {
    let source = fs::read(fixture_root().join("sample-with-alpha.jxr")).unwrap();
    let image = decode_bytes(&source).unwrap();
    let pixels = image.pixels().len() / 4;
    let alpha = decode_separate_alpha(&source, pixels).unwrap();
    assert!(alpha.windows(2).any(|p| p[0] != p[1]));
    let transcoded = jpegxr::transcode_bytes_to_vec(&source).unwrap();
    let color_end = directory_value(&transcoded, 0xbcc0).unwrap()
        + directory_value(&transcoded, 0xbcc1).unwrap();
    assert_eq!(color_end, alpha_location(&transcoded).unwrap().0);
    assert_eq!(decode_bytes(&transcoded).unwrap().pixels(), image.pixels());
    for output in [transcoded, jpegxr::encode_to_vec(&image).unwrap()] {
        let (offset, count) = alpha_location(&output).unwrap();
        assert_eq!(offset + count, output.len());
        assert_eq!(decode_separate_alpha(&output, pixels).unwrap(), alpha);
        let decoded = decode_bytes(&output).unwrap();
        assert!(decoded
            .pixels()
            .chunks_exact(4)
            .map(|p| p[3])
            .eq(alpha.iter().copied()));
    }
}

#[test]
fn rectangular_transcode_preserves_all_display_orientations() {
    let source = decode_file(fixture_root().join("sample-with-alpha.jxr")).unwrap();
    // Use a tall, non-macroblock-aligned crop with an independent alpha plane.
    let (width, height) = (7usize, 19usize);
    let mut encoded = Vec::new();
    jpegxr::Encoder::new()
        .encode_pixels_to_writer(
            width as u32,
            height as u32,
            source.pixel_format(),
            source.pixels(),
            source.stride(),
            &mut encoded,
        )
        .unwrap();
    let original = decode_bytes(&encoded).unwrap();
    let range = directory_range(&encoded);
    let tag = encoded[range.clone()]
        .chunks_exact(12)
        .position(|entry| entry[..2] == 0xbc02u16.to_le_bytes())
        .unwrap();
    let pos = range.start + tag * 12 + 8;
    for transform in 0u32..=8 {
        encoded[pos..pos + 4].copy_from_slice(&transform.to_le_bytes());
        // T.832 A.7.19 recommends treating reserved values as identity.
        let orientation = if transform < 8 { transform } else { 0 };
        let (w, h) = if orientation >= 4 {
            (height, width)
        } else {
            (width, height)
        };
        let mut expected = vec![0; width * height * 4];
        for y in 0..height {
            for x in 0..width {
                let (mut dx, mut dy) = if orientation >= 4 {
                    (height - 1 - y, x)
                } else {
                    (x, y)
                };
                if orientation & 2 != 0 {
                    dx = w - 1 - dx;
                }
                if orientation & 1 != 0 {
                    dy = h - 1 - dy;
                }
                let from = (y * width + x) * 4;
                let to = (dy * w + dx) * 4;
                expected[to..to + 4].copy_from_slice(&original.pixels()[from..from + 4]);
            }
        }
        let decoded = decode_bytes(&encoded).unwrap();
        assert_eq!(decoded.dimensions(), (w as u32, h as u32));
        assert_eq!(decoded.pixels(), expected, "orientation {transform}");
        let output = jpegxr::transcode_bytes_to_vec(&encoded).unwrap();
        assert_eq!(directory_value(&output, 0xbc80), Some(width));
        assert_eq!(directory_value(&output, 0xbc81), Some(height));
        assert_eq!(directory_value(&output, 0xbc02), Some(orientation as usize));
        let result = decode_bytes(&output).unwrap();
        assert_eq!(result.dimensions(), decoded.dimensions());
        assert_eq!(
            result.pixels(),
            expected,
            "transcoded orientation {transform}"
        );
    }
}

// Replace the identity orientation entry without moving the image stream.
// The test tags all sort before the pixel format entry.
fn insert_metadata_entry(input: &mut [u8], tag: u16, kind: u16, count: u32) -> &mut [u8] {
    let range = directory_range(input);
    let entries = &mut input[range];
    assert_eq!(&entries[12..14], &0xbc02u16.to_le_bytes());
    assert_eq!(&entries[20..24], &[0; 4]);
    entries.copy_within(..12, 12);
    entries[..2].copy_from_slice(&tag.to_le_bytes());
    entries[2..4].copy_from_slice(&kind.to_le_bytes());
    entries[4..8].copy_from_slice(&count.to_le_bytes());
    entries[8..12].fill(0);
    &mut entries[8..12]
}

#[test]
fn transcode_relocates_exif_and_gps_values() {
    let source = fs::read(fixture_root().join("sample.jxr")).unwrap();
    // ExposureTime and GPSAltitude both use a single unsigned rational.
    for (tag, field) in [(0x8769u16, 0x829au16), (0x8825, 6)] {
        let mut input = source.clone();
        let directory = input.len().next_multiple_of(2) as u32;
        insert_metadata_entry(&mut input, tag, 4, 1).copy_from_slice(&directory.to_le_bytes());
        input.resize(directory as usize, 0);
        input.extend_from_slice(&1u16.to_le_bytes());
        input.extend_from_slice(&field.to_le_bytes());
        input.extend_from_slice(&5u16.to_le_bytes());
        input.extend_from_slice(&1u32.to_le_bytes());
        input.extend_from_slice(&(directory + 24).to_le_bytes());
        input.resize(directory as usize + 24, 0);
        let value = [1, 0, 0, 0, 125, 0, 0, 0];
        input.extend_from_slice(&value);
        let output = jpegxr::transcode_bytes_to_vec(&input).unwrap();
        let pos = directory_value(&output, tag).expect("retained metadata directory");
        assert_eq!(
            &output[pos..pos + 10],
            &input[directory as usize..directory as usize + 10]
        );
        let data = u32::from_le_bytes(output[pos + 10..pos + 14].try_into().unwrap()) as usize;
        assert_eq!(&output[data..data + 8], &value);
        assert!(decode_bytes(&input).unwrap().pixels() == decode_bytes(&output).unwrap().pixels());
    }
}

#[test]
fn transcode_retains_descriptive_fields() {
    let source = fs::read(fixture_root().join("sample.jxr")).unwrap();
    // Replace the identity orientation entry, keeping the directory sorted.
    for (tag, kind, count, value) in [
        (0x0129u16, 3u16, 2u32, &[2, 0, 9, 0][..]),
        (0x013b, 2, 10, "Ada\0René\0".as_bytes()),
        (0x4746, 3, 1, &[4, 0]),
        (0x9c9b, 1, 6, &[65, 0, 66, 0, 0, 0]),
    ] {
        let mut input = source.clone();
        let offset = input.len() as u32;
        let entry = insert_metadata_entry(&mut input, tag, kind, count);
        if value.len() <= 4 {
            entry[..value.len()].copy_from_slice(value);
        } else {
            entry.copy_from_slice(&offset.to_le_bytes());
            input.extend_from_slice(value);
        }
        let output = jpegxr::transcode_bytes_to_vec(&input).unwrap();
        let entry = output[directory_range(&output)]
            .chunks_exact(12)
            .find(|e| e[..2] == tag.to_le_bytes())
            .expect("descriptive tag retained");
        assert_eq!(&entry[2..4], &kind.to_le_bytes());
        assert_eq!(&entry[4..8], &count.to_le_bytes());
        if value.len() <= 4 {
            assert_eq!(&entry[8..8 + value.len()], value);
        } else {
            let start = directory_value(&output, tag).unwrap();
            assert_eq!(&output[start..start + value.len()], value);
        }
    }
}
