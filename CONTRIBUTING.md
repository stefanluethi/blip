# Contributing to blip

Thank you for helping. Bug reports, ideas and pull requests are welcome.

## Before you start

- **A bug:** open an issue with the version, the platform and the steps that show
  it. A recording (`.blip`) or a presets file that shows it helps most.
- **A feature or a larger change:** open an issue first, so that we can agree on what
  it should do before you write the code.
- **A security problem:** do not open an issue, see [SECURITY.md](SECURITY.md).

## Build and test

How to build each part is in the [README](README.md) and the
[installation guide](https://blip.embedded-systems.io/docs/start/installation.html).
The checks, by part:

| Part | Check |
|------|-------|
| Rust (`blip`, `kit`, `proto`, `mcp`) | `./check.sh` (`./check.sh --fast` while you work) |
| outpost | `cd outpost && uv run pytest` |
| sonde | `cmake -S sonde -B sonde/build -DCMAKE_BUILD_TYPE=Release && cmake --build sonde/build && ctest --test-dir sonde/build` |
| docs | `cd doc && make html` (warnings are errors) |

Build the Rust workspace in release mode only (`--release` on every cargo command,
`trunk build --release`): a debug build fills `target/debug` with tens of GB.

## Conventions

- Update the documentation in `doc/source` with the code it describes: the guides,
  the reference, and the requirements and tests (sphinx-needs) a change touches.
- A user-visible change gets an entry in the release notes,
  [`doc/source/changes.rst`](doc/source/changes.rst), under the next version.
- Rust unit tests live in their own file, `src/x/foo/tests.rs`.
- Keep the change small: no options or helpers for later, and remove what it makes
  obsolete.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org):
  `<type>(<scope>): <subject>`, e.g. `fix(outpost): keep metadata for a slow blip`. The
  subject is short and imperative, a body says what changed and why.

[`CLAUDE.md`](CLAUDE.md) holds the same rules in more detail, for people and for
coding agents.

## Versions

blip follows [semantic versioning](https://semver.org) from 1.0.0. What counts as a
breaking change is listed at the top of the
[release notes](https://blip.embedded-systems.io/docs/changes.html).

## Licence

By contributing, you agree that your contribution is licensed under the
[MIT licence](LICENSE) of the project.
