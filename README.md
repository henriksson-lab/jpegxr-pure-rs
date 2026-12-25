# jpegxr-pure-rs

Faithful Rust translation of the JXRLib JPEG-XR (based on JXRLib "JPEG XR Device Porting Kit v1.0 April 2013)

* 2026-12-23 **v0.2.0** — Hardened input validation and error handling. Fixed alpha, orientation, and metadata handling for better JPEG XR compliance.
* 2206-08-01: Added CI
* 2026-07-26: API maybe stable; awaiting integration in one upstream library
* 2026-07-15: Basic testing done

## This is an LLM-mediated faithful translation, not the original code

* You can [see how we approach translations here](https://github.com/henriksson-lab/rustification)
* In short, we mostly agree with [this manifesto](https://rewrites.bio/)
* **Check the original GitHub pages for information about the package**. This README is kept sparse on purpose. It is not meant to be the primary source of information.
* Translations are not endorsed by the original authors unless otherwise noted. **Do not send bug
  reports to the original developers**. Use the Rust translation GitHub issues page instead.
* If this is scientific code and you use it for your research:
  * Please cite the original authors
  * Behavior is not guaranteed to be the same as the original version. Be sure to specify the git commit hash of the Rust translation
  * If you like our translations, feel free to also cite [our preprint](https://doi.org/10.48550/arXiv.2608.13029)
* We aim to match JXRLib wherever its behavior conforms to the
  [JPEG XR specification](https://www.itu.int/rec/T-REC-T.832). When the two differ,
  we follow the specification and add regression tests for the corrected behavior.

## Public API

The crate root exposes the intended safe API. The translated JXRLib modules are
internal implementation detail.

Basic use:

```rust
fn main() -> Result<(), jpegxr::Error> {
    let bytes = std::fs::read("image.jxr")?;
    let image = jpegxr::Decoder::from_slice(&bytes)?.decode()?;

    println!(
        "{}x{}, {} bits/pixel",
        image.width(),
        image.height(),
        image.pixel_format().bits_per_pixel()
    );

    std::fs::write("image.raw", image.pixels())?;
    Ok(())
}
```

Decode from a file:

```rust
let image = jpegxr::decode_file("image.jxr")?;
println!("{}x{}", image.width(), image.height());
let pixels = image.pixels();
```

Use `image.stride()` to step between packed rows. YUV 4:2:0 stores a 2×2
group as four luma bytes in row order followed by U and V. Its buffer has
`height.div_ceil(2)` packed rows. YUV 4:2:2 stores horizontal pairs as UYVY.
Both formats keep a complete group at odd edges. For quarter-turn rotations
of 4:2:2, decoding averages adjacent chroma samples to restore horizontal pairs.

Decode data that is already in memory:

```rust
let bytes = std::fs::read("image.jxr")?;
let image = jpegxr::Decoder::from_slice(&bytes)?.decode()?;
```

Decode from any `Read` source:

```rust
let image = jpegxr::decode_reader(reader)?;
```

Encode or transcode to any `Write` target:

```rust
jpegxr::encode_to_writer(&image, writer)?;
jpegxr::transcode_reader_to_writer(reader, writer)?;
```

Transcoding retains supported descriptive fields, ICC profiles, XMP, IPTC,
Photoshop, EXIF, and GPS metadata. This can include location and author
information. Review the metadata before sharing a transcoded image.

Legacy JPEG XR streams with subversion 0 use an older scaling transform.
Transcoding writes the current header, which can change decoded pixels for
these inputs. To preserve their original rendering, decode first and then
encode the pixels in a lossless format.

## Command line interface

The optional command-line binary provides simple inspection and conversion
helpers. Enable it with the default-off `cli` feature:

```sh
cargo run --features cli --bin jpegxr -- info input.jxr
cargo run --features cli --bin jpegxr -- decode-raw input.jxr output.raw
cargo run --features cli --bin jpegxr -- transcode input.jxr output.jxr
```

Runnable examples:

```sh
cargo run --example decode_file -- image.jxr
cargo run --example decode_memory -- image.jxr
cargo run --example transcode_reader_writer -- input.jxr output.jxr
```



## Real-Data Validation

In the full development repository, pinned JPEG-XR fixtures are recorded under
`fixtures/` and can be refreshed with:

```sh
bash tools/download-fixtures.sh small
bash tools/download-fixtures.sh first-tiles
python3 tools/extract-czi-jpegxr-fixtures.py \
  path/to/Zeiss-5-Cropped.czi \
  fixtures/data/czi-openslide-zeiss5-cropped-small \
  --count 10 \
  --prefix Zeiss-5-Cropped
```

The integration tests in `tests/real_fixtures.rs` open the pinned fixtures
through the translated decoder and compare decoded bytes against the local
upstream `jpegxr` `0.3.1` JXRLib wrapper. This oracle is a dev-dependency only.
For BGRA fixtures with a separate alpha plane, the wrapper leaves the alpha
channel untouched by default. The tests decode that plane separately with
JXRLib as grayscale and compare all four channels. The encoder and transcoder
write the alpha plane length in `ALPHA_BYTE_COUNT` as specified in T.832
A.7.30. The decoder also accepts older JXRLib files that store the end offset
in that field.

The integration suite also runs translated transcode on `sample.jxr`,
decodes the translated output with upstream JXRLib, and compares pixels against
the source. Direct encode is covered by encoding decoded `red.jxr` pixels with
the translated encoder and checking that upstream JXRLib can decode the result
with the expected dimensions and bit depth.



### Decode Benchmark

The full development repository includes matching release benchmark examples
for the upstream JXRLib wrapper and this translated decoder. Reproduce the
parity check and benchmark from the repository root with:

```sh
CARGO_TARGET_DIR=.tmp/target cargo test --test real_fixtures
CARGO_TARGET_DIR=.tmp/target cargo build --release --examples

mkdir -p .tmp/bench
for decoder in original translated; do
  for run in 1 2 3; do
    /usr/bin/time \
      -f "decoder=${decoder} run=${run} elapsed_s=%e user_s=%U sys_s=%S max_rss_kb=%M" \
      -o ".tmp/bench/time_${decoder}_${run}.txt" \
      ".tmp/target/release/examples/decode_bench_${decoder}" 20 \
      > /dev/null \
      2> ".tmp/bench/stderr_${decoder}_${run}.txt"
  done
done

cat .tmp/bench/time_*.txt
grep -h "decoded_bytes" .tmp/bench/stderr_*.txt
```

Benchmark workload:

- 29 pinned `.jxr` fixtures under `fixtures/data`.
- 20 full decode iterations per run.
- 3 measured runs per decoder.
- Decoded byte parity: both decoders produced `646,520,320` bytes per run.

Measured with `/usr/bin/time` on this host:

| Decoder | Avg wall time | Avg user time | Avg max RSS | Throughput |
| --- | ---: | ---: | ---: | ---: |
| Upstream `jpegxr` wrapper | 7.64 s | 7.42 s | 11,201 KB | 80.7 MiB/s |
| Translated Rust decoder | 6.85 s | 6.67 s | 12,061 KB | 90.0 MiB/s |

On this fixture set the translated decoder was `1.115x` faster wall-clock
(`11.5%`) and used 860 KB more max RSS (`7.7%`). "Upstream" here means the
local `jpegxr` `0.3.1` dev-dependency used by `tests/real_fixtures.rs` as the
decode oracle, not a standalone C command-line binary.




## License

New BSD License (BSD)

## Citing

The original software is cited as:

> Microsoft Corporation, "JPEG XR Device Porting Kit Specification," version 1.0, Apr. 2013.

If you use our translation, we recommend that you also cite the precise version you use. If you link to [crates.io](http://crates.io), you can cite the version number;
but if you link to our Git repository, for reproducibility, it is better that you provide the URL to the repository and the git hash (Github lists it high up on the page as 7 letters, under the Code button, e.g. '21751cd')

In addition, we appreciate if you cite the paper below describing the translation approach. If for some reason you struggle with journal citation limits, please prioritizing citing the original software over our translation paper.

> Johan Henriksson. Static analysis-guided agentic AI translation enables Rust as a full stack bioinformatics language. arXiv:2608.13029, 2026. https://doi.org/10.48550/arXiv.2608.13029
