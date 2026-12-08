# Declared traces: notes of the study

Study: `design/blip-declared-traces.html`. Spec: `.claude/specs/declared-traces.md`.
A trace with metadata and no sample appears in the trace tree, checkable, and must be
marked "no samples yet" until its first sample. Precedent: an unannounced action and a
log path with no records are marked only in their hover (`trace_selection.rs`,
`RowKind::Action` ~846, `RowKind::Log` ~858). Recommended: **B with V1**.

## Common to all options

- The row is a `RowKind::Trace` row: checkbox, colour fill in a Plot when checked
  (`paint_colored_check`), wildcard picks include it. Not faded: the fade means "this view
  cannot show it" and a declared trace can be checked.
- Hover (`super::trace_hover`, `view/mod.rs` ~1084): line 1 the path, line 2 **"No
  samples yet"** in place of the type label, line 3 the description if any. Today a trace
  with `Samples::Empty` would show `type_label()` "null" and `type_icon` HASH: both must
  be replaced for a declared trace, not inherited.
- No type is guessed from the metadata (labels, unit and range fit arrays too).
- On the first sample the row becomes a normal row in place (type icon, caret for arrays).
- Empty texts (~1224): the tree is not empty when only metadata arrived, so "No traces,
  actions or logs received" is not shown; the other texts stay as they are.

## A, Hover only

- Type column empty (no `icon` passed to `with_icons`). Hover as above. No token.
- Narrow: best for names. Many declared: rows look like icon-less branches; weak mark.

## B, Dashed circle for the type (recommended)

- `with_icons(ui, Some(CIRCLE_DASHED), ...)` in place of `type_icon(trace.samples)`:
  `egui_phosphor::regular::CIRCLE_DASHED` (0.15 has it), colour `text_faint`, Body size,
  as the type icons (`with_icons`, `trace_selection.rs` ~395). The circle is part of
  the row's response, so it shows the hover.
- Name cut, narrow panel: same as a trace with a type icon.
- New DESIGN.md rule (Controls and layout, after the type icons): "A trace the target
  declared but has sent no sample of shows a dashed circle in the type column until its
  first sample; its hover says 'No samples yet' in place of the type."

## C, Said in the row

- In the type column the text "no samples yet", `RichText::small()`, `text_faint`
  (as the wildcard `+`). About 70 px; laid out before the name, which truncates.
- Many declared: the same words on most rows. Narrow (180): names cut to 3 letters.

## Views (V1 recommended)

- Plot: the entry in the title legend from the start, dot in its trace colour, name, no
  value (`title_legend`, `view/plotting.rs` ~313, `has_value()` false). Y axis takes the
  declared range by Fit to (REQ_META_FIT_PLOT), assumed to work from metadata alone.
- V1: nothing else; empty axes as a plot with nothing in its window today.
- V2: `theme::hint_over(ui, frame, "No samples yet")` when no checked trace has a sample.
- REQ_VIS_EMPTY covers only "no trace checked"; neither V needs a change to it. States:
  its row and an empty band; Table: value cell empty; Histogram/Distribution: their
  "No samples in the shown window" (`distribution.rs` `NO_SAMPLES`).

## Open questions

1. A, B or C for the row; V1 or V2 for the views.
2. Hover line 2: "No samples yet" or "Trace, no samples yet" (closer in form to
   "Action, not announced by any outpost")?
3. Which views offer a declared trace: assumed every view of numbers (Plot, States,
   Table, XY, Histogram, Distribution); Heatmap needs an array, so faded or radio-able?
4. A declared trace checked in a Plot that turns out to be an array: does the check
   stay on the whole array (today's rule) or move to the elements?
5. Should the hover of a declared trace add its unit and labels, which nothing else
   shows before data (Properties does, once checked)? Assumed no.
