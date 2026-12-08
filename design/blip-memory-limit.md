# Memory limit: notes of the study

Study: `design/blip-memory-limit.html`. Spec: `.claude/specs/memory-limit.md` (points 2, 5).
The status area today is the right end of the menu bar: `status_chip` in `blip/src/app.rs`
(~1240), placed right to left in `menu_ui` (~482). The View menu is `menu_ui` (~422) with
`zoom_menu_ui`, `panels_menu_ui`, `theme_menu_ui` (~1112-1169); app state is saved in
`save` (~1068). Recommended: **A**.

## Common to all options

- Text: used and limit in the limit's unit, used with one decimal: `0.6 / 2 GB`,
  `1.9 / 2 GB`; a limit under 1 GB in MB, integers: `312 / 512 MB`. Fira Code 12 (`.monospace()`),
  `text_weak`, as the rate `312 msg/s` in the chip. Tabular digits keep the width.
- Dropping: the oldest time kept, `HH:MM:SS` as the timeline ruler; with milliseconds in
  the hovers and the popup (`17:12:03.412`).
- Gauge bar: 40 x 4, radius 2; track `hover`, used part `text_weak`. No colour step near
  the limit and none while dropping: dropping is the limit at work, not a problem, so no
  `warn` (DESIGN.md: amber is only for problems).
- Sizes offered: 1, 2, 4, 8, 16 GB (A); 512 MB to 16 GB (B); 0.25 to 64 GB (C).
- Hover sentence while dropping: "Memory in use by the samples and logs, of a limit of
  2 GB. Data before 17:12:03.412 was dropped to stay within it."

## A, Gauge chip in the menu bar (recommended)

- A chip built as `status_chip`: `Frame` fill `control`, `hover` under the pointer,
  `selected` while its popup is open; `CONTROL_RADIUS`; margin `GAP` x
  `FIELD_MARGIN.top + 1`; 24 high. Content, `GAP_MEDIUM` apart: bar, `1.9 / 2 GB`, and
  while dropping "Since 17:12:03" (Body, `text_weak`). Sits left of the connections chip,
  `GAP_MEDIUM` between.
- Always shown, `0.0 / 2 GB` without data. Narrow band: text left out, bar kept (56 wide).
- Click: popup below, right aligned, 300 wide (`CONNECTIONS_WIDTH`). Rows: "1.9 GB of 2 GB in
  use" (Body); the bar full width, 6 high, radius 3; "Limit" (`text_weak`) +
  `theme::segmented` of the five sizes; one sentence as `panel_hint`: "When it is full,
  the oldest data goes from the views; a saved recording keeps it." or, while dropping,
  "Data before 17:12:03.412 was dropped from the views; a saved recording keeps it."
- A click on a size applies at once; a lower one trims at once.

## B, Beside the timeline

- The same chip as A, without "Since", as the last control of the bottom bar after the
  track (`kit/src/widgets/time.rs` controls, `time/timeline.rs` track).
- While dropping: at the left of the ruler (`ruler_height`, `paint_ruler` ~883)
  "Dropped before 17:12:03", Body `text_weak` on `panel`, ruler labels under it left out;
  a 2 px left edge on the track in `text_weak`. Not shown while the timeline is zoomed.
- View › Memory limit › radio items 512 MB, 1, 2, 4, 8, 16 GB (`ui.radio`, as
  `theme_menu_ui`); a click on the gauge opens the same list above it.

## C, In the connections chip

- `status_chip` gets, after the rate, `COLUMN_GAP`, `egui_phosphor::regular::MEMORY`
  (`text_weak`) and `1.2 / 2 GB`; while dropping "Since 17:12:03" in its place. Left out
  while not connected without data. Chip hover gets the memory sentence before
  "Click to show the connections".
- View menu, last group: "Memory limit" + `DragValue` in GB, 0.25..=64, drag step 0.25,
  suffix " GB", one decimal; applied on drag end or Enter.

## Open questions

1. A, B or C: a chip of its own, the bottom bar, or inside the connections chip?
2. Grey only, or `warn` while dropping? (Recommended grey: the drop is by design and the
   saved recording keeps everything.)
3. Wording of the sign: "Since 17:12:03", "Kept since 17:12:03" or "Oldest 17:12:03"?
4. A lower limit trims at once: is that fine without asking, as the recording keeps the
   data (assumed yes), or does it ask like other loss of shown data?
5. Fixed sizes or any value? And in the browser: wasm32 addresses at most 4 GB, so are
   8 and 16 GB hidden there (assumed), or is the limit capped by the platform?
6. An opened recording larger than the limit loads only its end: is the sign in the gauge
   enough, or also a warning toast on opening?
7. Is a rough estimate of memory (bytes of samples and logs as the store counts them) what
   the gauge shows, not the process memory? Assumed the store's own count.
