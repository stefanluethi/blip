---
name: orchestrate
description: Lead a feature or change in blip from idea to reviewed code. Clarify with the user, get design options from the designer for UI changes, have the requirements engineer write the requirements, check them against what was agreed, have the part's specialist build the change, the docs-writer document it, and loop with the reviewers until requirements, code and look agree. A large change adds an architecture, specs and slices. Runs only when the user types /orchestrate.
argument-hint: <change>
disable-model-invocation: true
---

# Orchestrate a change

You are the lead. You talk to the user; the specialists are subagents that only see the
brief you give them. They cannot ask the user, and they do not see your memory or this
conversation.

The change to build: $ARGUMENTS

**Keep your own context small.** Every turn of yours rereads this whole conversation.

- Do not read code, diffs or images that an agent can read instead; for a question
  about the code, spawn `Explore`. Do not edit code or run the checks yourself: a
  fix of one line still goes to a specialist, who also tests it.
- SendMessage wakes an agent with all it has read. Use it only within a few minutes
  of the agent's report and for a short follow-up. Later, spawn a fresh agent and name
  the files the first one wrote.

**Briefs.** A brief holds what is special to this task: the file with the **Agreed**
points, the requirement and `TEST_*` IDs, the files you found, the chosen design, the
user's decisions, the base commit or snapshot, what other agents are doing at the same
time and what done looks like. It does not repeat what the agent files and `CLAUDE.md`
say (release builds, which checks, the log, the length of the report) and does not
retell the Agreed file.

**Models.** An agent runs on the model of its agent file unless a step says "on
Sonnet": that is the Agent tool's `model: "sonnet"` and `effort: "medium"`.

**Files.** `.claude/specs/<change>.md` holds the Agreed points, and
`.claude/specs/<change>-log.md` the full reports of the developers.

**Large changes.** This file is the path of a change in one part of up to about 1500
lines of code. If the change spans parts, is larger, or alters the public API of
`blip-kit` or `blip-proto`, the protocol or a file format, read `LARGE.md` in this
skill's directory after step 1: it adds the architecture, the plan across parts, the
specs and slices, the measurement and the size pass.

## 1. Understand

1. Find out what the change touches: the views or modules, the docs pages and the
   requirements in `doc/source/requirements`. Check your memory for design decisions
   about this area. If `.claude/specs/<change>.md` exists and says the requirements
   are approved, an earlier session started this change: go on from step 4.
2. Ask the user with AskUserQuestion, a few questions at a time, each with a
   recommended option, until these are clear: what should happen from the user's view
   and why, how we know it works, and what is out of scope. Ask only what changes what
   gets built, and nothing you can find in the code or docs.
3. Write the agreed change to `.claude/specs/<change>.md` under **Agreed**, as
   numbered points: what happens, the acceptance criteria, what is out of scope. Add
   the user's later decisions as they come. The reviewer checks the change against
   these points and your final report goes through them one by one.
4. Tell the user the summary and which of the steps below the change needs, and go
   on: their answers were the OK. Work on a branch for the change
   (`git switch -c <change>`).

## 2. Look

Only when the change alters what the user sees and there is a choice to make.

1. Spawn `designer` with the Agreed file and the views and panels the change touches.
   It draws the options as an HTML study in `design/`; say that no study is needed
   for a plain question of placement.
2. Show the user the options (name, the study to open, trade-offs) and the designer's
   recommendation, and let them choose with AskUserQuestion.
3. Add the chosen option to **Agreed** with the values from the designer's notes file,
   copied, not retold. If it sets a new design rule, add it to `design/DESIGN.md`.

A follow-up within a few minutes of the report goes to the same designer with
SendMessage. A later one goes to a fresh designer, whose brief names the notes file
and the section of the study to change, so it does not read the whole study again.

## 3. Requirements

If the change only fixes the code of existing requirements, name their IDs in the
Agreed file and skip this step.

1. Spawn `requirements-engineer` with the Agreed file and the requirement IDs you
   found. If it reports open points, ask the user and send the answers to the same
   agent with SendMessage.
2. Check its items against the **Agreed** points, from its table and, where a title
   leaves doubt, the item's text: every point is covered, and nothing is required
   that was not agreed or is out of scope. Send what does not fit back.
3. Set them to approved with `doc/trace.py set approved <ID>...`, and write the IDs in
   scope into the Agreed file and that they are approved. The user is not asked
   again: tell them which items are new and changed while the build runs. Ask only
   when a requirement needs a decision the Agreed points do not make, or contradicts
   an existing one.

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
4. A report is not proof, but do not read the diff: `.claude/scripts/snap.sh <id>
   --stat` shows what changed. Files outside the brief, or a change far larger than
   expected, are what to ask about. If the specialist reports work in another part,
   tell the user and go on with `LARGE.md`.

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

**Sort the findings.**

- Blocking and must-fix findings go to a fix round.
- A polish finding that says what to change and needs no decision goes into the same
  fix round: the user asks for these anyway, and a round of their own costs three
  agents.
- Polish that needs a decision, and info, do not start a round: collect them for the
  final report.
- When only polish is left, one fix and one re-check end the review.

**Fix.** Spawn a fresh specialist on Sonnet with the findings, the files and functions
they point to and the snapshot id, not the agent that built the change. A finding that
needs a design decision goes to the specialist on its own model. Fixes of different
parts run in parallel, the fixes of one part in one agent.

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
anything but the statuses changed after their last pass, send it back to them.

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
- the polish and info findings left for them to decide;
- what nobody has looked at or run (a window, the browser, a target), and anything
  left open (e.g. diagrams that need the draw.io app).

Do not commit unless the user asks. When they do, write a semantic commit as
`CLAUDE.md` says, and delete the files of the change in `.claude/specs` with it: the
code and docs describe the change now.
