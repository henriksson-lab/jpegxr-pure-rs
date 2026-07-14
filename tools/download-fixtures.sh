#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: tools/download-fixtures.sh [small|first-tiles|all]

Downloads commit-pinned JPEG-XR fixtures listed in fixtures/manifest.tsv into
fixtures/data/ and verifies byte count plus SHA-256.
USAGE
}

set_name="${1:-small}"
case "$set_name" in
  small|first-tiles|all) ;;
  -h|--help)
    usage
    exit 0
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
crate_dir="$(cd -- "$script_dir/.." && pwd)"
manifest="$crate_dir/fixtures/manifest.tsv"
data_dir="$crate_dir/fixtures/data"

if ! command -v curl >/dev/null 2>&1; then
  echo "curl is required" >&2
  exit 1
fi
if ! command -v sha256sum >/dev/null 2>&1; then
  echo "sha256sum is required" >&2
  exit 1
fi

mkdir -p "$data_dir"

downloaded=0
while IFS=$'\t' read -r fixture_set relative_path expected_bytes expected_sha256 url _note; do
  case "$fixture_set" in
    ''|\#*) continue ;;
  esac
  if [[ "$set_name" != "all" && "$fixture_set" != "$set_name" ]]; then
    continue
  fi

  destination="$data_dir/$relative_path"
  mkdir -p "$(dirname -- "$destination")"

  if [[ ! -f "$destination" ]]; then
    echo "download $relative_path"
    curl --fail --location --show-error --silent "$url" --output "$destination"
  else
    echo "verify $relative_path"
  fi

  actual_bytes="$(wc -c < "$destination" | tr -d ' ')"
  if [[ "$actual_bytes" != "$expected_bytes" ]]; then
    echo "byte-count mismatch for $relative_path: expected $expected_bytes got $actual_bytes" >&2
    exit 1
  fi

  actual_sha256="$(sha256sum "$destination" | awk '{print $1}')"
  if [[ "$actual_sha256" != "$expected_sha256" ]]; then
    echo "sha256 mismatch for $relative_path: expected $expected_sha256 got $actual_sha256" >&2
    exit 1
  fi

  downloaded=$((downloaded + 1))
done < "$manifest"

echo "verified $downloaded fixture(s) in $data_dir"
