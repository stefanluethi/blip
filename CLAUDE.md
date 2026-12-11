# CLAUDE.md

blip is a lightweight web tracing tool for embedded systems. See `README.md` for the
overview and `doc/source` for the documentation: how the parts fit together, a
section per part (blip, outpost, sonde) with its guides and internals, the
reference and the requirements.

| Directory  | Contents |
|------------|----------|
| `blip/`    | GUI app (Rust, egui), web (WASM, Trunk) and native: `main.rs` and the `App` on `blip-kit` |
| `kit/`   | `blip-kit`, the library blip is built from: `store`, `widgets`, `workbench` and `mcp` as features (Rust) |
| `mcp/`     | `blip-mcp`, the headless MCP server (Rust), an application on `blip-kit` like `blip` |
| `proto/`   | `blip-proto`, the wire protocol types shared between blip and the bridge (Rust) |
| `outpost/` | `blip-outpost`, the Python library and examples (uv) |
| `sonde/`   | Tracing library for targets and unit tests (C++17, CMake) |
| `doc/`     | Documentation (Sphinx, sphinx-needs), diagrams in draw.io |

## Release builds only

Build, check, test and run in release mode only, never in debug. A debug build of
the workspace fills `target/debug` with tens of GB. This covers every cargo command
that compiles (`build`, `run`, `check`, `clippy`, `test`, `doc`) and Trunk:

```bash
cargo build --release -p blip
cargo run --release -p blip
cargo run --release -p blip-kit --example dashboard
cargo check --release --workspace --all-targets
cargo clippy --release --workspace --all-targets --all-features -- -D warnings -W clippy::all
cargo test --release --workspace --all-targets --all-features
cargo test --release --workspace --doc
(cd blip && trunk build --release)
(cd blip && trunk serve --release)
```

sonde builds with CMake in `Release`: the commands are in `sonde/CLAUDE.md`.

A hook (`.claude/hooks/release-only.py`, registered in `.claude/settings.json`) blocks
Bash commands that would build in debug. The project's `blip-lsp` plugin
(`.claude/marketplace`) runs rust-analyzer in release mode, and clangd on the compile
database that the sonde configure above writes to `sonde/build`.

cargo calls rustc through `.cargo/rustc-wrapper.sh`, which uses
[sccache](https://github.com/mozilla/sccache) when it is installed: the dependencies
are then compiled once for all checkouts and worktrees, and a new worktree does not
start with a build of many minutes. A hook says so at the start of a session when
sccache is not installed: pass that on to the user, then go on.

The release profile is incremental (`Cargo.toml`): after an edit, cargo recompiles the
changed parts of a workspace crate only. The web profile is not.

## Tools off by default

Each tool and skill in a session costs context on every turn, used or not. So
`.claude/settings.json` switches off what work on blip rarely needs: the built-in
browser, Chrome, artifacts, inline widgets, easel and scheduled tasks (`permissions.deny`),
the claude.ai connectors and plugins such as draw.io, the document skills and
`frontend-design` (`disableClaudeAiConnectors`), and hides skills that run only when
the user types them (`skillOverrides`). Design work with the `designer` or
`design-reviewer` is a case for turning the claude.ai plugins on, for
`frontend-design`.

When a task really needs one of them, say which and why, and ask the user. On their
yes, remove its line from `.claude/settings.json` in this worktree only and do not
commit that edit: settings reload during the session, and the other sessions keep
the default. A connector also needs `/reload-plugins` or a new session.

## While a change is in work

- Check and test the crate you edit, not the workspace, and name the test:
  `cargo check -q --release -p blip-kit --all-targets --message-format=short`,
  `cargo test -q --release -p blip-kit --lib <filter>`. Run `./check.sh --fast` once,
  when the change is complete.
- Keep the output short: `-q` on every cargo command, and for a long run write to a log
  and read its end: `log=$(mktemp); ./check.sh --fast > "$log" 2>&1; echo "exit=$?"; tail -n 40 "$log"`.
- Use the LSP tool (rust-analyzer) for the diagnostics of a file you edited and to find
  a definition or the references of an item, before `cargo check` and `grep`.
- Edit source files with the Edit tool, not with Python or `sed` in Bash: a scripted
  replacement that misses its place, or matches twice, loses an edit in silence. A
  script is for one mechanical change across many files; then assert that each
  replacement found its place.
- A hook (`.claude/hooks/rustfmt.py`) formats each Rust file you edit, also from a
  script or `sed` in Bash: do not run `cargo fmt` yourself.

## A change without /orchestrate

Most changes are made directly: a fix, a tweak of the UI, a behaviour that the
requirements already describe or that one sentence of the user settles. Start the
`orchestrate` skill yourself (Skill tool), with a line to the user that you do,
when there are choices for the user to make (a design, an API, a new concept), when
the change spans parts, or when it alters the public API of `blip-kit` or
`blip-proto`, the protocol or a file format. A direct change still
delivers all that one from `/orchestrate` does:

1. **Branch.** Before the first edit, look at `git branch --show-current` and
   `git status`. A change that does not belong to the work on the current branch
   starts from `main` on a branch of its own (`git switch -c <type>/<topic> main`), or
   on `main` when the user says so. Ask when the tree holds other uncommitted work.
2. **Requirements.** Change the `REQ_*` items the change touches, or add them in the
   style of `doc/source/requirements/authoring.rst`; set their status with
   `doc/trace.py set`. Each test names the REQs it checks in a `verifies` comment
   (see `authoring.rst`).
3. **Code and tests**, by the rules of this file and `kit/CLAUDE.md`.
4. **Docs.** The guide or reference page, and an entry in `changes.rst`.
5. **Screenshots**, when the UI changed: `doc/shots.sh`, look at each shot that differs,
   and `--update` when the list is what the change intends.
6. **Checks:** `./check.sh --fast` and `cd doc && make html`; the full `./check.sh`
   before a push.
7. **Review**, for new behaviour or more than about 100 lines of code: one `reviewer`
   with the scope **correctness**, the requirement IDs and the base commit, before
   you offer the commit.

## Checks

`./check.sh` runs the CI-style checks (all in release): cargo check for native and
WASM, the features of `blip-kit` and its example, rustfmt, clippy, the tests, the API
docs, the packaging of the library crates and a Trunk build. Run it before committing Rust
changes. `./check.sh --fast` stops after the tests: it leaves out the API docs, the
packaging and the Trunk build, and is the check to run when a change is complete.
The full run also runs the snapshot suite of the UI (`shots()` in
`blip/src/app/screenshots.rs`), which renders with lavapipe (`vulkan-swrast` on Arch,
`mesa-vulkan-drivers` on Debian); `--fast` leaves it out.

- outpost: `cd outpost && uv run pytest`
- docs: `cd doc && make html` (warnings are errors). It ends with `doc/trace.py`,
  which fails on an implemented requirement that no `verifies` comment names, one
  without stakeholder need or architecture element, and a stakeholder need that runs
  ahead of its requirements; `doc/trace-baseline.txt` holds the gaps known today.
- status of requirements: `doc/trace.py set <status> <ID>...`, not by hand
- screenshots in the docs: `doc/shots.sh` renders them into a scratch directory and
  lists the ones that differ from the committed ones; `--update` copies those
- a review: `.claude/scripts/review-facts.sh <base> [REQ_ID...]` runs the checks of
  the parts a change touches and prints the exit codes, the size, the tests touched,
  the traceability and the screenshots that differ

## Conventions

- Update the docs in `doc/source` (guides, architecture, requirements and tests) along
  with the code they describe.
- `kit/CLAUDE.md` has the layer rules of `blip-kit`.
- Rust unit tests live in their own file: `src/x/foo/tests.rs`, declared in `foo.rs` as
  `#[cfg(test)] mod tests;`, not inline, so reading code doesn't load its tests. Skip
  `tests.rs` files when searching or reading code you don't test.
- Commit messages are semantic ([Conventional Commits](https://www.conventionalcommits.org)):
  `<type>(<scope>): <subject>`, with the type one of `feat`, `fix`, `docs`, `refactor`,
  `perf`, `test`, `build`, `ci`, `chore`, and the scope the part (`blip`, `kit`, `mcp`,
  `proto`, `outpost`, `sonde`, `doc`), left out when the change spans several. The
  subject is short, imperative, lower case and in plain words; a body explains what
  changed and why. A breaking change has `!` after the scope and a `BREAKING CHANGE:`
  footer.

## Keep the code small

Every line is read again by each agent that works near it. Before you write, search for
what is already there; the full rules and the patterns are in
`.claude/skills/lean-review/RULES.md`.

- Build only what the requirement or the request asks for: no option, parameter or
  helper for later.
- Simplest first: write the plainest code that gives the right answers (a pass over the
  data, a sort, no cache, summary or index), then measure. Optimise only when the app
  is too slow overall, and only as far as it takes. "About 10 % slower" is a guideline
  for when to look, not a wall: a miss goes to the user with the numbers.
- One copy: before a new helper, widget part or test fixture, `grep` for it and look at
  the sibling modules. Extend the existing code with a parameter rather than write its
  sibling.
- No abstraction with one user (trait, wrapper, builder, generic), outside the
  library's documented extension points.
- Check data where it enters; inside, no checks or fallbacks for what cannot happen.
- A change removes what it makes obsolete, with its tests and docs. Nothing is kept
  beside the new way.
- Comments say why, not what. Doc comments on public items are a line or two.
- One test per behaviour; variants are rows of a table-driven test, shared set-up is a
  helper.
- Shorter is not the goal where it is harder to read: no golfing.

`.claude/skills/lean-review/loc.sh [ref]` counts the lines of code and of tests per part
with tokei, against a ref if given. `/lean-review` checks a change for size before it
is committed; `/slim [part]` shrinks existing code in checked batches.

## Working from a brief

For the specialist agents, which get their task from a lead:

- **The working tree is shared.** Do not run `git stash`, `git checkout`, `git reset`,
  `git restore`, `git clean` or `git worktree add`: other agents may be editing next
  to you. To compare with the state before, use `git diff` and `git show HEAD:<file>`.
- Stay inside the files your brief names. If you must touch other parts, report it
  instead.
- Read large files in parts: find the place with `grep -n`, then read that range. Put
  the reads and searches you can foresee into one turn: each turn rereads all you have
  read so far.
- Existing tests are the proof that a change broke nothing. Change or remove one only
  when the behaviour it checks changed by a requirement in your brief, or when the
  signature it calls changed; then keep what it checks. Never loosen a test to make it
  pass. List each test you changed or removed in your report, with the reason.
- If your brief names a plan in `.claude/specs`, build the slice it names as written.
  If the plan does not fit the code, stop and report where and why instead of choosing
  another way.
- If your brief names a log file, append your full report to it under a heading of
  your own and return ten short lines at most: done or not, the exit code of each
  check, what is open. Write to the log what is done and what is left as soon as the
  code builds, before the long checks: an agent that stops at its turn limit has
  reported nothing otherwise. The lead rereads your answer on every later turn; the
  reviewers read the log.

## Agents

`.claude/agents` holds the specialist agents: `designer`, `architect`, `requirements-engineer`,
`blip-dev`, `sonde-dev`, `outpost-dev`, `docs-writer`, `reviewer` and
`design-reviewer`. `/orchestrate <change>` (`.claude/skills/orchestrate`) leads a change
through them: clarify with the user, pick a design for UI changes, write the
requirements and check them against what was agreed, build, document, then review
until every requirement in scope is implemented, tested, traced and documented, and
the UI looks right. A large change (`LARGE.md` beside the skill) adds an architecture,
a plan and its build in slices.

`/release [version] [parts]` (`.claude/skills/release`) prepares a release of the crates,
the outpost and sonde: it agrees the versions, closes the release notes, runs the checks
and the packaging dry runs through the specialists and commits on a branch. Tagging,
pushing and publishing stay with the user.

`design/DESIGN.md` describes the look of blip and the UI rules; follow it for UI work.
