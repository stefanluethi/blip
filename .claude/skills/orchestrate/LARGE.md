# Orchestrate a large change

Read this when a change spans more than one part, is larger than about 1500 lines of
code, or alters the public API of `blip-kit` or `blip-proto`, the protocol or a file
format. It adds steps to the path of `SKILL.md`; the steps there stay as they are.
"On Sonnet" is the Agent tool's `model: "sonnet"` and `effort: "medium"`.

## A. Architecture (before the requirements, when the structure changes)

Do this when the change alters the public API of `blip-kit` or `blip-proto`, moves a
boundary between modules or layers, or changes the protocol or a file format. Skip it
when the change only fills in behind the interfaces that exist.

1. Spawn `architect` with the agreed summary, the modules it touches, what the user
   said about the direction, and the file to write:
   `.claude/specs/<change>-architecture.md`. If the user has chosen the direction
   already, say so: the options are then the ways to build it.
2. Show the user the options (name, the signatures, the consequences for speed, kept
   files and the other parts) and the architect's recommendation, and let them choose
   with AskUserQuestion. When the user's answer changes the proposal, spawn a fresh
   architect with the architecture file and the answer, and have it update the file.
   Do not wake the first one: it has read half the code base, and the talk with the
   user took longer than its cache lasts.
3. Add the chosen option to **Agreed**. It goes into the brief of the requirements
   engineer, who writes what an application or a user sees of it and updates the
   `ARCH_*` elements, and it is the start of the specs in C: they build the
   chosen structure and do not choose it again. If it sets a rule for the structure
   (what a layer may use), add it to `CLAUDE.md`.

## B. Plan the work (after the requirements)

Split the work by part and decide the order:

- A proto change goes first (`blip-dev`), then the outpost and sonde follow it.
- Parts that do not touch the same files may run in parallel: spawn them in one message.
  Two specialists never edit the same file at the same time.
- Only one agent that compiles Rust runs at a time. Two `blip-dev` agents in one
  checkout build each other's half-done edits and wait for each other's lock on
  `target`: in a run with seven at once, each cargo call took four times as long.
  A `blip-dev` may run beside `outpost-dev`, `sonde-dev` or a `docs-writer` that is
  told not to run cargo.
- The test pages in `doc/source/requirements/tests/` are shared: each developer only
  edits the `TEST_*` items of its own part.

- Build on a branch, in a worktree of its own when other sessions work on blip
  (`git worktree list`, `git status`). A change built in the main checkout while
  another lands on `main` ends in a merge that costs more than a slice. A new
  worktree starts with an empty `target`: with sccache (see `CLAUDE.md`) its first
  build takes the dependencies from the cache, without it that build takes many
  minutes, so warn the user when it is missing.

Tell the user the plan in a few lines (who does what, in which order) before you start.

## C. Spec (instead of one build)

The requirements say what to build, not how. A spec settles the how, so the code can be
written on Sonnet in small slices, and Opus spends its tokens once on the decisions
instead of on every line.

That pays only for a large change. Writing the spec of a change of three slices took
Opus as long, and as many tokens, as the three slices took to build. So:

- **One part, about 1500 lines of code or less** (three slices or fewer): no spec
  file and no slices. Spawn the part's specialist once on its default model to build
  it. The brief is the spec in short: the **Agreed** file, the requirement IDs and
  `TEST_*` items, the chosen design or architecture, the user's decisions, the files
  you found in step 1, what not to touch, the log file and the checks of the last
  slice in D. If it stops at its turn limit, resume it once with SendMessage;
  after that a fresh specialist goes on from the log. Then go on with Measure and
  Size below.
- **More than that, or more than one part:** the spec below.

1. For each part, spawn its specialist on its default model (Opus) to write the spec,
   not code, to `.claude/specs/<change>-<part>.md` and one file per slice (see
   below). Its brief: the requirement IDs, the
   chosen design option, the user's decisions, and the outline below. It reads the code
   it will change and may run commands to work out test values, but edits no other
   file.
2. Read the spec. Check that every requirement and `TEST_*` item in scope is in a slice,
   and that it decides rather than lists options. Ask the user only about decisions that
   change what they see or what loads from old files. Write an answer of a line or two
   into the spec yourself; for more, spawn a fresh specialist with the spec files and
   the answers.
3. Do not let such a question hold the build. Ask it, and when the answer is not there
   after a few minutes, start the slices it does not touch. If it only touches a later
   slice and has a recommended option, the spec keeps that option, marked as assumed;
   tell the user which slices are being built on it. An answer that differs goes to a
   fix of that slice. A question that changes the first slice, or what loads from old
   files, waits for the answer.

Keep the spec short: it decides and names, it does not hold the code. No function
bodies, only signatures and, where the logic is not plain, the steps in words. The
shared sections (Decisions, Files, Types and functions, Not to touch) go to
`.claude/specs/<change>-<part>.md`, about 300 lines at most. Each slice gets its own
file, `.claude/specs/<change>-<part>-slice-<n>.md`, with its part of Slices, Context
and Tests, about 100 lines. The author writes these files one at a time: one long
output takes minutes, the prompt cache runs out meanwhile, and all it has read is paid
for again.

The spec has these sections:

- **Decisions:** each choice the code needs that the requirements leave open (names,
  compatibility of saved files, the drawing approach, which existing code to reuse), with
  the choice and one line of why.
- **Files:** new and changed files and modules, and what each holds.
- **Types and functions:** new and changed signatures, with a line each on what they
  do; existing functions to reuse, named by file and function.
- **Slices:** in order, each one buildable and checked on its own, about 600 lines of
  code at most, and as few as that allows (a slice pays for the start of its agent,
  its builds and your turns around it): the requirement IDs, the files, the steps, and what done looks like.
  The workspace builds and its tests pass after every slice: a slice that changes a
  signature also changes its callers, or keeps the old one beside the new until the
  slice that removes it. Per slice, the checks its agent runs (the tests of the
  crates it touches); the last slice of a part runs the part's checks
  (`./check.sh --fast` for blip and proto).
- **Context:** per slice, what its agent reads before it starts: the sections of the docs
  (`internals.rst`, `sonde/README.md`, by heading) and the code (file and function or line
  range). A slice agent reads these instead of whole files, so keep the list short.
- **Tests:** per slice, the test names, the `TEST_*` item each fills, and the inputs
  and expected values worked out (by running the numbers), not guessed. Also the
  existing tests that change, each with the reason: the behaviour changed by a
  requirement, or only the signature it calls. No other test is changed or removed.
- **Budget:** per slice, the expected net lines of code and of tests, and what the
  slice removes. New code names what it reuses under Types and functions; a spec that
  adds a helper, a type or a view part without having searched the sibling modules for
  one is not finished (`.claude/skills/lean-review/RULES.md`).
- **Not to touch:** what stays as it is.

## D. Implement in slices

Spawn a fresh specialist per slice, in the spec's order, on Sonnet at medium effort (the
Agent tool's `model: "sonnet"` and `effort: "medium"`): the spec has made the decisions,
so the slice needs no deep reasoning. Slices of different parts that do not share files
may run in parallel, but never two that compile Rust (B). Each brief has:

- the shared spec file and the file of its slice; the slices before it are done. Do
  not copy the spec into the brief;
- the log file, `.claude/specs/<change>-log.md`: the agent appends its full report
  there and returns ten lines at most (built or not, the result of each check, where
  it left the spec, what is open);
- the checks to run, from the spec: a slice in the middle runs the tests it touched
  by name and the tests of the crate once at its end; the last slice of a part runs
  `./check.sh --fast` once (the builds for native and the web, rustfmt, clippy and
  the tests). No developer runs the full `./check.sh`: the API docs, the packaging
  and the Trunk build take minutes and run once, with the coverage reviewer;
- the requirement IDs it implements and the `TEST_*` items it must fill in;
- what other parts are changing at the same time.

A slice the spec leaves open, or one that failed twice on Sonnet, goes to the
specialist on its default model. If a specialist reports that the spec does not fit the
code, have the spec fixed before the next slice.

The developers stop after 80 turns (`maxTurns`) and return what they have. A slice that
hits the limit was too large: resume it once with SendMessage to finish it, and split the
slices that follow smaller. Do not lift the limit.

Read each report. If a specialist reports work needed in another part, add it to the
plan. A report is not proof, but do not read the diff yourself: take a snapshot (`.claude/scripts/snap.sh`) before the first slice, and after each slice look at `git diff --stat` against the
snapshot before it. Files outside the slice's list, or a slice far larger or smaller
than the spec says, are what to look into; the reviewers read the code.

## E. Measure and size (after the build, before the docs)

**Measure.** If the change touches a path that runs all the time (how the store takes
in samples, the queries of the widgets, the drawing of a plot), run the baseline
yourself before the first slice and after the last, on the same machine with nothing
else building, and keep both results for the reviewer and the report:

```bash
cargo test --release -p blip-kit --test baseline -- --ignored --nocapture
```

If the baseline itself has to change with an API, keep what it measures the same. A
result more than about 10 % worse goes to the specialist on its default model before
the review, with both numbers.

**Size.** After the last slice of a part, run
`.claude/skills/lean-review/loc.sh <commit the branch started from>` and compare with
the budget of the spec. When the part's change adds more than about 200 lines of code,
or is more than half again over its budget, spawn a fresh specialist of that part on
Sonnet at medium effort before the docs and the review, and have it run the
`lean-review` skill with `fix` (it has the Skill tool): smaller code is cheaper for
every agent that reads it later. Its brief: the base commit, the spec file with the
budget, the files of the change, to keep the behaviour and the tests' assertions, to
run the part's checks once at the end (`./check.sh --fast` for blip and proto), and to
report both `loc.sh`
tables and what it merged or removed. A verdict of **rethink** comes back to you: go to
the spec's author with it, not to another slice. Skip this for smaller changes; the
reviewer's Size check covers them. The `docs-writer` may run beside it when its
brief says not to run cargo.

## F. Before the review

- If `main` moved since the branch started (`git log --oneline HEAD..main`), bring it
  in first (rebase or merge, the part's specialist resolves conflicts), so the review
  sees what will land.
- The correctness reviewer also gets the budget of the spec and, if you measured, the
  two baseline results.
- If the way to the approved requirements was long (a design or an architecture to
  discuss), offer the user to build in a fresh session with `/orchestrate <change>`:
  the files in `.claude/specs` hold all the build needs, and a fresh lead does not
  reread the discussion on every turn of the build.
