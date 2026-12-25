Release notes
=============

What changed in each release of blip, the outpost and sonde, and what to do
when upgrading. The newest release is at the top. Each release lists what is
new, what changed, what was removed, and under **Upgrading** what you have to
change, e.g. in scripts, schemas, layout or recording files.

blip follows `semantic versioning <https://semver.org>`_: a breaking change
raises the major version, a new feature the minor, a fix the patch. The Rust
crates share one version; the outpost and sonde have their own, and a release
says which parts it contains. Breaking is a removed or changed public item of
``blip-kit`` or ``blip-proto``, of the Python API or the command line of the
outpost, or of the headers or CMake options of sonde, and a change of the
protocol or of a file format that an older reader cannot read. egui types are
part of the API of ``blip-kit``, so a breaking release of egui raises its major
version too. Raising the minimum Rust version is not breaking, nor is a change
of the helpers of the feature ``test-util``, which may change in any release.

2.0.0 (not released yet)
------------------------

blip
   * An XY view plots a two-dimensional array of two columns (``[n×2]``) or
     two rows (``[2×n]``) at the cursor time as points of x and y, e.g. an
     outline or a set of positions in one sample. Hovering shows the point
     nearest the pointer with its x and y.
   * An axis of indices (the grid and the rows of a Heatmap, an array over its
     index in a Heatmap or an XY view) labels only the indices the array has. A
     grid of 8 columns in a wide card labelled columns 8 and 9 before.
   * The store has a memory limit: 4 GB natively and 2 GB in the browser. When
     it is reached, the oldest data goes from the views, by time and from all
     traces and logs, down to 90 % of the limit. A memory chip left of the
     connections chip shows the memory in use as a bar and ``0.6 / 2 GB``, adds
     *Kept since* once data was dropped, and opens a popup to choose 1 to 16 GB
     (1 to 4 GB in the browser). The limit is saved with the settings, not in
     presets. The recording keeps everything; opening a recording larger than
     the limit shows its newest part and warns once.
   * A trace a target declared with metadata shows in the tree before its first
     sample, with a dashed circle and the hover *No samples yet*, and can be
     checked into views. A checked trace that is neither received nor declared
     has a warning row (*Not received or declared*) to uncheck it.
   * The type icons of the tree follow the names of the traces instead of
     lining up at the right edge of the panel.
   * **Presets › New preset…** opens a dialog that asks what to start from,
     *Empty* or a preset to copy, and for the name. **Duplicate preset** is
     gone: choose the preset to copy in this dialog.
   * The web app published from main shows in the Help menu how far it is
     past the last release, e.g. ``1.0.0+35.f0bbe33``, instead of that
     release's version.
   * The buttons of the side panels and of the theme left the menu bar for the
     **View** menu: **Traces panel** and **Properties panel** hide or show the
     panels, **Light theme**, **Dark theme** and **System theme** choose the
     theme.
   * The layout uses the drag and drop of ``egui_tiles``. A tab holds a view or
     a group directly and shows its name; a tab no longer wraps a view in a
     group. A view in a tab leaves its name out of its title row and is renamed
     on its tab. A group of tabs with a view open is one card with its tab bar as
     the top; one that is not the whole layout and whose open tab holds a group
     or is empty has a thin frame around its tab bar and all that its open tab
     holds, so that one sees what a tab contains.
     A drop is outlined on the half or the middle of the view it lands on, or on
     the zone along the edge of a group, and filled lightly; the one whose
     center is nearest wins, and a drop onto an empty tab fills it. A row in a
     row merges and loses its name. The edge of a selected view in a tab goes
     around the card of its group of tabs. A view dropped at the side of another
     in a tab keeps its name on the tab.
   * The centre pane has the same gap of 8 on all four sides; the top one was 2.
   * A tab group is a frame, not a card: a canvas body with the tabs in a strip
     on top and a strong edge. Only views are cards; an empty tab shows its view
     types on the canvas.
   * One grey look for everything chosen: the selected view, the open tab, a
     toggled button and a chosen row take the ``selected`` fill with a faint edge;
     the open tab has no underline. Hover is a lighter fill, pressed a deeper one,
     the keyboard focus a ring in the text colour, and drop targets are drawn in
     the text colour. Nothing of the chrome is blue any more: the traces and the
     status colours carry the colour.
   * **Live** is inverted while it follows the newest data, as **Record** is while
     it could record.
   * The areas are told apart by their fill, not by lines. The menu band is
     darker than the centre and has no line under it; the side panes and the
     bottom bar are one lighter surface with no line to the centre. A view
     card has an edge only while it is selected, a tab row has no line under
     it, a plot has no frame and the sections of the properties have no lines
     between them. Menu entries on the band show hover with the grey of
     everything chosen. Group frames, fields, buttons and popups keep their edges.
   * Fewer outlines: what you click is a fill without a frame (buttons, combo
     boxes, number fields, the connections chip, the view picker, the segmented
     track, **Record** at rest and the checkboxes), and the chosen state has no
     edge, except the card of the selected view. Text and search fields keep
     their frame. The hover, chosen and pressed fills are the text colour at a
     fixed opacity, so they show on every surface. On the menu band, hover is
     the hover fill and an open menu the chosen fill; the picker on the canvas
     takes the chosen fill under the pointer.
   * The search of *Traces, actions and logs* has one **scope** button inside
     its left end (**All**, **Showable**, **Checked**) in place of the funnel
     and the **checked only** buttons, and one **X** that clears the text and
     the scope. The hidden checked traces are counted as *+N checked* inside
     the field. **Expand all** and **Collapse all** are in the **⋯** of the
     panel's title row. A row unchecked under **Checked** stays until the
     pointer leaves the tree. There are four sentences for an empty tree.
     Without a selected view the tree has no checkboxes and no hint. The scope
     is not saved: it is **All** at start, when a file is opened and when a
     connection opens.
   * On the web the state is saved when the page is left, by eframe, and every
     30 seconds, no longer each time the tab is hidden.
   * :kbd:`Ctrl+C` (:kbd:`⌘C`) copies the row under the pointer in tables and
     logs, tab separated as **Copy row**.
   * :kbd:`Enter` answers *Discard the unsaved recording?* with **Discard**.
   * The autoscroll button of a log view stays in place when clicked, and the
     menu button of the window length stays inside its field.
   * A Heatmap grid has square cells from the start; they were only square after
     a double click.
   * The box plots and the distribution select their exact quantiles from each
     bucket instead of sorting all samples in each frame, so a box plot of tens
     of millions of samples updates while data arrives. The count, extremes and
     the plot's fold of a long range read summaries of groups of samples.
   * The store keeps its columns in blocks of a fixed size and reuses the memory
     of the data it drops: with traces of floats the samples fill over 80 % of the
     memory limit, where a column that grew held room for its own copy.
   * A saved recording holds each message as blip received it, byte for byte:
     a target that still sends the old names ``Value`` and ``ValueMetadata``
     keeps them, and so do fields blip does not know. Numbers are no longer
     rewritten in their shortest form, so a file can be a little larger than
     before. Only data that enters typed and the latest ``Hello``, actions and
     metadata at the start of a recording that began late are written anew. The
     format is version 3 as before, and old files open as before.
   * Fixed: a message nested thousands deep, or an array whose nulls stand for
     millions of numbers, no longer ends blip; it is dropped with a warning.
   * Fixed: a Heatmap of an array with more elements, rows or columns than the
     graphics card takes in a picture, often 16384, says so. It crashed blip.
   * Fixed: a recording started after a connection with the time of day was
     closed keeps the data of a target that counts from its boot. All of it was
     dropped before.
   * Fixed: saving over a recording or presets file leaves the old file as it was
     when the save fails, e.g. on a full disk.
   * Fixed: a file with the presets that was cut off, e.g. by a power cut, is kept
     as ``app.ron.unread`` and blip says so. Before, it started with the default
     preset without a word and overwrote the file (native).
   * Fixed: two windows of blip, or two tabs of the browser, keep the presets of
     each other. Before, the one that saved last overwrote what the other had
     changed. Of a preset that both change, the last save stays.
   * Fixed: a path of thousands of levels no longer ends blip. The tree shows what
     is below the 127th level as one row.
   * Fixed for the web: what arrives after the first action was sent stays in
     order, and no longer takes up memory for good.
   * Fixed: opening a recording also asks before it drops what was recorded while
     the file was read.
   * Fixed: an action is sent only when you set it. One was sent on its own when a
     slider with steps was first shown with a value between them, and by
     :kbd:`Enter` in a field that was not edited. A number typed beside a slider is
     sent with :kbd:`Enter`, no longer with every key. A slider sends no value above
     its maximum, and ``nan`` is dropped, where it was sent as the maximum.
   * Fixed: a slider that is dragged goes back to the last value the target
     accepted when a later one is rejected or the action gets disabled.
   * Fixed: number fields show small numbers such as 0.0004 in full, and an action
     whose readback is NaN starts at its default.
   * Fixed: while a target is quiet, dragging a plot or the thumb of the timeline
     back moves the range, a click on one of the last log records shows it, and
     **Live** after a pause shows the whole gap since the newest data.
   * Fixed: holding the right edge of the live thumb no longer shortens the range
     down to 1 ms, and scrolling at the shortest part of the timeline or as the
     pointer leaves it no longer moves or zooms it.
   * Fixed: a click on **+** or on an item of a menu while the name or address of
     a connection is edited applies the edit first, and a refused edit stays open.
     The typed text was lost before.
   * Fixed: a notice or a warning no longer pushes out an error that is still open.
   * Fixed: a click on the title of another view while a name is typed keeps that
     name and renames the view clicked.
   * Fixed: undoing a delete no longer links a distribution again whose link was
     set to **None** since. A delete can no longer be undone once the views were
     resized, as that threw the new sizes away.
   * Fixed: an infinite value is a gap in Plot and XY views and is left out of the
     colour scale of a Heatmap. It put an XY view out of sight, and all cells of a
     Heatmap had one colour.
   * Fixed: a Plot with **Step**, or of a bool, holds the last value until a null;
     it ended at the last sample. A Plot of a constant of 1e17 and more, such as a
     time in nanoseconds, shows its line.
   * Fixed: the whiskers of a box (1.5×IQR) no longer end inside the box, and the
     tooltips of XY points and of a Distribution of one value write integers in
     full.
   * Fixed: a double click in a popup over a plot no longer resets its zoom.
   * Fixed: the elements of an array sent at a path with a bracket of its own, e.g.
     ``motor[0]``, show in the views with the unit and labels of the array, and an
     array that is dropped as the first value of a path no longer sets the shape of
     the trace, which dropped all later ones.
   * Fixed: checking a folder with the scope on **Checked** picks only the traces
     it shows, and checked actions and logs the targets do not know stay in the
     tree until the pointer leaves it.
   * Faster: a Heatmap zoomed in on a large array or paused, a Distribution of
     thousands of bins and records of many fields. The state is written only when
     it changed, not every 30 seconds (native).

blip-kit
   * New: the in-memory store has a memory limit, ``MemoryStore::DEFAULT_MEMORY_LIMIT``
     (4 GiB, 2 GiB on ``wasm32``). ``set_memory_limit``, ``memory_limit``,
     ``memory_used`` and ``dropped_before`` set and read it; the store drops its
     oldest data by time, across traces and logs, to 90 % of the limit, and drops
     later samples before that time silently. ``Store::memory()`` (default
     ``None``) tells ``Memory { used, limit, dropped_before }``;
     ``Opening::set_memory_limit`` applies the limit to a recording being opened.
     The recording keeps everything. New widget ``memory::gauge(ui, store,
     sizes)`` and ``theme::chip``. Not breaking. ``blip-mcp`` holds its data
     within the default limit.
   * ``all_traces`` and ``trace`` of the in-memory store also give a trace
     declared by metadata, of the kind ``TraceKind::Declared``; ``paths_version`` changes
     when a declaration is added or removed. The MCP ``list`` gives such a trace
     ``samples: 0`` and no ``kind``, and ``read_trace`` answers a trace without
     values with no samples instead of *No trace*.
   * ``theme::control``, ``hover``, ``selected`` and ``pressed`` are the text
     colour at a fixed opacity (translucent), and ``text_weak`` has new values.
   * Breaking: ``workbench::Drop`` is removed, and ``Side`` is no longer public,
     with the drop code of ``Layout`` (``drop_tile`` and its helpers): dragging is
     that of ``egui_tiles``. The preset format stays version 3.
   * Breaking: ``theme::field(visuals, text)`` and ``theme::wide_field(visuals,
     text)`` take the ``&Visuals`` and give the ``TextEdit`` the frame of the
     theme; a ``.margin`` called on it afterwards has no effect.
   * New token ``theme::band`` for the top bar, darker than ``canvas``;
     an application that paints its own top bar can fill it with it. The values
     of the tokens changed in both themes, and the plots have no frame of their
     own, so they show the fill of their card.
   * New tokens ``selected`` and ``pressed``, and the helpers
     ``theme::drop_stroke`` and ``theme::invert_buttons``. ``theme::install``
     paints a ring around the widget with the keyboard focus. The selection,
     hyperlink and pressed colours of the visuals are grey; ``accent``,
     ``accent_text`` and ``on_accent`` stay, for an application's own UI, and the
     widgets and the workbench no longer use them.
   * Breaking: ``trace_selection::search_ui(ui, search, scope, view)`` takes a
     ``&mut Scope`` (new: ``All``, ``Showable``, ``Checked``) and the name of
     the selected view and draws the scope button and the X inside the field;
     ``TreeFilter`` has ``search`` and ``scope`` in place of ``compatible_only``
     and ``checked_only``; new ``trace_selection::folders_menu(ui)`` is the
     **⋯** menu with **Expand all** and **Collapse all** for a panel's title
     row.
   * Breaking: built on egui and eframe 0.38 (from 0.36), egui_plot 0.39,
     egui_tiles 0.19 and tungstenite 0.30.
   * Breaking: ``theme::TableLines`` is gone. ``theme::install`` sets the
     ``TableStyle`` of egui's visuals instead, and egui_extras draws the lines
     below the header and between the rows of every table, with no stripes and
     the borders of resizable columns shown only while hovered or dragged. The
     resize lines between the tiles of the workbench fade in on hover, as the
     edges of the panels do.
   * The inputs of the properties and of the action views are named by the label
     beside them for screen readers, and the fields that rename a view, a tab, a
     connection or a preset have a name too. ``theme::focused_edit(ui, field,
     name)`` takes that name.
   * Breaking: ``presets::Action::New { name, from }`` adds a preset named
     ``name``, a copy of the preset at index ``from`` or an empty one, and
     ``Presets::add_new(name, from)`` does so; ``Action::Duplicate`` and
     ``Presets::duplicate`` are gone.
   * Breaking: the ``Store`` trait of ``blip-kit`` reads samples with five
     reads: ``at(path, time, pick)`` (the sample at or before, at or after, or
     closest to a time), ``raw(path, range, limit)`` (the samples with a limit and
     the time to go on from), ``runs(path, range, min_width, limit)``,
     ``m4(path, range, every)`` (every bucket of the range with the first, lowest,
     highest and last sample, each with its time, and the counts and gaps) and
     ``scan(path, range, visit)`` (the numbers of a range in parts, a null as
     NaN). ``Every::{All, Step, Count}``, ``Pick`` and the answers ``M4``,
     ``Rows``, ``Runs``, ``Run``, ``Sample`` and ``Datum`` are the parts, all
     owned but the parts of a ``scan``. A store computes no other aggregate: the
     views, the triggers and the MCP tools compute the mean, RMS and standard
     deviation (by count or by time), the exact quantiles (type 7), the
     histogram, the join of two traces and the search for a match from the five
     reads with maths that is private to the crate. A view, a trigger or an MCP
     tool takes what fits of a wrong answer of a store (lists of other lengths,
     times out of order) and does not panic.
   * Breaking: ``Store::series`` and ``store::Window`` are gone, with ``Series``
     (its ``thin``, ``slice``, ``extent``, ``index_at``, ``closest_index`` and
     ``within``): read samples with ``at(path, t, Pick::AtOrBefore)`` in place of
     ``index_at`` and with ``raw(path, range, limit)`` for samples as they are.
   * Breaking: ``Store::trace(path)`` and ``Store::all_traces`` give a ``Trace``
     descriptor (``path``, ``fields_start``, ``kind: TraceKind``, ``samples``,
     ``range``) and no longer the timestamps and samples. ``store::traces::Trace``
     is gone for it, ``Samples::type_label`` is ``TraceKind::label``, a declared
     trace is ``TraceKind::Declared`` and no ``Samples::Empty(0)``.
     ``ViewInfo::selectable``, ``shows_apart`` and ``TableCell::trace`` take it.
   * Breaking: ``Store::readback`` returns ``Option<(Trace, Sample)>`` and
     ``TableCell::sample`` is an ``Option<Sample>``, the sample current at the
     shown time, in place of an index. ``Samples::format`` is ``Datum::format``.
   * Breaking: ``Store::logs_in`` is ``Store::logs`` and takes
     ``Option<(u64, u64)>``, a range in nanoseconds or all with ``None``, in
     place of a ``Window``, and gives ``&Logs`` without a ``Loaded``.
   * Breaking: ``store::traces::{Samples, Strings, Elements}``, the borrowing
     trace and ``Traces::{iter, get, tables, series}`` are no longer public, nor
     ``store::numbers::{Numbers, Extent, BLOCK}``. ``store::triggers::State``
     derives ``PartialEq``. ``Bins`` and ``Counts`` (formerly of
     ``widgets::view::distribution``) are private to the crate.
   * The in-memory store keeps its columns in blocks of 4 KiB, with a summary (lowest,
     highest, gaps) of each group of 256 samples, so that no column is copied as
     it grows and the count, extremes and the fold of a long range cost the groups
     it covers. Mean, RMS, standard deviation, quantiles and the searches read the
     rows. A plot frame may take up to three times as long as before the blocks. Not
     breaking; ``memory_used`` counts the whole blocks.
   * New: the MCP tool ``read_trace`` takes ``every_s`` (buckets of that many seconds at whole
     steps since the origin) or ``buckets`` (that many of equal length),
     ``aggregates`` (``count``, ``first``, ``last``, ``min``, ``max``, ``mean``,
     ``rms``, ``stddev``, and ``mean_time``, ``rms_time``, ``stddev_time``
     weighted by time), ``quantiles`` (answered as ``p50``, ``p99``) and ``fill``
     (``none``, ``null``, ``previous``), and answers with ``buckets``. More than
     1000 buckets is refused with the smallest step that fits. Without these
     arguments it answers as before; the points of a range are the samples when
     they fit, else the first, lowest, highest and last sample of buckets of
     time.
   * Breaking: ``Ingest::tidy`` is gone; a store needs no work between inputs.
   * Breaking: the MCP tool ``write_layout`` is removed. An
     agent hands over a recording with ``record``, and the views are arranged in
     blip.
   * Breaking: ``workbench::presets::Storage`` is gone. ``Presets::load`` takes a
     closure that gives the string kept for a key, e.g.
     ``Presets::load(|key| storage.get_string(key))``. ``Presets::save`` takes one
     too, to keep what another window kept since, and returns the strings to keep,
     each with its key. The kept keys and strings are as before.
   * Breaking: ``Connections::open_names`` is gone; ``Session::open_sources``
     gives the names of the open sources of the session.
   * The plot curve keeps first, lowest, highest and last value of points of one
     time, and drops a point only when its time and value equal the one before.
   * Fixed: ``Trigger::check`` finds what arrives at the newest time it already
     looked at. The MCP tool ``wait`` always ran into its timeout for the records
     of a target that logs without timestamps.
   * Fixed: a ``Session`` gives its store ``Input::Clock(None)`` when the last open
     source of a name ends.
   * Fixed: the MCP tools: ``invoke`` is not answered with the outcome of a later
     call of the same action, but with an error that its own is not known;
     ``wait`` refuses a whole array at once and names an element to use;
     ``connect`` is answered at once when its connection is closed before it
     opened; following ``next_from`` of ``read_trace`` repeats no changes that
     share a time, nor stays at them for ever; ``open_recording`` keeps the memory
     limit the application set; ``record`` leaves the old file as it was when
     saving over it fails.
   * ``Store::runs`` leaves out a value from before the range that changes at its
     first time.

outpost
   * The simulator example stamps its vibration blocks by the clock again after
     it fell behind, e.g. after a suspend. Before, they stayed hours in the past,
     and the timeline stretched over those hours with the bars too thin to see.
   * Fixed: Ctrl+C in ``wait()`` on Python 3.10 to 3.12 finishes the recording,
     which was cut off without its last second or empty.
   * Fixed: a script that sends without a pause no longer keeps blip from getting
     data, connecting and invoking actions, nor makes blip fall behind while it
     records. Recording costs much less time per message, and the files are up to
     about 10 % larger.
   * Fixed: when the disk is full, the recording ends with an error in the log and
     blip still gets the messages. Before, blip got nothing more and the outpost
     could not be stopped.
   * Fixed: a recording is flushed every second also when no message follows.
   * Fixed: metadata, actions and the results of actions are never dropped for a
     slow blip, nor when there are more of them than ``max_queued``.
   * Fixed: an async action that ends cancelled is rejected with *cancelled*, where
     it was not answered, and overlapping invocations work after ``stop`` and
     ``start``.
   * Fixed: a change of an action or of metadata made in the event loop no longer
     loses against an older one of another thread.
   * Fixed: a dataclass that refers to itself sends the units of its own fields
     once, not a thousand messages. Give the traces of the levels below their unit
     with ``unit``.
   * Fixed: ``blip-outpost replay`` sends every message, where it dropped some when
     more than 10 000 were due at once and stopped for good after a log record with
     timestamp 0. It replays a damaged recording up to the damage, and reports an
     empty file or a ``--speed`` of 0 or less as an error.
   * Fixed: an action for a target of ``blip-outpost udp --listen`` reaches the
     target. It closed the socket, and no more data arrived.
   * Fixed: ``blip-outpost tcp`` connects again to a target that lost its power or
     its network, after about 10 seconds without an answer, and with ``--listen``
     actions go on working when a target connects again before its old connection
     ended.
   * Fixed: a damaged message of a target no longer takes the messages around it
     with it, and a TCP stream that lost bytes goes on with the next message. Large
     messages over TCP, e.g. images, are passed on many times faster.
   * Fixed: a ``Samples`` block or a protobuf series that spans more than a second,
     or a protobuf message without a timestamp, is not taken for a restart of the
     target, which moved all later data into the future. A target in a crash loop
     that sends only one protobuf series a run is noticed.
   * Fixed for protobuf: the unit of a map of values shows for each key, a nested
     message type works for ``--uplink`` and ``--downlink``, the single values of a
     series without samples are sent, a field named in the ``path`` of another is
     no trace of its own, and timestamps in µs since the epoch are exact.
   * cbor2 5.8.0 and 6.0.0 are excluded, as messages were lost with the one and
     actions rejected with the other, and the log says when a blip disconnects.

sonde
   * Fixed: a ``FileSink`` ends its recording at a failed write, e.g. on a full
     disk, and reports later messages as ``SinkError``. Before, they were written
     behind half a message, where nothing could read them.
   * Fixed: ``SONDE_LOGF_MAX`` and ``SONDE_PATH_MAX`` set as plain CMake variables
     take effect at the first configure, not only at the second.
   * Fixed: a ``volatile bool`` in a record or an array is sent as a bool, not as 1
     or 0.

documentation
   * The box of each requirement lists the tests that verify it. A test names
     its requirements in a ``verifies`` comment; the ``TEST_*`` items and the
     Test Cases pages are gone.
   * Ten requirements that only describe a look moved to ``design/DESIGN.md``,
     each with the screenshots that guard it: the menu band, the bottom bar, the
     open menu of the band, the view picker, the frames and fills of fields and
     checkboxes, the lines that stay, the gap of the centre pane, the values in
     the cells of a Heatmap grid and the look of the memory gauge.

Upgrading
   A tool that reads the recordings blip saves finds the messages as the target
   sent them, with the old names and the number forms of the sender, where blip
   of before wrote the new names and the shortest numbers. Accept both.

   An application on ``blip-kit`` that implements ``Store`` replaces ``series``
   with the five reads ``at``, ``raw``, ``runs``, ``m4`` and ``scan``, and
   ``logs_in`` with ``logs`` that takes an ``Option<(u64, u64)>``, and gives
   ``trace`` and ``all_traces`` as the ``Trace`` descriptor; see
   :doc:`/library/stores`. It computes no aggregate: it has no ``query`` and no
   code for means, quantiles, histograms, joins or matches, and no ``Loaded``
   (``Store::pending`` tells that it loads). A view of its own that called
   ``series(path, Window)``, ``Series``, ``Query`` or ``Select`` reads through
   the five reads: ``store.at(path, t, Pick::AtOrBefore)`` for a value at a time,
   ``m4`` for a range with few points, ``raw`` for samples as they are and
   ``scan`` for the numbers of a range. The code that computes the other
   aggregates is not public: a view of its own computes what it needs from a
   ``scan``. A view type that implements ``ViewInfo::selectable`` takes the
   ``Trace`` of ``store::Trace``, and a table column that read
   ``TableCell::sample`` as an index reads the ``Sample``.

   An application on ``blip-kit`` that implements ``Ingest`` drops ``tidy``.

   An application on ``blip-kit`` that kept presets through
   ``presets::Storage`` passes a closure to ``Presets::load`` and ``save`` and
   keeps the strings ``save`` returns, and one that read
   ``Connections::open_names`` reads
   ``Session::open_sources``.

   An agent that called the tool ``write_layout`` of ``blip-mcp`` saves the
   recording only; the views are arranged in blip and kept there as a preset.

   An application on ``blip-kit`` that used ``workbench::Drop`` or ``Side``, or
   ``Layout::drop_tile``, drops them: drag and drop in the center pane is part of
   ``Layout::ui``. Presets and ``--layout`` files of 1.x load as they are, but a
   tab that held one view under another name shows the view's name.

   An application on ``blip-kit`` moves to egui 0.38, see the egui changelog: for
   example ``Id::new`` is ``Id::unique``, ``ui.id()`` is ``ui.scope_id()``, an
   ``Atom::custom`` takes an ``IdSalt`` and ``Behavior::resize_stroke`` of
   egui_tiles takes the ``Ui``. Tests with egui_kittest panic on a glyph the fonts
   lack: build the harness with ``.with_context_setup(theme::install)``.

   An application on ``blip-kit`` that drew the lines of its tables with
   ``theme::TableLines`` drops it: a table built with ``theme::table`` in a ui
   with the theme installed gets them from egui.

   An application on ``blip-kit`` that calls ``theme::field`` or
   ``theme::wide_field`` passes ``ui.visuals()`` as the first argument. A
   ``TextEdit::margin`` after them is dropped.

   An application on ``blip-kit`` that calls ``search_ui`` or builds a
   ``TreeFilter`` keeps a ``Scope`` in place of its two flags, passes it to
   both and puts ``folders_menu`` in its panel header. The saved fields
   ``compatible_only`` and ``checked_only`` of blip's state are ignored; the
   toggles are not migrated.

   An application on ``blip-kit`` that applies the ``presets::Action`` of
   ``menu_ui`` and ``dialog_ui`` passes ``name`` and ``from`` of
   ``Action::New`` to ``Presets::add_new`` and drops ``Action::Duplicate``.

1.0.0 (2026-12-02)
------------------

The first release.

blip
   * The native blip opens files at the start: ``--layout <file>`` imports the
     presets of a presets file, without the dialog, and makes its first preset
     active; ``--recording <file>`` opens a recording. A bad option or file is
     told on standard error with exit status 2 before the window opens, see
     :doc:`/blip/files`.
   * Plots, states, tables, XY plots, distributions, heatmaps, logs and actions
     views, arranged in tabs and groups.
   * Distributions of how the values spread over the shown time range, as
     histograms in percent of the samples of each trace, as box plots with
     median, mean, quartiles, whiskers and outliers, or both, upright or
     sideways; a distribution linked to a plot shows the plot's traces over
     its y range.
   * Groups on every level of the layout: a tab is always a group. The layout
     has no tab group of its own at the top: it is nothing (the view types), a
     view, a group or a group of tabs, and the first view sits bare on the
     canvas. A view dropped on a tab row gets a tab named after
     it, a view or tab dropped on the middle of a view makes a tab group, on a
     side goes there, and on the padding of a tab group (12 px, all four sides) splits the whole
     group. A tab of one view dropped outside a tab row lands as the bare view. A tab left empty by a move or a delete is removed, and
     Undo brings it back; so is an empty group, and a group left with one child
     is replaced by it. Every tab group is a tabbed card, every tab bar has a
     **+**, the menu of every tab has **Add right**, **Add below** and **Empty group**, and the view types shrink to icons
     or a menu in small empty tabs. **View › Add view** goes by the selection.
   * Presets: layouts with their connections, to switch between, exported to
     and imported from JSON files.
   * One time range for all views: live, paused or playing, with a time cursor
     and a timeline of all data.
   * Live while recording with a connection open, the range runs on at the pace
     of the clock also when no data arrives, so the plots keep scrolling and a
     quiet target shows as a growing gap.
   * Zoomed in, the thumb of the timeline ends in a point on each side where
     the shown range goes on beyond the timeline.
   * Records with fields, arrays of one and two dimensions, units, display
     formats, and stats of the traces below plots.
   * Recording, saved compressed to ``.blip`` files and opened again.
   * Actions with buttons, checkboxes, sliders, fields and choices, carried
     out only while recording.
   * Connections to several outposts at once; in the browser and native.
   * The code of blip is split into the application ``blip`` and the library
     ``blip-kit`` it is built on, with the store, the widgets and the
     workbench; the crate of the wire types is now named ``blip-proto``. blip
     works as before, see :doc:`/blip/internals`.
   * Internal: the received data is the ``MemoryStore`` (was ``Model``), which
     the widgets read through the new ``Store`` trait, asking for the samples
     they show in a ``Window``. A ``Session`` holds the store, the invoker and
     the sources, and the new ``Source`` trait, with the ``WebSocket`` source,
     tells where messages come from. The presets are kept through a ``Storage``
     trait of the workbench, not eframe's. Saved presets and recordings are
     unchanged.
   * Internal: the store takes typed input, not CBOR. The ``Ingest`` trait with
     its ``Input`` is the entry of a store, and the value of a sample is a
     ``Value``, written by anything that is an ``AsValue``. A ``Source`` hands
     what it has to an ``Inbox``: bytes in the blip protocol with ``frame``, or
     typed samples, logs, metadata and actions, so a source whose data never was
     CBOR does not encode it. The ``Session`` works with any store that takes
     input and holds the ``Recorder`` that writes the recording file. The CBOR
     reader and the parser are private. The rate at which the store takes in
     samples and the frame time of a plot are as before.
   * Internal: the connections of blip are sources of the session, so every
     message reaches the store by one path, the inbox of the session. The
     ``Connections`` add a ``WebSocket`` per address to the session and read
     what happened from it. A connection error is now one of the session's
     notices, in the order it happened; the texts are as before. A request to a
     name with several open sources, e.g. two connections without a name that
     both announce actions, goes to the one that announced its actions last;
     before, to the first.
   * Saved recordings are written again from what blip received: numbers in
     their shortest form, a block of samples as a block, the old names
     ``Value`` and ``ValueMetadata`` as ``Sample`` and ``TraceMetadata``. Messages
     blip cannot read are kept as they arrived, and a recording that was opened
     and is saved again is written unchanged. The format and its version are the
     same, and old files open as before.
   * CBOR the protocol does not allow inside a value (a byte string, a tag, an
     indefinite-length array) now makes the whole message unreadable, where only
     that value was dropped before.
   * The protocol has a schema in CDDL, ``proto/blip.cddl``, shown in
     :doc:`/reference/protocol`; what ``blip-proto``, the outpost and sonde
     write is checked against it. The reference now says how a message is
     encoded: a map of definite length with one entry.
   * Empty views, panels and lists show their hint in one style. Plot and States
     now say *Check the traces to show in the tree on the left* over their
     empty plot.
   * Hover tooltips of the plot, states, XY and heatmap views and of the
     distributions look alike: a framed card with a header and right-aligned
     values. A trace without a value at the pointer is now listed with a faint
     *—*. XY plots and the array line of heatmaps get the same framed tooltip.
   * Log records are told apart by their path, by convention ``log/<part>``,
     e.g. ``log/imu``, and have no component. A record without a path is at
     ``log/default``. The log table has a **Path** column, relative to the
     folder the paths share, and a **Path** filter in place of the component
     filter; checking the ``log`` folder shows all log paths below it.
   * Protocol version 1: a target says who it is in a ``Hello`` (name, clock,
     sender) and what its traces mean in a ``TraceMetadata`` (unit,
     description, labels for integer values, expected range), and may send
     blocks of samples in a ``Samples``. The connections show the target
     name, the sender and the clock; a newer protocol than blip reads gives a
     warning and an amber dot. The clock of the ``Hello`` sets the time base
     instead of the guess; when connections declare different clocks, blip
     warns once and keeps the time of day.
   * Labels: the new number format, the default for a trace with labels, writes
     *Run* for the integer 2 in States, tables, tooltips and legends. Tooltips
     show the number faint beside a label, and the description of the trace
     under the pointer. The properties section **Traces** (was **Number
     format**) and the hover of the traces show the description, the expected
     range and the labels.
   * **Fit to** *Expected* or *Values* on the Y axis of plots and the axes of XY
     views: the axis fits the range a trace declares, grown by values beyond
     it. The colour scale *Auto* of a heatmap is that range.
   * A malformed block of samples is dropped alone, with an error notice.
   * Internal: shared helpers for the timestamp searches (``store/sorted``),
     the drawing of the plot views (``view/plotting``), theme tokens, fields
     and property rows.
   * Keyboard shortcuts: :kbd:`R` records, :kbd:`Space` plays and pauses,
     :kbd:`L` goes live, :kbd:`Escape` releases the time cursor,
     :kbd:`Ctrl+F` searches the traces, :kbd:`F2` renames and :kbd:`Delete`
     deletes the selected view, besides :kbd:`Ctrl+O` and :kbd:`Ctrl+S`. They
     are listed under **Help › Keyboard shortcuts** and in
     :doc:`/blip/controls`.
   * An unsaved recording is not dropped without asking: *Discard the unsaved
     recording?* before Record, **Clear recording**, opening or dropping a
     recording and quitting; the web page warns on reload. Connecting keeps
     it. Opening a file keeps the connections and a running recording until
     the file is read, and Record cancels the opening. While connected and not
     recording, the Record dot is amber and the timeline says *Press Record to
     collect data*. **File › Clear data** is **Clear recording**; saving
     says *Saved <name>*.
   * Deleting a view, tab or group, and **View › Clear layout**, can be
     undone with the **Undo** button of the notice or **View › Undo delete**.
     Tabs are renamed with a double click and deleted with a **✕**; the keys
     :kbd:`F2` and :kbd:`Delete` act on the selected view.
   * Notices have an info level for what went well, errors stay until
     closed, and a notice can have a button.
   * Connections: a refused edit keeps the field open with the reason, an
     address without a scheme gets ``ws://``, deleting asks in the row, and a
     connection closed by the other side is *Connection lost* with a red dot,
     also in the chip. Switching, adding and duplicating presets keep the open
     connections the new preset also has. Importing presets says *Import and
     replace* when it replaces one.
   * The time panel: **Live** also in an opened recording and while the cursor
     is set, **Play** disabled without data, a window length field with a menu
     of round lengths that reads ``us``, ``ms``, ``s``, ``min``, ``h`` and
     ``d`` and marks what it cannot read, scrubbing the ruler moves the
     window, gaps say *No data for* their duration, and *Paused, N s behind*
     while recording.
   * The traces tree is *Traces, actions and logs*: a **checked only** button
     and a count of checked traces hidden by the search, **Expand all** and
     **Collapse all**, :kbd:`Alt`-click on a caret for the subtree, arrow keys,
     a faint **+** on folders that also check what arrives later, and radio
     buttons in the heatmap.
   * One range control in all views: **Fit to**, then **Min** and **Max**,
     empty to fit; wrong entries are outlined in the error colour with the
     reason on hover. A zoomed plot shows its range as the hints, with a
     **Zoomed** row and a Fit button. Double-clicking a plot fits the y axis
     and leaves the time and the cursor.
   * Legends in the corners of plots cannot hide traces; the legend in the
     title row drops the unit, then cuts a name, when the room is short.
     Hovering a legend value or a stat chip shows all digits.
   * XY: a legend and **Placement**, **Width**, and sections **X axis** and
     **Y axis** with **Min**, **Max** and **Label**, a row per curve, no hover
     rulers. The heatmap at the cursor has a **Y axis** section and **Lines**,
     and its grid fills its card.
   * Logs: scrolling up pauses following, a click on an entry sets the time
     cursor, messages are one line, and right-click copies the message or the
     row. Actions: a typed number is sent with :kbd:`Enter` only, and **Run**
     waits for the target's answer. Tables: right-click copies a value or a
     row, and **Show empty traces**.
   * The native window starts at 1280 × 800, the browser without WebGL says
     so, and **Help › Documentation** opens a new tab.
   * While connected and not recording, also with data shown, the whole
     **Record** button is inverted, filled with the strong text colour with
     its label and dot in the background colour, instead of an amber dot:
     amber stays for problems.
   * Internal: ``Toasts::info``, ``notice``, ``with_action``, ``take_actions``
     and ``dismiss``, with a ``toasts::Level`` of their own;
     ``files::save`` returns the name saved (``Result<Option<String>, _>``)
     and ``files::save_label``; ``Session::is_unsaved``, ``mark_saved`` and
     ``waiting_for_record``; ``Connections::status``, ``Status`` and
     ``clear_failures``; ``Layout::undo_delete``, ``can_undo_delete``,
     ``take_deleted``, ``undo_number``, ``clear``, ``delete_selected`` and
     ``rename_selected``; ``TimeRange::release_cursor``, ``toggle_play`` and
     ``set_connected``, and ``TimeRange`` is ``Clone``;
     ``LogTable::ui`` takes ``&mut TimeRange``; ``Ends`` and
     ``range_rows(ui, &mut Ends, fitted)`` replace the fixed ranges of the XY
     view, the heatmap and the distribution; ``trace_selection::search_ui``
     and ``show`` take a ``TreeFilter``, and ``request_search_focus`` focuses
     the search.
   * A plot whose **Min** is above its **Max** shows the fitted y range. XY
     and array views show a lone point between gaps as a dot, also with
     markers off.

blip-kit
   * The library blip is built on, to build your own tracing UI in egui, in
     the browser and natively, see :doc:`/library/index`.
   * The ``store`` has no GUI dependency: the traces, logs and actions
     received, the ``Store`` trait the widgets read through, the in-memory
     ``MemoryStore``, the ``Source`` trait with a ``WebSocket`` source, the
     ``Session`` that receives and sends the invocations each frame, recording
     files and the invoker of actions.
   * The ``widgets``: the views (plot, states, table, XY plot, distribution,
     heatmap, log table and actions), made in code with ``view::showing``, the
     time controls and the timeline, and the theme. A table takes columns of
     the application, e.g. a button that invokes an action.
   * Views of your own: register a type with ``custom::register``, to add it to
     the layout like the others; presets save it by its name and keep views of
     types that are not registered.
   * The ``workbench``: the layout the user arranges the views in, the presets,
     the connections, the toasts and the file dialogs, which is what blip is.
   * The example ``dashboard`` is a whole application in code, with a simulated
     target in the application itself.
   * The public API of ``widgets::view`` is what an application builds on: 56
     helpers of the properties panel, the trace tree and the bin and stat
     code are ``pub(crate)``, and ``optional_number_row``, ``Custom::viewable``
     and ``viewable_ref`` (a ``&dyn Custom`` upcasts to ``&dyn Viewable``) and
     the other items only the views used are gone. ``range_rows`` returns
     ``()``.
   * The feature ``mcp`` (native only) with the ``Server`` an application polls
     with its session, see :doc:`/library/mcp`.
   * Triggers in the store: ``Trigger`` and ``Condition`` find when a trace
     crosses a level, equals a state, or a log record matches. ``Series::thin``
     thins a range of samples to few points; the plot uses it instead of a
     function of its own, so its picture is unchanged. ``regex`` is now a
     dependency of every build. ``name_of`` of the WebSocket source is public.
   * Not yet: a loading state in the widgets, a store in a database.

blip-mcp
   * A headless MCP server for agents, a command ``blip-mcp`` on the library:
     tools to connect, record, invoke actions, wait for a condition in the data,
     read small windows of traces and logs, save and open recordings and write a
     layout for blip. Standard input and output, or HTTP with ``--http`` and a
     token in ``BLIP_MCP_TOKEN``, without TLS. See :doc:`/mcp/index` and
     :doc:`/reference/mcp`.

outpost
   * The Python library ``blip_outpost`` for scripts that connect a target:
     values, records, log records, actions, recording.
   * The ``blip-outpost`` command: pass through targets that speak the blip
     protocol over TCP or UDP, translate protobuf targets from an annotated
     schema, replay recordings.
   * Examples: a simulator, the smallest script, and a stress test.
   * ``metadata(path, unit=None, *, description, labels, value_range)`` on the
     outpost, the tracers and the module, merging per path; ``Description``,
     ``Labels`` and ``Range`` annotations on the fields of dataclass records.
   * ``Outpost(name=…, clock=…)``, also in ``start`` and ``serve``, for the
     ``Hello`` sent to each blip first, with the hostname and ``"epoch"`` by
     default. A passthrough, a replay and a protobuf link send none of their own.
   * ``series`` sends one ``Samples`` message instead of a ``Value`` for each
     sample. The simulator sends metadata and a block of vibration samples.

sonde
   * The C++17 library for firmware and unit tests: values, records, arrays and
     log records in batches, sent by the firmware or written to recording
     files by a sink. A tracer's log records are at its name.
   * Every queue sends a ``Hello`` first (``Hello{name,
     TimeBase}`` in the constructor, else the version and the sender only);
     ``metadata()`` with ``Label``, ``Range`` and ``Metadata``; ``samples()``
     with a ``Period`` or timestamps; recordings of version 3.

Upgrading
   Log records have no component any more. In sonde, ``Queue::log`` and
   ``logf`` and ``Tracer`` take no component argument; log at a path instead,
   e.g. ``log/imu``. In the outpost, ``log()``, ``get_tracer()`` and ``Tracer``
   take no ``component``; pass ``path="log/imu"``. ``LogHandler(path="")``
   sends the logger ``app.motor`` to ``log/app/motor``, below ``path`` if
   given. Old recordings still load, their component is dropped. A log view
   that showed only the old path ``log`` shows nothing until you check the
   ``log`` folder again; saved component filters of layouts are dropped.

   Presets files are of version 3: the ``layout`` of a preset is one node,
   ``{"Group": ...}`` or ``{"View": ...}``, or left out for an empty layout, not
   a group of tabs at the top level. blip opens files of versions 1 and 2 and
   writes version 3, which an older blip refuses. A generated file of version 3
   needs no group of tabs around its views. In ``blip-kit``,
   ``Preset.layout``, ``Layout::from_saved`` and ``to_saved`` take and give an
   ``Option<Node>``, and ``Group::tabs``, ``save`` and ``load`` are private.

   Presets replace the layout files of the development versions: blip no
   longer opens layout files, and the layout and connections it kept are
   dropped on the first start. Arrange the views again and export them as a
   preset, see :doc:`/blip/presets`.

   The wire messages ``Value`` and ``ValueMetadata`` are now ``Sample`` and
   ``TraceMetadata``. blip and the outpost still read the old names, in
   recordings and from targets, and the outpost forwards them unchanged. A
   script that builds messages by hand with ``Message.create_value`` and
   ``create_metadata`` needs no change. A tool of your own that reads the CBOR
   of recordings or of the WebSocket must accept the new names too.

   Recording files are version 3 now (the layout is that of before). blip and
   the outpost read versions 1 to 3; older blips and outposts refuse version 3.
   Presets files and the presets blip keeps are version 2 now, adding the
   number format ``Labels`` and ``fit``: an older blip refuses them (*holds
   presets of a newer version of blip*), a version 1 file loads without a
   notice. A trace with labels is shown with its labels unless a layout chose
   another format; choose *Default* in **Traces** to see the numbers.

   The ranges of the XY view, the heatmap and the distribution are a min and a
   max, each empty to fit, in place of a fixed range or none. Saved presets
   load to the same picture; presets saved now write ``min`` and ``max``, which
   a blip of before this change may not read. Code that calls ``files::save``, ``LogTable::ui`` or
   ``trace_selection::show`` and ``search_ui`` needs the new signatures, see
   above.

   Without a ``Hello`` blip guesses the time base as before, so old targets
   need no change; add ``clock`` to the ``Hello`` of your target to make it
   certain.

   Recordings saved by blip are equivalent to what it received, not byte for
   byte the same: numbers are written in their shortest exact form, the old
   names ``Value`` and ``ValueMetadata`` as ``Sample`` and ``TraceMetadata``, and
   fields blip does not know in a message it can read are not kept. A tool that
   compares the file with the bytes a target sent must compare the messages
   instead. Nothing to do for old files: they open as before, and an opened file
   that is saved again is unchanged.

   Applications built on ``blip-kit`` before its first release (there is no
   compatibility layer):

   * A ``Source`` no longer returns events. ``poll(&mut self)`` is now
     ``poll(&mut self, inbox: &mut Inbox<'_>)``: tell ``inbox.opened()``,
     ``inbox.closed()`` or ``inbox.failed(reason)``, and hand over data with
     ``inbox.frame(bytes)`` for blip-protocol bytes or the typed calls
     ``sample``, ``samples``, ``log``, ``metadata``, ``actions``, ``hello`` and
     ``action_result``. ``Event``, ``Event::Frame`` and ``Event::message`` are
     gone; ``inbox.message(&message)`` takes a ``proto::Message`` built by the
     source. A source holds no parser.
   * ``MemoryStore::receive`` and ``receive_unrecorded``, ``Session::receive``
     and ``Session::receive_frame`` are gone. Use
     ``Session::inbox(source, now)`` and its calls, or ``Ingest::ingest(source,
     Input)`` on a store directly. The ``Session`` decides what is kept while
     not recording, not the application.
   * The recording is in the session: ``session.recorder`` (type ``Recorder``,
     was ``Recording``) in place of ``store.recording``. ``Session::start_fresh``
     takes the store and a recorder; ``FileReader::read`` takes a
     ``&mut dyn Ingest`` and ``finish`` gives the recorder and what was loaded.
   * ``Session<S>`` works with any store that is ``Ingest + Store``:
     ``Session::new(store)``. A store of your own implements ``Ingest``.
   * ``store::cbor``, ``store::decode`` (now the private ``protocol``),
     ``store::growing`` and ``store::sorted`` are no longer public. What a view
     needs of ``sorted`` are the methods ``index_at``, ``closest_index`` and
     ``within`` of ``Series`` and ``Trace``.
   * ``Session::add_source(name, source)`` returns a ``SourceId`` and no longer
     replaces a source of the same name. ``remove_source`` takes the id, not
     the name. ``update(now)`` returns an ``Update`` (``messages``,
     ``started_fresh``). New are ``set_label(id, label)``, which the notices
     use, and ``source_events()``, what the sources told in the last update.
     ``poll_source`` and ``Polled`` are private; add the source to the session
     and call ``update``. ``Received`` is gone.
   * In the workbench, ``Connections::receive``, ``send`` and ``take_errors``
     are gone: the session polls the sockets and sends the requests, and the
     errors are in ``Session::take_notices``. Call
     ``Connections::observe(&session)`` after each ``Session::update``.
     ``ui``, ``set_saved``, ``disconnect_all`` and ``connect_first`` take the
     session. ``Opening::finish(&mut session)`` puts the opened recording in
     the session.
