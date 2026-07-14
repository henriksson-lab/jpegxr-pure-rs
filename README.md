# jpegxr-translated

Faithful Rust translation restart for the JXRLib JPEG-XR codebase.

The target is identical decoded output, not a redesigned JPEG-XR
implementation. The Rust tree should remain audit-friendly: each original C
function gets one idiomatic snake_case Rust function mapped back to the
original name, source files mirror the original directory layout, and `.c`/`.h`
siblings are merged into one Rust module for the same basename.

## Source Baseline

Original source copied into this repository:

```text
original/jxrlib/
```

Source package:

- Rust crate: `jpegxr` `0.3.1`
- Repository from package metadata: `https://github.com/brion/jpegxr.git`
- Git hash from `.cargo_vcs_info.json`:
  `3e8b298304cd8a42e773afb0af5cf57bd49549c4`
- Original local source copied from:
  `/home/mahogny/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/jpegxr-0.3.1/jxrlib`

The copied JXRLib tree identifies itself as "JPEG XR Device Porting Kit v1.0 -
April 2013".

## License

The upstream package license files were copied to:

- `LICENSE.md`
- `LICENSE.json`

The package metadata declares `BSD-3-Clause`.

## Citation

Use the implementation and standards lineage when citing this translation work:

- Microsoft JPEG XR Device Porting Kit v1.0, April 2013.
- ITU-T Recommendation T.832, JPEG XR image coding specification.
- ITU-T Recommendation T.835, JPEG XR reference software.
- Rust `jpegxr` crate `0.3.1`, repository hash
  `3e8b298304cd8a42e773afb0af5cf57bd49549c4`.

## Translation State

The initial scaffold was generated from `original/jxrlib` with
`code-complexity-comparator` from:

```text
/data/henriksson/github/claude/code-complexity-comparator
```

Generated analysis files:

- `generated/original-c.json`: CCC report for the original C tree.
- `generated/rust-scaffold.json`: CCC report for the Rust scaffold.
- `generated/porting-order.csv`: bottom-up translation order from CCC.
- `ccc_mapping.toml`: one-to-one Rust/C function mapping.

Current translation properties:

- 522 tracked original functions in `generated/porting-order.csv`.
- 522 tracked Rust translations marked complete.
- 0 untranslated functions in `generated/porting-order.csv`.
- Source modules under `src/` mirror `original/jxrlib/`.
- Structs preserve original names and field boundaries where translated so far.

Rust function names should be idiomatic snake_case while `ccc_mapping.toml`
records the original C function name for auditability. Do not add helper
functions; keep logic in the one-to-one Rust function that maps to the original
function. Only unavoidable boundary type/adapter definitions should sit outside
that function mapping.

## Real-Data Validation

Pinned JPEG-XR fixtures are recorded under `fixtures/` and can be refreshed
with:

```sh
bash tools/download-fixtures.sh small
bash tools/download-fixtures.sh first-tiles
python3 tools/extract-czi-jpegxr-fixtures.py \
  /data/henriksson/github/claude/bioformats-rs/external-fixtures/data/czi/openslide.cs.cmu.edu/download/openslide-testdata/Zeiss/Zeiss-5-Cropped.czi \
  fixtures/data/czi-openslide-zeiss5-cropped-small \
  --count 10 \
  --prefix Zeiss-5-Cropped
```

The integration tests in `tests/real_fixtures.rs` open the pinned fixtures
through the translated decoder and compare decoded bytes against the local
upstream `jpegxr` `0.3.1` JXRLib wrapper. This oracle is a dev-dependency only.
The same integration test also runs translated transcode on `sample.jxr`,
decodes the translated output with upstream JXRLib, and compares pixels against
the source. Direct encode is covered by encoding decoded `red.jxr` pixels with
the translated encoder and checking that upstream JXRLib can decode the result
with the expected dimensions and bit depth.

Latest verified command:

```sh
cargo test
```

Current result: 102 source-derived unit tests plus 6 real-data integration
tests pass. The real-data tests cover 29 pinned JPEG-XR files: the 5-file
`small` set, the 14-file `first-tiles` set, and 10 OpenSlide Zeiss
CZI-extracted JPEG-XR tile payloads.

## Workflow

Analyze original and Rust trees:

```sh
/data/henriksson/github/claude/code-complexity-comparator/target/release/ccc-rs analyze original/jxrlib -l c --recurse -o generated/original-c.json
/data/henriksson/github/claude/code-complexity-comparator/target/release/ccc-rs analyze src -l rust --recurse -o generated/rust-scaffold.json
```

Regenerate or update bottom-up order:

```sh
/data/henriksson/github/claude/code-complexity-comparator/target/release/ccc-rs order generated/original-c.json --merge generated/porting-order.csv -o generated/porting-order.csv
```

Check mapping coverage:

```sh
/data/henriksson/github/claude/code-complexity-comparator/target/release/ccc-rs missing generated/rust-scaffold.json generated/original-c.json --mapping ccc_mapping.toml
```

Compile/check:

```sh
cargo check
cargo test
```
