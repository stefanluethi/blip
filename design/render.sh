#!/usr/bin/env bash
# Renders an HTML study to images small enough to look at: with headless Firefox in a
# tall window, the empty rest trimmed, shrunk to 1000 px wide and cut into parts of
# 1200 px height.
#
#   design/render.sh design/blip-<topic>.html [width, default 1400] [height, default 6000]
#
# Firefox renders the window, not the page: give a larger height when the end is cut.
#
# Prints the directory with part-00.png, part-01.png, ...
set -euo pipefail
page=$(realpath "$1")
out=$(mktemp -d)
mkdir "$out/profile"
firefox --headless --no-remote --profile "$out/profile" --window-size="${2:-1400},${3:-6000}" \
    --screenshot "$out/full.png" "file://$page" > "$out/firefox.log" 2>&1 ||
    { tail -n 20 "$out/firefox.log"; exit 1; }
magick "$out/full.png" -trim +repage -resize '1000x>' -crop 1000x1200 +repage "$out/part-%02d.png"
rm -rf "$out/profile" "$out/full.png"
echo "$out"
