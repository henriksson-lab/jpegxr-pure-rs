#!/usr/bin/env python3
"""Extract small JPEG-XR subblock payloads from a CZI file.

This is fixture tooling only. It mirrors the CZI subblock byte-range layout
used by the parent bioformats-rs Zeiss CZI reader and writes standalone JXR
payloads for the translated JPEG-XR decoder tests.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
from dataclasses import dataclass
from pathlib import Path


SEG_HEADER = 32


@dataclass(frozen=True)
class Entry:
    index: int
    file_position: int
    compression: int
    dims: dict[str, tuple[int, int, int]]

    def start(self, dim: str) -> int:
        return self.dims.get(dim, (0, 1, 1))[0]

    def stored_size(self, dim: str) -> int:
        return self.dims.get(dim, (0, 1, 1))[2]


def u64(data: bytes, offset: int) -> int:
    return struct.unpack_from("<Q", data, offset)[0]


def i64(data: bytes, offset: int) -> int:
    return struct.unpack_from("<q", data, offset)[0]


def i32(data: bytes, offset: int) -> int:
    return struct.unpack_from("<i", data, offset)[0]


def segment_type(header: bytes) -> str:
    return header[:16].split(b"\0", 1)[0].decode("ascii", errors="replace")


def valid_segment_position(position: int, file_len: int) -> bool:
    return position > 0 and position + SEG_HEADER <= file_len


def choose_segment_position(primary: int, fallback: int, file_len: int) -> int:
    if valid_segment_position(primary, file_len):
        return primary
    if valid_segment_position(fallback, file_len):
        return fallback
    return 0


def parse_entry(index: int, data: bytes) -> Entry:
    file_position = i64(data, 6)
    compression = i32(data, 18)
    dim_count = max(i32(data, 28), 0)
    dims: dict[str, tuple[int, int, int]] = {}
    for dim_index in range(dim_count):
        offset = 32 + dim_index * 20
        if offset + 20 > len(data):
            break
        name = (
            data[offset : offset + 4]
            .split(b"\0", 1)[0]
            .decode("ascii", errors="replace")
            .strip()
        )
        if name:
            dims[name] = (
                i32(data, offset + 4),
                i32(data, offset + 8),
                i32(data, offset + 16),
            )
    return Entry(index, file_position, compression, dims)


def read_entries(path: Path) -> list[Entry]:
    with path.open("rb") as handle:
        file_len = path.stat().st_size
        header = handle.read(SEG_HEADER)
        if len(header) != SEG_HEADER or not segment_type(header).startswith("ZISRAWFILE"):
            raise ValueError(f"not a CZI file: {path}")
        file_header = handle.read(80)
        real_dir_position = u64(file_header, 52)
        legacy_dir_position = u64(file_header, 36)
        dir_position = choose_segment_position(real_dir_position, legacy_dir_position, file_len)
        if dir_position == 0:
            return []

        handle.seek(dir_position)
        dir_header = handle.read(SEG_HEADER)
        allocated = u64(dir_header, 16)
        used = u64(dir_header, 24) or allocated
        body_header = handle.read(128)
        entry_count = i32(body_header, 0)
        body_size = min(max(allocated, used) - 128, file_len - handle.tell())
        data = handle.read(body_size)

    entries: list[Entry] = []
    offset = 0
    fixed_stride = 256 if len(data) >= entry_count * 256 else None
    for index in range(max(entry_count, 0)):
        if offset + 32 > len(data):
            break
        dim_count = max(i32(data, offset + 28), 0)
        compact_len = 32 + dim_count * 20
        stride = fixed_stride or compact_len
        if offset + compact_len > len(data):
            break
        entry_len = min(stride, len(data) - offset)
        entries.append(parse_entry(index, data[offset : offset + entry_len]))
        offset += stride
    return entries


def subblock_data_range(handle, entry: Entry) -> tuple[int, int]:
    handle.seek(entry.file_position + SEG_HEADER)
    sb_hdr = handle.read(16)
    metadata_size = max(i32(sb_hdr, 0), 0)
    data_size = u64(sb_hdr, 8)

    de_hdr = handle.read(32)
    dim_count = max(i32(de_hdr, 28), 0)
    dir_entry_len = 32 + 20 * dim_count
    padding = max(0, 256 - (16 + dir_entry_len))
    data_offset = (
        entry.file_position
        + SEG_HEADER
        + 16
        + dir_entry_len
        + padding
        + metadata_size
    )
    return data_offset, data_size


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("czi", type=Path)
    parser.add_argument("output_dir", type=Path)
    parser.add_argument("--count", type=int, default=10)
    parser.add_argument("--prefix", default=None)
    args = parser.parse_args()

    source_name = args.prefix or args.czi.stem
    entries = [entry for entry in read_entries(args.czi) if entry.compression == 4]
    if not entries:
        raise SystemExit(f"no JPEG-XR CZI subblocks found in {args.czi}")

    candidates: list[tuple[int, Entry]] = []
    with args.czi.open("rb") as handle:
        for entry in entries:
            _offset, size = subblock_data_range(handle, entry)
            candidates.append((size, entry))

    args.output_dir.mkdir(parents=True, exist_ok=True)
    for size, entry in sorted(candidates, key=lambda item: item[0])[: args.count]:
        with args.czi.open("rb") as handle:
            offset, data_size = subblock_data_range(handle, entry)
            handle.seek(offset)
            data = handle.read(data_size)
        if len(data) != data_size:
            raise SystemExit(f"short read for entry {entry.index}")

        name = (
            f"{source_name}-entry{entry.index:03d}-"
            f"{entry.stored_size('X')}x{entry.stored_size('Y')}-{data_size}.jxr"
        )
        destination = args.output_dir / name
        destination.write_bytes(data)
        digest = hashlib.sha256(data).hexdigest()
        print(f"{destination}\t{len(data)}\t{digest}")


if __name__ == "__main__":
    main()
