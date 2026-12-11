#!/usr/bin/env bash
# Runs the snapshot suite of blip (blip/src/app/screenshots.rs) and lists the shots that
# differ from the references in source/screenshots.
#
#   shots.sh            list the shots that changed, are new or are gone
#   shots.sh --update   also make the changed and new ones the references and delete
#                       the gone ones
#
# For each changed shot it writes the reference and the new one side by side, at half
# size, and the diff of egui_kittest to <scratch>/review: open these instead of the full
# shots.
set -euo pipefail
cd "$(dirname "$0")/.."
shots=doc/source/screenshots

update=false
case "${1:-}" in
    "") ;;
    --update) update=true ;;
    *) echo "usage: $0 [--update]" >&2; exit 2 ;;
esac

out=$(mktemp -d)
mkdir "$out/review"
rm -f "$shots"/*.new.png "$shots"/*.diff.png "$shots"/*.old.png
# the line of check.sh, so that nothing compiles again; a failure without the report of
# the suite is one of the build or the render
# verifies REQ_LIB_QUERY_VIEWS_SAME
if ! TZ=UTC cargo test --quiet --release --workspace --all-targets --all-features \
        -- --ignored app::screenshots > "$out/render.log" 2>&1 &&
    ! grep -q 'failures, doc/shots.sh shows them' "$out/render.log"; then
    tail -n 30 "$out/render.log"
    exit 1
fi

# egui_kittest writes name.new.png for each shot that changed or is new
changed=0
for new in "$shots"/*.new.png; do
    [ -e "$new" ] || break
    base=${new%.new.png}
    name=$(basename "$base").png
    if [ -f "$base.png" ]; then
        echo "changed  $name"
        magick "$base.png" "$new" +append -resize 50% "$out/review/$name"
        if [ -f "$base.diff.png" ]; then cp "$base.diff.png" "$out/review"; fi
    else
        echo "new      $name"
        magick "$new" -resize 50% "$out/review/$name"
    fi
    changed=$((changed + 1))
done
gone=$(sed -n 's/^gone: //p' "$out/render.log")
for name in $gone; do echo "gone     $name"; done
blank=$(sed -n 's/^blank: //p' "$out/render.log")
for name in $blank; do echo "BLANK    $name"; done
echo "$changed shots differ; reference | new at half size in $out/review"
if [ -n "$blank" ]; then
    echo "blank shots found: the render failed" >&2
    exit 1
fi

if $update; then
    optipng=$(command -v optipng || true)
    for new in "$shots"/*.new.png; do
        [ -e "$new" ] || break
        mv "$new" "${new%.new.png}.png"
        if [ -n "$optipng" ]; then "$optipng" -quiet -o2 "${new%.new.png}.png"; fi
    done
    for name in $gone; do rm "$shots/$name"; done
fi
rm -f "$shots"/*.new.png "$shots"/*.diff.png "$shots"/*.old.png
