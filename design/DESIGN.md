# blip design

The look and the UI rules of blip, for anyone who designs or reviews its UI. The colour,
size, spacing and font values live in `kit/src/widgets/theme.rs`; this file says what
they are for and which choices were made on purpose. The studies of past choices are
not committed; their notes (`blip-<topic>.md`) are, and the studies named below are in
the history up to commit `bc3b3b3`. `blip-ideas.html` is the base of their style.

## Subject

blip shows what an embedded target does, live and in recordings: plots, states, tables,
XY plots, heatmaps, logs and actions. Its users are firmware developers who watch many
signals at once while they debug. The UI is a tool for reading data: the traces carry the
colour, everything else stays calm and out of the way. It should feel like Grafana or an
oscilloscope, not like a web app.

## Theme: Control Room

- Light and dark themes, both first-class. Every change is checked in both.
- The areas are told apart by their fills, not by lines. From low to high: the menu
  `band` at the top, the `canvas` in the centre, `panel` for the side panes and the
  bottom bar (one surface around the centre), `card` for the views. Each step is at
  least 1.12:1; panels, the band and the bottom bar have no edge. `text` and
  `text_weak` reach 4.5:1 on every surface and on `control`, `hover` and `selected` over canvas,
  panel and card; on a chosen entry of the band or of a popup, text is drawn in `text`.
  The band has no line under it; an entry of it is filled `hover` under the pointer and
  `pressed` while pressed, with no edge, as every control. The bottom bar is filled `panel` like the side panes,
  with no line to a pane or the centre; the track of its timeline stays `canvas`. Guarded
  by the shots `window` and `window-sensors` (band and bottom bar), `band-menu-hover`,
  `band-menu-pressed` and `band-menu-open` (the entries of the band).
- A text field's frame does not change under the pointer (egui fixes it before the field
  knows its state; the I-beam is the cue). In dark a text field is a darker inset, a
  number field a click fill.
- The views are cards (radius `CARD_RADIUS` 4, no edge but on the selected one) on the
  darker `canvas`, with `GAP` 8 between and around them, the top of the centre pane
  included: the same gap on all four sides. Plots have no frame of their
  own; property sections have no line between them. The shots `window` and
  `window-sensors` show the gap.
- Graphite: no hue in the chrome. The traces and the status colours carry the colour,
  so colour in a view means data. The states are greys on their own channels
  (`blip-highlight.html`, option A):
  - Controls you click are fills without a frame: buttons, combo boxes, number
    (drag) fields, the connections chip, the view picker, the segmented track, Record
    at rest and the checkboxes (a filled grey box with no edge, a little stronger under
    the pointer, the tick on that box, the same on canvas, card and panel and in both themes; shots
    `states-canvas`, `states-card`, `states-panel`; a checkbox in a popup is in no shot). Fields you type into, the text and
    search fields, keep their frame (`theme::field`) and their sunk fill on every
    surface, and no frame drawn for a button or a combo box leaks to them: a field is told
    from a button by its frame (shots `states-canvas`, `states-card`, `states-panel`).
    Error and warning marks
    (`view::mark`) and the selected view's card keep theirs too. The handle of a slider
    keeps its outline too: it is the one click control on a track of its own tone. Study
    `blip-control-outlines.html`, level L2.
  - The fills are layers: `control`, `hover`, `selected` and `pressed` are the text
    colour at a fixed opacity (light 6.5, 12, 20, 28 %; dark 7.5, 13, 17.5, 23.5 %), so
    a control shows on every surface.
  - Hover: the `hover` fill, no edge. On the band there is no hover of its own: hover
    is `hover` and an open menu is `selected`, with no edge (shot `band-menu-open`). The picker on the canvas takes
    `selected` under the pointer, in its list and its icon form, filled `card` at rest
    and without an edge (shots `layout-picker`, `layout-picker-icons`). No control shows a
    bare hover fill on `canvas`.
  - Chosen (the open tab, a toggled button, a chosen row, the selected view): the
    `selected` fill, a step stronger than `hover`, without an edge (`theme::selectable`,
    `HoverFrame::selected`), also under the pointer. Only the selected view's card is
    edged, its title bar filled. The open tab looks like a selected button, with no
    underline.
  - Pressed: the deeper `pressed` fill.
  - Keyboard focus: a 2 px ring in `text`, 1 px outside the control, painted by the
    theme on top of egui's look; at least 3:1 against `band`, `canvas`, `panel`, `card`
    and the three fills.
  - Drop targets: the outline in `text` (`theme::drop_stroke`, 1 px) with a fill of 15 %, no hatch.
  - Live while following is inverted like Record (`theme::invert_buttons`); the two are
    never inverted at once, as Record is inverted only while not recording.
- Lines that stay: the frames of text and search
  fields, the edges of popups, the edge of the selected view, the outline of a tab group
  that is not the root tile and whose open tab holds a group or is empty, the separators of menus and
  tooltips, the rows of tables, the grid of a plot, the thumb and ticks of the timeline
  ruler and the ring of the keyboard focus. The frames of buttons and other click
  controls, and the edge of the open tab, are not among them. Guarded by `states-canvas`,
  `states-card`, `states-panel`, `layout-picker`, `layout-picker-icons`,
  `layout-nested-tabs`, `layout-selected`, `layout-tab-group-in-tab` and `layout-drop`.
- `accent`, `accent_text` and `on_accent` stay in the tokens for an application's own
  UI; blip-kit and blip do not use them.
- New UI takes its colours from `ui.tokens()` and the helpers in
  `theme.rs`. No colour literals in views.

## Colour

- Traces use the IBM colour-blind-safe palette (`trace_color`), ordered so that
  neighbours differ most, a grey as the sixth, golden-ratio hues after that. Users do not
  pick trace colours.
- Log levels: `ok`, `warn`, `error`, `debug` as tinted pill badges (radius 4); level
  names in state bands take the same colours.
- State bands: a quiet tint (`tint`, 0.16 dark / 0.14 light) with a 2 pt top edge in the
  full colour; false bools are empty.
- Histograms use the same look for overlapping traces: a translucent wash
  (`theme::wash`, the trace colour at the `tint` opacity, so overlaps stay visible) under a
  1.5 pt outline in the full colour; all washes first, then all outlines, then markers.
  Mean and ±σ sit in a whisker strip above the bars (a row per trace: dot at the mean,
  whisker over ±σ), not as lines across the data.
- Distribution boxes use the bar look: a wash under a 1.5 pt outline, a heavier median
  line, the mean as the marker dot ringed in `card`, capped whiskers, outliers as small
  dots at 45 %. Box thickness is 40 % of the row, at most 24 pt. In Boxes, trace names
  label the rows on the category axis, with no lines or bands between rows; in Both, a
  10 pt box with a 1 pt outline sits in a 14 pt row of the marker strip.
- A choice of more than three long options is a combo box, not `segmented`.
- The time cursor has its own colour (`cursor_color`) and is drawn at 35 % opacity while
  it follows the end of the window.
- Keep it calm: the user found per-pixel bins and confetti-coloured log ticks in the
  timeline too noisy.
- A thumb cut by the zoomed timeline ends in a point on that side (corners 4 pt in, tip
  at the track edge), in its own fill and border; a window wholly outside is the 6 pt
  thumb pointing outward. No glyph, no new colour.

## Type

- Fira Sans Book 13 for text (Regular was too dense, Light too thin, 14 was rejected),
  with tabular digits frozen in, so changing numbers keep their place. Fira Code 12 for
  values. Small 11, heading 20. The same faces as the documentation.
- Sentence case. No all-caps labels. Panel and section titles too: "Traces, actions and
  logs", not "Traces & Actions".

## Spacing

- Gaps, margins and paddings come from the steps in `theme.rs`. No spacing literals in
  views or panels; a view names a role of its own (`STATS_GAP`) as one of the steps.
- The steps: `GAP_TIGHT` 2 (rows of a tooltip, small buttons), `GAP_SMALL` 4 (rows and
  parts that belong together), `GAP_MEDIUM` 6 (groups in a row, the sides of the text in
  fields, chips and menus), `GAP` 8 (cards, controls), `PADDING` 10 (the edge of a card or
  a panel to its content), `COLUMN_GAP` 12 (columns of a grid of values).
- Tab bars, title bars and the controls of the bottom bar are `BAR_HEIGHT` 28 high.
  Dialogs and toasts are `DIALOG_WIDTH` 320 wide.
- Trees indent by egui's `indent` (16), also the tree in a Table view. Grids of properties
  and of actions have `GAP_SMALL` between their rows.
- Text takes its size from the text styles (Body, Small, Monospace), not from a number.
- Sizes that belong to one drawing (a thumb, a marker, a hatch) stay constants of their
  file.

## Controls and layout

- Every control is `CONTROL_HEIGHT` 24 high, so buttons, fields, checkboxes and tree rows
  line up; text fields use `FIELD_MARGIN`. Controls have radius `CONTROL_RADIUS` 3.
- Choices use `theme::segmented`, panel titles `theme::section_header`, carets
  `theme::paint_caret`, icon buttons `theme::icon_button`, tables `theme::table`. Icons
  are Phosphor.
- Left panel: the traces tree of the selected view, with a search field. Checked traces
  of plots, XY plots and histograms fill their checkbox with the trace colour; a faint type icon
  follows the name. It shows what blip knows of a trace: its type icon once
  a sample arrived, a faint dashed circle when the target declared it but sent no sample
  yet, a warning in `warn` when a view checks it but it was neither received nor
  declared; the hover says which. A check on a folder is a wildcard for new traces, marked by a faint
  "+" after its name, and its hover tells the state. Views that show one trace
  (Heatmap) use radio buttons, not checkboxes. Without a selected view the tree is a
  plain list to browse: no checkboxes and no sentence about choosing, folders still open,
  and the scope is disabled and reads All. Expand all and Collapse all are in a
  horizontal ⋯ in the panel's title row.
- A filter of a list is a scope of its search: a word set into the left end of the
  field (All, Showable, Checked), quiet at All and in the chosen look when it narrows,
  with one X that clears the text and the scope. No icon-only filter toggles beside a
  field.
- A row the user changes under a filter stays in place until the pointer leaves the list.
- A panel shows at most one sentence at a time; counts go inside the control they
  concern ("+2 checked" in the search field), with the details on hover.
- Right panel: the properties of the selected view or group. Controls live there, not in
  the views; only the Logs view keeps its own search, filter and autoscroll.
- Bottom: the one time range of all views, with the timeline. Top: the menu bar with
  the connections chip.
- Views are added from the picker of the empty layout or of an empty tab, View › Add view
  or the ⋯ menu of a view or of a tab (Add right / Add below: the view types, then Empty
  group, a tab group with one empty tab), and arranged by dragging. There is no layout panel.
- There is no root tab group: the layout is nothing (the picker), a view, a split or a tab
  group, and the first view sits bare on the canvas. A tab holds a view or a group
  directly and shows its name. Its tabs are a `card` strip with no line under it. When
  the open tab holds a view, the tab group is one card: the strip is its rounded top and
  the view its body with its title bar; the card is the boundary. When the open tab
  holds a group or is empty, a tab group that is not the root tile is a frame with the
  strip as its header: a 1 px outline in `border_strong` (`border` does not show on the
  light canvas), rounded as the cards, around the strip and all the tab holds, the strip
  filling the top of the frame to the outline. What the tab
  holds lies on the canvas inside it, `GAP_SMALL` below the strip and from the outline on
  the left, right and bottom, so that it shows which views a tab holds. A nested tab group
  is a frame or card of its own in that frame, inset by `GAP_SMALL` at each level, and an
  empty tab shows the picker there. The tab group that is the root tile fills the pane,
  which bounds it, and draws no frame: its strip is a card of its own with all corners
  rounded, and what its open tab holds starts `GAP_SMALL` below the strip at the full
  width of the pane. The title bar of a view in a tab leaves out the name,
  which its tab shows; the icon, the legend and the ⋯ stay in place, and the view is
  renamed on its tab. Every tab bar has a + after its tabs, which adds an empty tab. The
  edge of the selected view (`text_faint`) goes around its card, for a view in a tab the
  card of its tab group, and that of a selected group or empty tab around what the tab
  holds, inside the frame; it is a step stronger than the outline, which stays quiet
  (shots `layout-tab-group-in-tab`, `layout-nested-tabs`, `layout-selected`). A drop on
  a tab row makes the dragged one a tab, on the middle
  of a view makes a tab group with a tab for each, on a side places it there, on the zone
  along the edge of a group splits the whole group; the zones, which one wins and the
  preview are those of egui_tiles. The preview is an outline (`drop_stroke`, 1 px) with a
  fill of 15 % on the zone, nothing around the group and no title at the pointer (shot
  `layout-drop`). A split left with one child is replaced by it, a split in a split of the
  same direction merges into it and loses its name. A tab emptied by a move or a
  delete goes; one from + stays until a view was in it. The picker shrinks where there
  is little room: buttons, then icons, then a menu button.
- The memory gauge is a chip like the connections chip: `control`, `hover` under the
  pointer, `selected` while its popup is open, `CONTROL_RADIUS`, 24 high. Inside, a bar 40
  wide and 4 high (radius 2), its track `hover` and its used part `text_weak`, then the
  text in Fira Code 12 in `text_weak` with tabular digits, so the chip keeps its width.
  The bar does not change colour near the limit or while data is dropped. Without room for
  the text the chip shows the bar only, 56 wide. Guarded by `memory-gauge`,
  `memory-gauge-hover`, `memory-gauge-empty`, `memory-gauge-dropped`,
  `memory-gauge-sizes` (open) and `memory-gauge-narrow`.
- A Heatmap grid writes the value in each cell, in a colour that reads on the cell, once
  the cells are at least 40 pt wide, and none below. Guarded by `view-heatmap-grid` (no
  values) and `view-heatmap-grid-large` (values).
- Plot legends sit in the view's title row (dot, name, value at the cursor, the shared
  unit once at the end). Stats are chips below the plot, coloured by their trace. A legend
  never hides traces: a corner legend is a picture, not a control. The title legend keeps
  whole entries while they fit, then drops the unit, then cuts a name, then ends in "…".
  Legend and tooltip show the same sample.
- One range control in every view, plot or not: "Fit to" (only while a trace declares its
  range), then Min and Max, empty to fit, with the fitted end as the faint hint. A zoomed
  axis shows its range as the hints, with a "Zoomed" row and a Fit button.
- Histogram legends are a dot and name per trace in the title row, no cursor value;
  without a title row, egui_plot's legend at the top right, as for plots. The axes use
  egui_plot's marks, as in plots, except the decades of a logarithmic counts axis. A
  histogram, upright or sideways, can be linked to a Plot (its only link between views):
  it takes the plot's traces, greyed in the tree, and its y range. A sideways one's
  value axis is on the left by default, like a plot, or on the right.
- Empty states are one short sentence that says what to do, in `text_weak` Body, with no
  icon or illustration. A view with nothing to show centres it in the card (`hint`), with
  centred lines that wrap at 320 px or the card width. When the axes or frame are still
  drawn (Plot, States, Histogram), the hint sits centred on the plot on a `card` patch so
  the grid does not cross it (`hint_over`). Panels and popups put it at the top left,
  under their header or search field (`panel_hint`). Hard line breaks are not used; the
  text wraps.
- Tooltips over the plot-like views (Plot, States, Heatmap, XY, Distribution) look alike
  and are built by one helper, modelled on the box tooltip: an egui popup frame at the
  pointer, never egui_plot's frameless label. On top a header: the time, the bin range or
  the element index in `text_weak`, or a trace's dot and name. Below it a grid of rows:
  on the left a trace's dot and name, or a label in `text_weak`; on the right the value,
  right aligned in a column as wide as its widest text, with its unit. Values that are
  missing or empty are `text_faint`. A rule may split groups of rows. The timeline's log
  list, table cells and the hints on controls keep their own look.
- What a target says about a trace (description, labels, expected range) shows where the
  trace is already named or its value written, and in the Traces section of Properties.
  No badge or icon marks a trace that has it.
- A label replaces its number; the colour follows the number. Labels is a number format,
  so the number stays one click away. An integer without a label is a plain number, not
  faint.
- A default taken from the target shows as the faint hint of the empty field it fills,
  never as a typed value; clearing the field goes back to it.
- Tooltips add the description of the one trace under the pointer only, as a footer
  below a rule, at most 3 lines.
- Status dots: green when fine, amber (`warn`) when connected with a problem, red when
  failed. Amber is only for problems.
- The Record button is inverted while connected and not recording, as the data is
  dropped: filled with the strong text colour, its label and dot in the background
  colour. Red while recording; plain and disabled while not connected.
- A field whose entry is wrong keeps it, outlined in the error colour (`view::mark`),
  with the reason on hover; the value in use is the last good one. A value that is limited
  or changed for the user is outlined in the warning colour, with what is in use on hover.
- Destructive actions ask or can be undone, never silently. What loses unsaved data asks
  "Discard the unsaved recording?" with Discard (error colour) and Cancel; Escape cancels.
  Deleting a view, tab or group, and Clear layout, take effect at once and offer Undo in a
  toast and in View › Undo delete. A connection or preset asks inline or in a dialog,
  where Enter confirms and Escape cancels.
- Toasts: info (neutral, expires), warning (expires) and error (stays until closed). A
  toast may have one action button, e.g. Undo.
- Escape goes to the innermost thing first: a field, then a menu, dialog or the connections
  list, and only then releases the time cursor. Keys such as R and Space do not fire while a
  field has the focus or a dialog is open.

## Words

Say "trace" for the values of one path, "recording" for saved data. Name things by what
the user does, in plain words. Buttons say what they do; an action keeps its name through
the flow.

## Rejected on purpose

User-set trace colours, display names or hiding; a separate layout panel; legends that
hide traces on a click; a blue accent for the states of the chrome (toggles, rows, tab underline,
focus); teal accent; gradients; a dashed hatch on drop targets; noisy, per-pixel
timelines; 14 px text.
