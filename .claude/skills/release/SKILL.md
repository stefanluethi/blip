---
name: release
description: Prepare a release of blip and its packages (the crates blip-proto and blip-kit, the app, blip-outpost, sonde). Finds what changed since the last release, agrees the parts and versions with the user, sets the versions, closes the release notes, runs the checks and the packaging dry runs of every part and commits the release on a branch. It does not tag, push or publish, and ends with the commands for the user. Runs only when the user types /release.
argument-hint: "[version] [parts] (default: finds what changed and asks)"
disable-model-invocation: true
---

# Prepare a release

You lead the preparation of a release. At its end a branch holds one release commit
that passed every check, and the user has the commands that make the release public.
A published version cannot be taken back (crates.io and PyPI refuse the same version
twice, a yank hides it only), so everything that can fail is found here, before.

What to release: $ARGUMENTS

You are the lead, as in `/orchestrate`: agents run the long checks and report in ten
lines, you read the reports and the ends of the logs.

## What is released

| Part | Goes to | Its version is in |
|------|---------|-------------------|
| `blip-proto`, `blip-kit` | crates.io, published by `.github/workflows/crates.yml` when the tag `v<version>` is pushed | `Cargo.toml`: `[workspace.package]` and the two `version` in `[workspace.dependencies]`; `Cargo.lock` follows |
| `blip` (app), `blip-mcp` | not published; the web app is deployed from `main` by `.github/workflows/pages.yml` | the workspace version, shown in the app |
| `blip-outpost` | PyPI, published by `.github/workflows/pypi.yml` when the tag `v<version>` (or `outpost-v<version>`) is pushed | `outpost/pyproject.toml`, `__version__` in `outpost/src/blip_outpost/__init__.py`; `outpost/uv.lock` follows |
| sonde | no registry: users take the tag (`add_subdirectory`, FetchContent) | `project(sonde VERSION …)` in `sonde/CMakeLists.txt` and `SONDE_VERSION` in `sonde/include/sonde/sonde.hpp` |
| docs | Pages, with the app | `release` in `doc/source/conf.py`, the heading in `doc/source/changes.rst`, versions in code samples |

The Rust workspace has one version: its crates are released together. The protocol
(`VERSION` in `proto/src/lib.rs`, `proto/blip.cddl`) and the format of the recording
files have versions of their own, which a release does not raise.

Tags: `v<version>` for blip. A part with another version gets `<part>-v<version>`
(`sonde-v0.3.0`).

## 0. Start

1. `git fetch`, then: the tree is clean, you are on `main`, and it equals
   `origin/main`. Otherwise stop and ask.
2. The CI of that commit is green (`gh run list --commit <sha>` when `gh` is installed,
   otherwise ask the user).
3. `command -v cargo-semver-checks cargo-audit gh`. For each tool that is missing, tell
   the user which check falls away and how to install it. Do not install it yourself.
4. Work on the branch `release-<version>`, created in step 2 once the version is known.

## 1. Parts and versions

1. The last release of each part is its newest tag (`git tag --list 'v*' '*-v*'
   --sort=-v:refname`). Without a tag it is the first release: every part is in.
2. Per part, what changed: `git log --oneline <tag>..HEAD -- <its directories>`. A part
   without changes is not released, except that the workspace crates go together.
3. Propose the version of each part by semantic versioning, as the introduction
   of `doc/source/changes.rst` defines it: a breaking change raises the
   major, a feature the minor, a fix the patch. Breaking is: a removed or
   changed public item of `blip-kit` or `blip-proto` (`cargo semver-checks -p <crate>`
   when a release is on crates.io to compare with), of the Python API or CLI of the
   outpost, of the headers or CMake options of sonde, and a change of the protocol or
   a file format that an older reader cannot read.
4. If the parts do not share a version, ask whether to align them or to name each
   part's version in the release notes.
5. Ask the user (AskUserQuestion) for the parts and their versions, with your proposal
   and its reason. Do not take silence for a yes.

## 2. Versions

Set the version of each released part in every place of the table. Then
`cargo update -w` for `Cargo.lock` and `(cd outpost && uv lock)`. Search for what is
left of the old version (`git grep -nF '<old>' -- ':!*.lock' ':!doc/source/changes.rst'`):
install lines, code samples in the READMEs and in `doc/source`, strings in tests. A
`"0.1"` in a `Cargo.toml` sample follows the minor.

Dependencies stay as they are: no `cargo update` or `uv lock --upgrade` of other
packages in a release.

## 3. Release notes

Spawn `docs-writer` with the versions, the last tags and this brief:

- the heading `<version> (not released yet)` of `changes.rst` becomes
  `<version> (<date, YYYY-MM-DD>)`;
- every change of `git log <tag>..HEAD` that a user of blip, of the library, of the
  outpost or of sonde notices has an entry under its part, and every breaking change
  of step 1 has a note under **Upgrading**;
- no entry describes what is not in the code (a requirement still `draft`);
- the READMEs of the packages (`kit/`, `proto/`, `outpost/`, `sonde/`) and
  `doc/source/start/installation.rst` say how to install this version from where it
  will be;
- `cd doc && make html` passes.

## 4. Checks

Spawn one agent per released part, at once, each with its list and the instruction to
write the output of long commands to a log, to change no file and to report in ten
lines: what passed, what failed with the end of the log, what it could not run.

**Rust** (`blip-dev`)

- `./check.sh`, all of it.
- `cargo package --list -p blip-proto` and `-p blip-kit`: the README and the licence
  text are in, and nothing that is not for users of the crate (`CLAUDE.md`, test data
  of megabytes).
- No publish dry run here: cargo builds it in the dev profile only. The job `dry-run`
  of `crates.yml` runs it, on `main` (step 0) and again before the tag (step 6).
- The minimum Rust version: `cargo +<rust-version> check -q --release -p blip-proto -p
  blip-kit --all-features` when that toolchain is installed (`rustup toolchain list`).
- `cargo audit` and `cargo semver-checks -p blip-proto -p blip-kit`, when installed and,
  for the second, when an earlier release exists.

**outpost** (`outpost-dev`), in `outpost/`

- `uv run pytest`.
- `rm -rf dist && uv build --no-sources`, then `uvx twine check dist/*`.
- The contents (`unzip -l dist/*.whl`, `tar -tzf dist/*.tar.gz`): the package with
  `py.typed`, the licence text, the README; no caches or local files.
- The wheel works outside the project:
  `uv run --isolated --no-project --with dist/*.whl blip-outpost --help`, and
  `python -c "import blip_outpost; print(blip_outpost.__version__)"` the same way
  prints the new version.

**sonde** (`sonde-dev`)

- The Release build and `ctest` of `sonde/CLAUDE.md`, from an empty build directory.
- The other builds of `.github/workflows/sonde.yml` that this machine can run: without
  exceptions and RTTI, and for Cortex-M when `arm-none-eabi-gcc` is installed.
- `SONDE_VERSION` equals the version of `project()`.

A failed check stops the release. A leftover of step 2 or 3 you fix, and the check
runs again. Anything else is a bug: report it to the user, who decides whether it is
fixed first (outside this skill, e.g. with `/orchestrate`) or the release waits. Never
loosen or skip a check to get through.

## 5. Commit

One commit on the branch with the versions, the lock files and the release notes. Its
subject is semantic, as `CLAUDE.md` says: `chore(release): <version>`.
Subject `Release <version>` (with the parts when they differ:
`Release blip 0.2.0 and sonde 0.3.0`), the body names the parts and their versions.
Do not push.

## 6. Hand over

Report to the user:

- the parts, their old and new versions and why each version was chosen;
- the checks that passed, and those that could not run, with the reason;
- what the agents found and what was done about it;
- the commands of the release, in this order, each in its own block. The tag comes
  before the uploads, because a tag can still be deleted and an upload cannot:

  1. merge the branch into `main` and push it; wait for the CI (the workflows `crates`
     and `pypi` with their package builds among it) and for Pages;
  2. `git tag -a v<version> -m "blip <version>"` on that commit (and the tags of the
     parts with another version);
  3. `git push origin <tags>`. The tag `v<version>` starts the job `publish` of
     `crates.yml`, which publishes `blip-proto`, then `blip-kit`, and that of
     `pypi.yml`, which publishes `blip-outpost` when the tag is its version. Watch
     them, and look at the pages on docs.rs once they are built;
  4. the release on GitHub for the tag, with the section of `changes.rst` as its text.

  A crate that is not on crates.io yet (`cargo info <crate>` finds nothing) cannot be
  published by the workflow. Its first release goes by hand, between 2 and 3:
  `cargo publish -p blip-proto -p blip-kit` from the tagged commit, with the user's
  own login, then the one-time setup at the top of `crates.yml`. The job finds the
  version on crates.io and publishes nothing. PyPI needs no first release by hand: a
  pending publisher (the setup at the top of `pypi.yml`) lets the workflow create the
  project.

You run none of these on your own. If the user tells you to run one, run that one, and
never type, read or store a token of crates.io or PyPI: the user logs in.

## 7. After the release

When the user says the release is out: check that the versions show on crates.io,
docs.rs and PyPI, then add the section of the next version to `changes.rst`
(`<next minor> (not released yet)`, unless the user names another) and commit it. The
versions in the manifests stay until the next release.

## Do not

- Tag, push, publish or create the GitHub release without the user's word for that
  command.
- Release from a tree with other changes, or from a commit whose CI is red.
- Put a feature, a fix or a dependency update into the release commit.
- Publish `blip` or `blip-mcp` (`publish = false`), or change which crates are public.
