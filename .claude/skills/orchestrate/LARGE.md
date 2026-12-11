# Orchestrate a large change

Read this when a change spans more than one part, is larger than about 1500 lines of
code, or alters the public API of `blip-kit` or `blip-proto`, the protocol or a file
format. It adds steps to the path of `SKILL.md`, and like those they fit the change:
take the ones it needs.

## A. Architecture (before the requirements, when the structure changes)

Do this when the change alters the public API of `blip-kit` or `blip-proto`, moves a
boundary between modules or layers, or changes the protocol or a file format. Skip it
when the change only fills in behind the interfaces that exist.

1. Spawn `architect` with the agreed summary, the modules it touches, what the user
   said about the direction, and the file to write:
   `.claude/specs/<change>-architecture.md`. If the user has chosen the direction
   already, say so: the options are then the ways to build it.
2. Show the user the options (name, the signatures, the lines each adds, the
   consequences for speed, kept files and the other parts) and the architect's
   recommendation, and let them choose
   with AskUserQuestion. When the user's answer changes the proposal, spawn a fresh
   architect with the architecture file and the answer, and have it update the file.
   Do not wake the first one: it has read half the code base, and the talk with the
   user took longer than its cache lasts.
3. Add the chosen option to **Agreed**. It goes into the brief of the requirements
   engineer, who writes what an application or a user sees of it and updates the
   `ARCH_*` elements, and it is the start of the plan in C: the slices build the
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

## C. Plan of the build (instead of one build)

The requirements say what to build, not how. When a part's change is larger than one
agent can build (about 1500 lines of code), or several parts depend on each other,
its specialist first writes a short plan, and fresh specialists build it in slices.
For anything smaller, spawn the part's specialist once to build it, with the Agreed
file, the requirement IDs and `TEST_*` items, the chosen design or architecture, the
files you found and what not to touch as its brief.

1. For each part that needs one, spawn its specialist to write the plan, not code, to
   `.claude/specs/<change>-<part>.md`. It reads the code it will change and edits no
   other file.
2. Read the plan. Check that every requirement and `TEST_*` item in scope is in a
   slice, that it decides rather than lists options, and that its slices add up to
   the **Budget** of the Agreed file. A plan more than about half again over it goes
   to the user before the build, with the slices that make the difference. Ask the user only about
   decisions that change what they see or what loads from old files; write the answer
   into the plan yourself.
3. Do not let such a question hold the build: start the slices it does not touch, and
   keep a recommended option, marked as assumed, for a later slice it touches. A
   question that changes the first slice, or what loads from old files, waits.

The plan decides and names; it holds no code. About 150 lines, written in two or three
parts (one long output takes minutes, and the prompt cache runs out meanwhile):

- **Decisions:** each choice the requirements leave open (names, compatibility of
  saved files, the drawing approach, which existing code to reuse), with one line of
  why.
- **Signatures:** new and changed public and cross-module signatures, a line each;
  existing functions to reuse, by file and function.
- **Slices:** in order, each buildable and checked on its own, about 600 lines of code
  at most and as few as that allows: the requirement and `TEST_*` IDs, the files, what
  done looks like, and the expected net lines of code and tests. The workspace builds
  and its tests pass after every slice: a slice that changes a signature also changes
  its callers.
- **Not to touch:** what stays as it is.

**The plain form first.** The slices build the simplest code that gives the right
answers: a pass over the rows, a sort, no cache, no summary kept beside the data, no
index. Speed work is not a slice of the plan; it comes after E, only when the plain
form is too slow.

## D. Implement in slices

Spawn a fresh specialist per slice, in the plan's order, on its default model. Slices
of different parts that do not share files may run in parallel, but never two that
compile Rust (B). Each brief has:

- the plan file and the slice to build; the slices before it are done. Do not copy the
  plan into the brief;
- the log file, `.claude/specs/<change>-log.md`;
- the requirement IDs it implements and the `TEST_*` items it must fill in;
- what other parts are changing at the same time.

A slice in the middle runs the tests of the crates it touched; the last slice of a
part runs the part's checks (`./check.sh --fast` for blip and proto). If a specialist
reports that the plan does not fit the code, have the plan fixed before the next
slice. A slice that hits the turn limit was too large: resume it once with
SendMessage, and split the slices that follow smaller.

After each slice, look at `.claude/scripts/snap.sh <id> --stat` against the snapshot
before it. Files outside the slice, or a slice far larger than the plan says, are what
to look into; the reviewers read the code. After the last slice, the size pass of
`SKILL.md` step 4 runs on the whole change, against the **Budget** of the Agreed file.

## E. Measure (after the build, before the docs)

If the change touches a path that runs all the time (how the store takes in samples,
the queries of the widgets, the drawing of a plot), run the baseline yourself before
the first slice and after the last, on the same machine with nothing else building,
and keep both results for the reviewer and the report:

```bash
cargo test --release -p blip-kit --test baseline -- --ignored --nocapture
```

If the baseline itself has to change with an API, keep what it measures the same.

About 10 % worse than before is a guideline for when to look, not a limit; a speed
in the Agreed points or a requirement is read the same way. A result over it:

1. Find which choice of the change costs it (a slower read, a new pass) and tell the
   user with both numbers and whether the app is too slow overall (a frame visibly
   late, ingest behind the data) or only one measure is worse. Ask whether to accept
   it, drop the choice that costs it, or build a fast path, with the lines the fast
   path adds. Accepting it is the default when the app stays fast enough.
2. A fast path is one agent with both numbers and the speed the user named in its
   brief. It builds the smallest one that gets there and stops: faster than that is not
   a goal and pays for no extra code.
3. After two agents that did not get there, stop and ask the user.

## F. Before the review

- If `main` moved since the branch started (`git log --oneline HEAD..main`), bring it
  in first (rebase or merge, the part's specialist resolves conflicts), so the review
  sees what will land.
- The correctness reviewer also gets, if you measured, the two baseline results.
- If the way to the approved requirements was long (a design or an architecture to
  discuss), offer the user to build in a fresh session with `/orchestrate <change>`:
  the files in `.claude/specs` hold all the build needs, and a fresh lead does not
  reread the discussion on every turn of the build.
