# blip

[![ci](https://github.com/stefanluethi/blip/actions/workflows/ci.yml/badge.svg)](https://github.com/stefanluethi/blip/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/blip-kit.svg)](https://crates.io/crates/blip-kit)
[![docs.rs](https://img.shields.io/docsrs/blip-kit)](https://docs.rs/blip-kit)
[![PyPI](https://img.shields.io/pypi/v/blip-outpost.svg)](https://pypi.org/project/blip-outpost/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Lightweight web tracing tool for embedded systems.

blip shows live values as plots and log records as tables. It runs in the
browser (WASM) or as a native app, built with [egui](https://github.com/emilk/egui).
The outpost (`blip-outpost`), a small Python library, lets a script that talks to an embedded
target (or a simulator) send its data to blip over a WebSocket, using CBOR-encoded messages.
sonde, a C++ library, encodes those messages on the target or in unit tests.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="doc/source/screenshots/window-dark.png">
  <img alt="blip with plots of an acceleration and a motor speed, the states of the motor, a log, the tree of traces and the timeline" src="doc/source/screenshots/window.png">
</picture>

## Try it

Nothing to install: download the recording [`demo.blip`](blip/tests/data/demo.blip) and the
presets [`demo-presets.json`](blip/tests/data/demo-presets.json), open the web app at
<https://blip.embedded-systems.io/> and drop both files onto it. Import the *Demo* preset
and switch to it in the **Presets** menu.

To send data of your own, `pip install blip-outpost` and follow the
[quick start](https://blip.embedded-systems.io/docs/start/quickstart.html).

## Documentation

The documentation is at <https://blip.embedded-systems.io/docs/>:

- [How it fits together](https://blip.embedded-systems.io/docs/overview/index.html) — the parts, which setup you need, and the concepts they share
- [Quick start](https://blip.embedded-systems.io/docs/start/quickstart.html) — a simulated target in blip in a few minutes
- Guides for [blip](https://blip.embedded-systems.io/docs/blip/index.html),
  the [outpost](https://blip.embedded-systems.io/docs/outpost/index.html) and
  [sonde](https://blip.embedded-systems.io/docs/sonde/index.html)

The sources are in [`doc/source`](doc/source).

```
embedded target  <-- any link -->  your script + outpost (Python)  <-- WebSocket / CBOR -->  blip (Rust)
  └─ sonde (C++)  <-- TCP / UDP -->  blip-outpost tcp / udp
```

| Directory  | Contents |
|------------|----------|
| `blip/`    | GUI app (Rust, egui), web and native |
| `kit/`     | `blip-kit`, the library the app is built from: store, widgets, workbench and the MCP server |
| `proto/`   | `blip-proto`, the wire protocol types shared between blip and embedded targets |
| `mcp/`     | `blip-mcp`, a headless MCP server for agents: connect, record, invoke, wait, read small windows |
| `outpost/` | `blip-outpost`, the Python library your script uses to send to blip, and examples |
| `sonde/`   | Tracing library for targets and unit tests (C++17), see [`sonde/README.md`](sonde/README.md) |
| `doc/`     | Documentation (Sphinx): user guides, architecture, requirements; diagrams in draw.io |

## Prerequisites

- [Rust](https://rustup.rs) 1.95 or newer
- The WASM target and [Trunk](https://trunkrs.dev) for the web build:

  ```bash
  rustup target add wasm32-unknown-unknown
  cargo install --locked trunk
  ```

- [uv](https://docs.astral.sh/uv/) for the outpost and the documentation
- [Graphviz](https://graphviz.org) (`dot`) for building the documentation

## Build

### blip (native)

```bash
cargo build --release -p blip
```

The binary ends up in `target/release/blip`.

### blip (web)

```bash
cd blip
trunk build --release
```

The output goes to `blip/dist/`. Serve it with any static file server.

### outpost

```bash
cd outpost
uv sync
```

### Documentation

```bash
cd doc
make html     # output: doc/_build/html/index.html
```

See [`doc/README.md`](doc/README.md) for more options.

## Run

Start the outpost with the simulator example (no hardware needed). It serves
`ws://127.0.0.1:3000/ws/outpost`:

```bash
cd outpost
uv run python examples/simulator.py --port 3000
```

Then start blip, either in the browser:

```bash
cd blip
trunk serve   # open http://127.0.0.1:8080
```

or natively:

```bash
cargo run --release -p blip
```

To connect a target of your own, write a script that reads it and passes on what it
decodes, see the [outpost guide](https://blip.embedded-systems.io/docs/outpost/index.html):

```python
import blip_outpost as outpost

outpost.start()
while True:
    outpost.value("motor/speed_rpm", read_speed())
```

A target that speaks the blip protocol itself, e.g. with sonde, needs no script:

```bash
uv run blip-outpost tcp 127.0.0.1 9000
```

## Checks

`check.sh` runs the CI-style checks: `cargo check` for native and WASM,
`rustfmt`, `clippy`, the tests and a `trunk build`, all in release mode:

```bash
./check.sh
```

`./check.sh --fast` leaves out the API documentation, the packaging and the
`trunk build`. With [sccache](https://github.com/mozilla/sccache) installed, cargo
compiles the dependencies once for all checkouts (`.cargo/config.toml`); without it
the builds work as before.

## Contributing

Issues and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md) and the
[code of conduct](CODE_OF_CONDUCT.md). Report security problems privately, as
[SECURITY.md](SECURITY.md) describes. What changed in each release is in the
[release notes](https://blip.embedded-systems.io/docs/changes.html).

## License

MIT, see [LICENSE](LICENSE).
