# JPEG-XR Fixtures

Fixtures are downloaded on demand rather than vendored in this crate.

Primary source:

- Repository: `https://github.com/glencoesoftware/jxrlib`
- Commit: `19cc1fa19ca6607449d210aea946b3187f808f2c`
- License metadata observed in `java/pom.xml`: `Simplified BSD License`

Use:

```sh
bash tools/download-fixtures.sh small
bash tools/download-fixtures.sh first-tiles
bash tools/download-fixtures.sh all
python3 tools/extract-czi-jpegxr-fixtures.py \
  /data/henriksson/github/claude/bioformats-rs/external-fixtures/data/czi/openslide.cs.cmu.edu/download/openslide-testdata/Zeiss/Zeiss-5-Cropped.czi \
  fixtures/data/czi-openslide-zeiss5-cropped-small \
  --count 10 \
  --prefix Zeiss-5-Cropped
```

Downloaded files are written under `fixtures/data/`, which is ignored by Git.
The manifest records pinned raw URLs, expected byte counts, and SHA-256 hashes.

The `small` set is intended for ordinary decoder smoke tests. The `first-tiles`
set contains Bio-Formats/OME-style first-tile JPEG-XR samples and includes a
larger lossless fixture. The `czi-openslide-zeiss5-cropped-small` directory
contains the 10 smallest JPEG-XR subblock payloads extracted from the local
OpenSlide `Zeiss-5-Cropped.czi` fixture.
