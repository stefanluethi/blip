#!/usr/bin/env bash
# Renders the screenshots of blip into a scratch directory and compares them, pixel by
# pixel, with the committed ones in source/screenshots.
#
#   shots.sh            list the shots that changed, are new or are gone
#   shots.sh --update   also copy the changed and new ones to source/screenshots
#
# For each changed shot it writes the committed and the new one side by side, at half
# size, to <scratch>/review: open these instead of the full shots.
set -euo pipefail
cd "$(dirname "$0")"

out=$(mktemp -d)
mkdir "$out/review"
if ! make screenshots SCREENSHOTS_DIR="$out" > "$out/render.log" 2>&1; then
    tail -n 30 "$out/render.log"
    exit 1
fi

# A shot of a single colour is blank: the render went wrong.
blank=0
for new in "$out"/*.png; do
    if [ "$(magick identify -format %k "$new")" = 1 ]; then
        echo "BLANK    $(basename "$new")"
        blank=1
    fi
done

changed=0
for new in "$out"/*.png; do
    name=$(basename "$new")
    old=source/screenshots/$name
    if [ ! -f "$old" ]; then
        echo "new      $name"
        magick "$new" -resize 50% "$out/review/$name"
    elif ! magick compare -metric AE "$old" "$new" null: > /dev/null 2>&1; then
        echo "changed  $name"
        magick "$old" "$new" +append -resize 50% "$out/review/$name"
    else
        continue
    fi
    changed=$((changed + 1))
    if [ "${1:-}" = --update ]; then cp "$new" "$old"; fi
done
for old in source/screenshots/*.png; do
    [ -f "$out/$(basename "$old")" ] || echo "gone     $(basename "$old")"
done
echo "$changed of $(ls "$out"/*.png | wc -l) shots differ; before | after at half size in $out/review"
if [ "$blank" = 1 ]; then echo "blank shots found: the render failed" >&2; exit 1; fi
