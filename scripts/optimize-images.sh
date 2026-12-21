#!/usr/bin/env bash
# Writes compressed, display-sized copies of the site's images (and the demo
# video) from their sources in assets/ into public/images/. The sources stay
# as the editable originals.
#
# Why public/ and not asset!(): dx 0.7 re-encodes every image it outputs and
# makes already-compressed files several times bigger, with no way to opt out.
# The deploy workflow copies public/ over dx's output after building, so these
# exact bytes are what ships. (Under `dx serve` you get dx's re-encoded copies,
# which is fine for development.)
#
# Sizes are ~3x the largest CSS size each image is shown at. Re-run after
# changing a source image. Requires ImageMagick (`magick`).
#
#   scripts/optimize-images.sh
set -euo pipefail
cd "$(dirname "$0")/../assets"

webp() { # webp <src> <resize-geometry|-> [quality]
	local src=$1 size=$2 q=${3:-82}
	local out="../public/images/${src%.*}.webp"
	mkdir -p "$(dirname "$out")"
	if [ "$size" = "-" ]; then
		magick "$src" -depth 8 -quality "$q" "$out"
	else
		magick "$src" -depth 8 -resize "$size" -quality "$q" "$out"
	fi
	printf '%-45s %6s KB -> %5s KB\n' "$src" $(($(stat -f%z "$src" 2>/dev/null || stat -c%s "$src") / 1024)) $(($(stat -f%z "$out" 2>/dev/null || stat -c%s "$out") / 1024))
}

# App icons: shown at most 112px (size-28).
for app in redfin guitar-tuner peg-puzzle-classic; do
	webp "apps/$app/icon.png" 336x336 90
done

# App Store screenshots: shown 192px wide (w-48).
for app in guitar-tuner peg-puzzle-classic; do
	for i in 1 2 3; do
		webp "apps/$app/screenshot-$i.png" '576x>'
	done
done

# Home page: hero is cropped to 288x162 (w-72 aspect-video); its source is only
# 322px tall, so keep full size. Profile is shown at 80px (size-20).
webp kody/avatar-hero.png -
webp kody/avatar-profile.jpg 240x240
webp kody/wilmington-io.png 48x48 90

# Redfin demo video: source is 120fps / 9 Mbps. Re-encode to 30fps H.264 MP4
# with faststart (playback can begin before the whole file downloads), plus a
# poster frame shown while it loads. Needs ffmpeg (e.g. `nix shell nixpkgs#ffmpeg`).
if command -v ffmpeg >/dev/null; then
	ffmpeg -v error -y -i apps/redfin/demo.mov -an -r 30 -c:v libx264 -preset veryslow -crf 26 \
		-pix_fmt yuv420p -profile:v high -movflags +faststart ../public/images/apps/redfin/demo.mp4
	ffmpeg -v error -y -ss 2 -i ../public/images/apps/redfin/demo.mp4 -frames:v 1 -f image2pipe -c:v png - |
		magick - -quality 80 ../public/images/apps/redfin/demo-poster.webp
	echo "public/images/apps/redfin/demo.mp4 + demo-poster.webp"
else
	echo "ffmpeg not found; skipping apps/redfin/demo.mp4" >&2
fi
