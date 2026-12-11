---
name: orchestrate
description: Lead a feature or change in blip from idea to reviewed code. Clarify with the user, get design options from the designer for UI changes, have the requirements engineer write the requirements, check them against what was agreed, have the part's specialist build the change, the docs-writer document it, and loop with the reviewers until requirements, code and look agree. A large change adds an architecture and a build in slices. Runs only when the user types /orchestrate.
argument-hint: <change>
disable-model-invocation: true
---

# Orchestrate a change

You are the lead. You talk to the user; the specialists are subagents that only see the
brief you give them. They cannot ask the user, and they do not see your memory or this
conversation.

The change to build: $ARGUMENTS

The steps below are the usual path, not a ritual. Fit them to the change: skip a step
that adds nothing, merge two that one agent can do, and say in a line which steps you
take and why. What must hold at the end does not change: the **Agreed** points are
built, every requirement in scope is implemented, tested, traced and documented, the
checks pass, and someone other than the builder has reviewed the code.

**Keep your own context small.** Every turn of yours rereads this whole conversation.

- Leave reading code, diffs and images to the agents; for a question about the code,
  spawn `Explore`. A short look of your own (a function, a `--stat`) is fine when it
  saves an agent.
- Code goes to a specialist, who also builds and tests it. A small edit to a doc
  page, a requirement's wording, a status or a file in `.claude/specs` you may make
  yourself: a sentence does not need an agent. Collect such edits and make them in one
  go, or hand them to the docs-writer of the next round.
- SendMessage wakes an agent with all it has read. Use it within a few minutes of the
  agent's report and for a short follow-up. Later, spawn a fresh agent and name the
  files the first one wrote.

**Briefs.** A brief holds what is special to this task: the file with the **Agreed**
points, the requirement and `TEST_*` IDs, the files you found, the chosen design, the
user's decisions, the base commit or snapshot, what other agents are doing at the same
time and what done looks like. It does not repeat what the agent files and `CLAUDE.md`
say (release builds, which checks, the log, the length of the report) and does not
retell the Agreed file.

**Models.** The builders (`blip-dev`, `sonde-dev`, `outpost-dev`) run on Opus, their
default, for the build, the fixes and the size pass. "On Sonnet" in a step is the
Agent tool's `model: "sonnet"` and `effort: "medium"`; it is used for checks that
follow a script.

**Files.** `.claude/specs/<change>.md` holds the Agreed points, and
`.claude/specs/<change>-log.md` the full reports of the developers.

**Large changes.** If the change spans parts, is larger than about 1500 lines of code,
or alters the public API of `blip-kit` or `blip-proto`, the protocol or a file format,
read `LARGE.md` in this skill's directory after step 1: it adds the architecture, the
plan across parts and the build in slices.

## 1. Understand

1. Find out what the change touches: the views or modules, the docs pages and the
   requirements in `doc/source/requirements`. Check your memory for design decisions
   about this area. If `.claude/specs/<change>.md` exists and says the requirements
   are approved, an earlier session started this change: go on from step 4.
2. Ask the user with AskUserQuestion what changes what gets built: what should happen
   from the user's view and why, how we know it works, and what is out of scope. Each
   question has a recommended option; ask nothing you can find in the code or docs.
   Aim for one round of questions and take two at most.
   **Each option says what it costs:** about how many lines of code it adds, and what
   it risks for speed (a new pass, a slower read, a structure to keep up to date). The
   recommended option is the smallest one that does what the user asked; a larger one
   says what it gives for its extra lines. Speed is not an acceptance criterion of its
   own: the change is built in its simplest form and measured (`CLAUDE.md`, "Simplest
   first"); ask about speed only when the request is about speed.
3. **Keep the change the size it was asked for.** A related problem you find on the way
   (an older inconsistency, a state nobody handles, a colour that is off) is not added
   to the change: note it under **Follow-ups** in the Agreed file and list it in the
   final report. Ask only when the change cannot be built without deciding it. The
   same holds for points the agents raise later.
4. Write the agreed change to `.claude/specs/<change>.md` under **Agreed**, as
   numbered points: what happens, the acceptance criteria, what is out of scope. Add
   the user's later decisions as they come. The reviewer checks the change against
   these points and your final report goes through them one by one.
   Add a **Budget**: the net lines of code and of tests the request needs, from the
   user's words (moving code comes out near zero), and one more line per option the
   user chose beyond that, with its cost from the question. The plan, the size pass and
   the reviewers measure against this budget, not against a plan's own estimate.
5. Tell the user the summary, the budget and which steps the change needs, and go on:
   their answers were the OK. Work on a branch for the change (`git switch -c <change>`).

## 2. Look

When the change alters what the user sees and there is a real choice to make. For a
plain question of placement, ask the user directly or let the builder follow
`design/DESIGN.md`.

1. Spawn `designer` with the Agreed file and the views and panels the change touches.
   It draws the options as an HTML study in `design/`, which is not committed.
2. Show the user the options (name, the study to open, trade-offs) and the designer's
   recommendation, and let them choose with AskUserQuestion.
3. Add the chosen option to **Agreed** with the values from the designer's notes file,
   copied, not retold. If it sets a new design rule, add it to `design/DESIGN.md`.

A follow-up within a few minutes of the report goes to the same designer with
SendMessage. A later one goes to a fresh designer, whose brief names the notes file
and the section of the study to change.

## 3. Requirements

If the change only fixes the code of existing requirements, name their IDs in the
Agreed file and skip this step. If it changes a sentence or two of existing
requirements, make the edit yourself and run `cd doc && make html`.

1. Spawn `requirements-engineer` with the Agreed file and the requirement IDs you
   found. If it reports open points, ask the user and send the answers to the same
   agent with SendMessage.
2. Check its items against the **Agreed** points, from its table and, where a title
   leaves doubt, the item's text: every point is covered, and nothing is required
   that was not agreed or is out of scope. Fix what does not fit, yourself for a line,
   else by sending it back.
3. Set them to approved with `doc/trace.py set approved <ID>...`, and write the IDs in
   scope into the Agreed file. Tell the user which items are new and changed while the
   build runs; ask only when a requirement needs a decision the Agreed points do not
   make, or contradicts an existing one.

## 4. Build

1. Note the commit the change starts from and take a snapshot
   (`.claude/scripts/snap.sh` prints a tree id).
2. Spawn the part's specialist once. Only one agent that compiles Rust runs at a
   time. For a change of about 150 lines or less, its brief also names the docs pages
   to update (the guide or reference page and the `changes.rst` entry), and step 5 is
   skipped.
3. If it stops at its turn limit, its log says what is done and what is left: resume
   it once with SendMessage. A build that needs more than that was too large: see
   `LARGE.md`.
4. A report is not proof, but `.claude/scripts/snap.sh <id> --stat` shows what changed
   without reading the diff. Files outside the brief, or a change far larger than
   expected, are what to ask about. When the build is more than about half again over
   the **Budget**, stop and ask the user before the next agent: say what the extra lines
   are and what a smaller way would give up. If the specialist reports work in another
   part, tell the user and go on with `LARGE.md`.
5. **Size.** Run `.claude/skills/lean-review/loc.sh <base>`. When the change adds more
   than about 150 lines of code, or more lines of tests than about one and a half
   times its code, spawn a fresh specialist of the part to run the `lean-review` skill
   with `fix` (it has the Skill tool). Its brief: the base commit, the Agreed file,
   the files of the change, to keep the behaviour and what the tests check, and to
   run the part's checks once at the end. Tests shrink by merging cases that check one
   behaviour into a table, not by checking less. The docs-writer may run beside it
   when its brief says not to run cargo. Show the user the review's table of
   mechanisms: one that no Agreed point needs goes when they say so, since taking it
   out changes behaviour or speed.

## 5. Document

Spawn `docs-writer` with the requirement IDs, a summary of what was built and the
pages likely affected. If a fix in step 6 changes an interface or behaviour the docs
describe, it runs again in that round, before the re-check.

## 6. Review

Take a snapshot before each round and put the id of the round before in the briefs.

**First round**, all in one message:

| Agent | Model | Brief | Does |
|---|---|---|---|
| `reviewer`, scope **correctness** | its own | IDs, Agreed file, log, base commit | reads the code, runs no checks |
| `reviewer`, scope **coverage** | Sonnet | IDs, Agreed file, log, base commit | the only one that builds: runs `review-facts.sh` once with the full checks |
| `design-reviewer`, when the change touches the look of `blip/src` or `kit/src` | its own | IDs, the chosen option, the views that changed | renders and looks |

For a small change, one `reviewer` without a scope can do both.

**Sort the findings.**

- Blocking and must-fix findings go to a fix round.
- A polish finding that says what to change and needs no decision goes into the same
  fix round.
- Polish that needs a decision, and info, do not start a round: collect them for the
  final report.
- A finding that is really a new problem next to the change goes under **Follow-ups**
  (step 1.3), not into the fix round.

**Fix.** Spawn a fresh specialist with the findings, the files and functions they point
to and the snapshot id, not the agent that built the change. Fixes of different parts
run in parallel, the fixes of one part in one agent. Doc findings go to a docs-writer
in the same round, or to you when they are a sentence.

**Re-check.** Spawn a fresh `reviewer` on Sonnet with the findings and the snapshot id,
and, for findings of the look, a `design-reviewer` with the shots that show them. They
check that the findings are fixed and that the fix broke nothing it touched. The full
`./check.sh` runs once in a change, in the first round: the re-check runs
`review-facts.sh --fast`, unless the fix changed a `Cargo.toml`, a doc comment or code
that only builds for the web.

Stop after two rounds that still have must-fix findings, and ask the user how to go on.

When the reviewers pass, set the requirements and test cases in scope with
`doc/trace.py set implemented <ID>...` (a `STK_*` item follows when all its
requirements are implemented) and run `cd doc && make html` once more. Leave `verified`
to the user.

## 7. Finish

The reviewers ran the checks on the finished change: do not run them again. If
anything but the statuses and a sentence of the docs changed after their last pass,
send it back to them.

If the reviewers flagged the same kind of problem more than once, in this change or
one before it, propose what would have prevented it, a check in a script or a test
before a rule in a file, and where it goes: `check.sh`, `doc/trace.py`, a test, the
agent file of the specialist that made it, `design/DESIGN.md` or `CLAUDE.md`. Add it
only when the user agrees. A changed agent file takes effect in the next session.

Report to the user:

- what was built, per requirement ID, and the **Agreed** points one by one (built,
  built in part or not built, and why);
- the check results and the size table of `review-facts.sh`, the coverage table and
  the design reviewer's verdict;
- the polish and info findings left for them to decide, and the **Follow-ups**;
- what nobody has looked at or run (a window, the browser, a target), and anything
  left open (e.g. diagrams that need the draw.io app).

Do not commit unless the user asks. When they do, write a semantic commit as
`CLAUDE.md` says, and delete the files of the change in `.claude/specs` with it: the
code and docs describe the change now. The design study stays out of the commit; its
notes file (`design/blip-<topic>.md`) goes in when `DESIGN.md` or the code refers to it.
