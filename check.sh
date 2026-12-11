#!/usr/bin/env bash
# This scripts runs various CI-like checks in a convenient way.
# Everything builds in release mode only, so no debug build lands in target/debug.
#
#   ./check.sh          all checks
#   ./check.sh --fast   the builds, rustfmt, clippy and the tests; without the snapshot
#                       suite, the API documentation, the packaging and the Trunk build
set -eu

fast=false
case "${1:-}" in
    "") ;;
    --fast) fast=true ;;
    *) echo "usage: $0 [--fast]" >&2; exit 2 ;;
esac

# the snapshot suite renders with lavapipe, as the references are
if ! $fast && ! compgen -G '/usr/share/vulkan/icd.d/lvp_icd*.json' >/dev/null \
        && ! compgen -G '/etc/vulkan/icd.d/lvp_icd*.json' >/dev/null; then
    echo "error: the snapshot suite needs lavapipe, the software renderer of Vulkan:" \
        "install vulkan-swrast (Arch) or mesa-vulkan-drivers (Debian, Ubuntu)" >&2
    exit 1
fi

if ! command -v sccache >/dev/null 2>&1; then
    echo "note: sccache is not installed, so every checkout compiles the dependencies" \
        "again (cargo install sccache --locked)" >&2
fi

set -x

# first, as it takes a second and the builds take minutes
cargo fmt --all -- --check
# verifies REQ_LIB_CRATES, REQ_LIB_FEATURES, REQ_LIB_REFERENCE
cargo check --quiet --release --workspace --all-targets
# verifies REQ_LIB_PLATFORMS
cargo check --quiet --release --workspace --all-features --lib --target wasm32-unknown-unknown
# the features of the library: the store alone, natively and for the web, then with the
# widgets; the store needs no GUI crate
# verifies REQ_LIB_FEATURES, REQ_LIB_NO_GUI
cargo check --quiet --release -p blip-kit --no-default-features
# verifies REQ_LIB_FEATURES, REQ_LIB_PLATFORMS
cargo check --quiet --release -p blip-kit --no-default-features --target wasm32-unknown-unknown
cargo check --quiet --release -p blip-kit
# the example application built on the library, also for the web
# verifies REQ_LIB_EXAMPLE, REQ_LIB_PLATFORMS
cargo check --quiet --release -p blip-kit --example dashboard --target wasm32-unknown-unknown
# verifies REQ_LIB_NO_GUI
if cargo tree -p blip-kit --no-default-features -e normal | grep -E '\b(egui|eframe)'; then
    echo "blip-kit without features depends on a GUI crate" >&2
    exit 1
fi
# the MCP server, native only and without the widgets: no GUI crate, and no tokio or rmcp
# in a build without the feature
# verifies REQ_LIB_FEATURES, REQ_LIB_MCP
cargo check --quiet --release -p blip-kit --no-default-features --features mcp
# verifies REQ_LIB_MCP, REQ_LIB_NO_GUI
if cargo tree -p blip-kit --no-default-features --features mcp -e normal | grep -E '\b(egui|eframe)'; then
    echo "blip-kit with mcp depends on a GUI crate" >&2
    exit 1
fi
# verifies REQ_LIB_MCP
if cargo tree -p blip-kit --no-default-features -e normal | grep -E '\b(tokio|rmcp)\b'; then
    echo "blip-kit without mcp depends on tokio or rmcp" >&2
    exit 1
fi
# the MCP server binary: no GUI crate either
# verifies REQ_LIB_CRATES
if cargo tree -p blip-mcp -e normal | grep -E '\b(egui|eframe)'; then
    echo "blip-mcp depends on a GUI crate" >&2
    exit 1
fi
cargo clippy --quiet --release --workspace --all-targets --all-features --  -D warnings -W clippy::all
# verifies REQ_LIB_FEATURES, REQ_LIB_INGEST_NO_CHANGE, REQ_LIB_NO_CHANGE, REQ_LIB_WIDGETS
cargo test --quiet --release --workspace --all-targets --all-features
cargo test --quiet --release --workspace --doc
# the MCP server without the widgets
# verifies REQ_LIB_MCP
cargo test --quiet --release -p blip-kit --no-default-features --features mcp --lib mcp
if $fast; then
    exit 0
fi
# the snapshot suite, with the flags of the tests so that nothing compiles again;
# doc/shots.sh shows what differs
TZ=UTC cargo test --quiet --release --workspace --all-targets --all-features -- --ignored app::screenshots
# the API documentation of the crates, without broken links
RUSTDOCFLAGS="-D warnings" cargo doc --quiet --release --no-deps --workspace --all-features
# the library crates as they would be published, not built again: needs the index of
# crates.io
# verifies REQ_LIB_CRATES, REQ_LIB_PROTO_CRATE, REQ_LIB_PUBLISH
cargo package --quiet --allow-dirty --no-verify -p blip-proto -p blip-kit
(cd blip && trunk build --release)
