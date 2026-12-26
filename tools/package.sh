#!/usr/bin/env bash
# Builds the FramePlayerX release for the Steam Frame and writes everything
# needed to publish it into dist/:
#
#   dist/frameplayerx-<version>-aarch64.zip   the install archive
#   dist/manifest.json                       update manifest (sign it!)
#   dist/frameplayerx.json                   Frame Control install manifest
#
# Usage: tools/package.sh [--url-base URL] [--notes FILE] [--key PREFIX.key]
#   --url-base  where the zip will be downloadable (default: the GitHub
#               release download URL for this version)
#   --key       sign manifest.json with this fp-release key
#
# Needs: the aarch64 FFmpeg build (tools/build-ffmpeg.sh aarch64) and the
# cross toolchain from tools/build-frame.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
version="$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="frameplayerx"))')"
url_base="https://github.com/frankyfife/frameplayerx_ff/releases/download/v$version"
notes=""
key=""
while [ $# -gt 0 ]; do
  case "$1" in
    --url-base) url_base="$2"; shift 2 ;;
    --notes) notes="$2"; shift 2 ;;
    --key) key="$2"; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done

target=aarch64-unknown-linux-gnu
ffmpeg="$root/third_party/ffmpeg/aarch64/lib"
[ -f "$ffmpeg/libavcodec.so" ] || { echo "missing $ffmpeg; run tools/build-ffmpeg.sh aarch64" >&2; exit 1; }

# What's New: the version that first shipped each change.
FP_WHATS_NEW="$(tools/whats-new.sh "$version")"
export FP_WHATS_NEW

echo "== building FramePlayerX $version for the Steam Frame"
tools/build-frame.sh -p frameplayerx
cargo build --release -p fp-updater --bin fp-release

stage="$root/dist/stage/frameplayerx"
rm -rf "$root/dist/stage" && mkdir -p "$stage/lib" "$stage/licenses" "$stage/assets/steam"
# Cargo already left out the debug info; the symbols stay, so that crash
# reports' backtraces name functions.
cp "target/$target/release/frameplayerx" "$stage/"
for l in avformat.so.61 avcodec.so.61 avfilter.so.10 avutil.so.59 swresample.so.5 swscale.so.8 \
  ass.so.9 fribidi.so.0; do
  cp -L "$ffmpeg/lib$l" "$stage/lib/lib$l"
done
cp packaging/frameplayerx.sh packaging/README.txt LICENSE NOTICE "$stage/"
cp packaging/licenses/* "$stage/licenses/"
cp assets/steam/*.png "$stage/assets/steam/"
# Frame Control makes the library icon from an icon.png at the top of a title.
cp assets/steam/icon.png "$stage/icon.png"
echo "$version" > "$stage/VERSION"
cargo metadata --format-version 1 --filter-platform "$target" | python3 tools/crate-licenses.py \
  > "$stage/licenses/rust-crates.txt"

# Sanity: right architecture, glibc <= 2.28, libraries resolvable.
file "$stage/frameplayerx" | grep -q "ARM aarch64" || { echo "not an aarch64 binary" >&2; exit 1; }
max_glibc="$(objdump -T "$stage/frameplayerx" "$stage"/lib/*.so* 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1)"
echo "highest glibc symbol version: $max_glibc"
case "$max_glibc" in GLIBC_2.2[0-8]|GLIBC_2.1*|GLIBC_2.[0-9]) ;; *) echo "needs newer glibc than 2.28" >&2; exit 1 ;; esac
# shellcheck disable=SC2016 # $ORIGIN is literal in an rpath
readelf -d "$stage/frameplayerx" | grep -qE '(RPATH|RUNPATH).*\$ORIGIN/lib' || { echo "missing \$ORIGIN/lib rpath" >&2; exit 1; }

zip="frameplayerx-$version-aarch64.zip"
rm -f "dist/$zip"
(cd "$root/dist/stage" && find frameplayerx -print0 | sort -z | xargs -0 touch -d "@${SOURCE_DATE_EPOCH:-0}" && zip -qrX9 "$root/dist/$zip" frameplayerx)
echo "== $(du -h "dist/$zip" | cut -f1) dist/$zip"

release="target/release/fp-release"
args=(manifest --version "$version" --zip "dist/$zip" --url-base "$url_base" --out dist/manifest.json)
[ -n "$notes" ] && args+=(--notes "$notes")
"$release" "${args[@]}"
"$release" frame-control --name FramePlayerX --zip "dist/$zip" --url "$url_base/$zip" --out dist/frameplayerx.json \
  --manifest-url "$url_base/frameplayerx.json"
if [ -n "$key" ]; then
  "$release" sign dist/manifest.json --key "$key"
else
  echo "note: dist/manifest.json is unsigned; run: fp-release sign dist/manifest.json --key PREFIX.key"
fi
rm -rf "$root/dist/stage"
ls -la dist
