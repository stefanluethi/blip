#!/usr/bin/env bash
# This scripts runs various CI-like checks in a convenient way.
# Everything builds in release mode only, so no debug build lands in target/debug.
#
#   ./check.sh          all checks
#   ./check.sh --fast   the builds, rustfmt, clippy and the tests; without the API
#                       documentation, the packaging and the Trunk build
set -eu

fast=false
case "${1:-}" in
    "") ;;
    --fast) fast=true ;;
    *) echo "usage: $0 [--fast]" >&2; exit 2 ;;
esac

if ! command -v sccache >/dev/null 2>&1; then
    echo "note: sccache is not installed, so every checkout compiles the dependencies" \
        "again (cargo install sccache --locked)" >&2
fi

set -x

# first, as it takes a second and the builds take minutes
cargo fmt --all -- --check
cargo check --quiet --release --workspace --all-targets
cargo check --quiet --release --workspace --all-features --lib --target wasm32-unknown-unknown
# the features of the library: the store alone, natively and for the web, then with the
# widgets; the store needs no GUI crate
cargo check --quiet --release -p blip-kit --no-default-features
cargo check --quiet --release -p blip-kit --no-default-features --target wasm32-unknown-unknown
cargo check --quiet --release -p blip-kit
# the example application built on the library, also for the web
cargo check --quiet --release -p blip-kit --example dashboard --target wasm32-unknown-unknown
if cargo tree -p blip-kit --no-default-features -e normal | grep -E '\b(egui|eframe)'; then
    echo "blip-kit without features depends on a GUI crate" >&2
    exit 1
fi
# the MCP server, native only and without the widgets: no GUI crate, and no tokio or rmcp
# in a build without the feature
cargo check --quiet --release -p blip-kit --no-default-features --features mcp
if cargo tree -p blip-kit --no-default-features --features mcp -e normal | grep -E '\b(egui|eframe)'; then
    echo "blip-kit with mcp depends on a GUI crate" >&2
    exit 1
fi
if cargo tree -p blip-kit --no-default-features -e normal | grep -E '\b(tokio|rmcp)\b'; then
    echo "blip-kit without mcp depends on tokio or rmcp" >&2
    exit 1
fi
# the MCP server binary: no GUI crate either
if cargo tree -p blip-mcp -e normal | grep -E '\b(egui|eframe)'; then
    echo "blip-mcp depends on a GUI crate" >&2
    exit 1
fi
cargo clippy --quiet --release --workspace --all-targets --all-features --  -D warnings -W clippy::all
cargo test --quiet --release --workspace --all-targets --all-features
cargo test --quiet --release --workspace --doc
# the MCP server without the widgets
cargo test --quiet --release -p blip-kit --no-default-features --features mcp --lib mcp
if $fast; then
    exit 0
fi
# the API documentation of the crates, without broken links
RUSTDOCFLAGS="-D warnings" cargo doc --quiet --release --no-deps --workspace --all-features
# the library crates as they would be published, not built again: needs the index of
# crates.io
cargo package --quiet --allow-dirty --no-verify -p blip-proto -p blip-kit
(cd blip && trunk build --release)
