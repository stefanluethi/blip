blip internals
==============

How blip is built, for those who change it. How to use it is in
:doc:`index`; the messages it reads are in :doc:`/reference/protocol`.

blip is an `egui <https://github.com/emilk/egui>`_/eframe application. The
same code compiles to WebAssembly, served by Trunk, and to a native binary. It
is an immediate-mode GUI: each frame, blip applies what arrived and draws the
whole window again from its state.

Crates
------

blip is built from three crates of one workspace; a fourth, ``blip-mcp``
(``mcp/``), is the MCP server without a window, see :doc:`/mcp/internals`. How to use the library in your
own application is in :doc:`/library/index`; this page is about how it is built.

.. list-table::
   :header-rows: 1
   :widths: 22 18 60

   * - Crate
     - Directory
     - Contents
   * - ``blip-proto``
     - ``proto/``
     - The wire types. The other crates use it under the name ``proto``.
   * - ``blip-kit``
     - ``kit/``
     - The library: the ``store`` of what was received, the ``widgets`` that
       show it and the ``workbench``, the layout the user arranges them in.
       It re-exports the wire types as ``blip_kit::proto``.
   * - ``blip``
     - ``blip/``
     - The application: ``main.rs`` and the ``App``, which puts the parts of
       the workbench into a window. It is the reference of an application
       built on ``blip-kit``.

``blip-kit`` is one crate with features, as its parts change together:

.. list-table::
   :header-rows: 1
   :widths: 22 78

   * - Feature
     - What it adds
   * - (none)
     - ``store``: always there, and without a GUI crate among its
       dependencies. ``check.sh`` builds it alone, natively and for the web,
       and fails if ``egui`` or ``eframe`` shows up in its dependencies.
   * - ``websocket`` (default)
     - ``store::websocket``: the WebSocket ``Source``. Needs ``ewebsock``,
       and ``web-sys`` on the web.
   * - ``widgets`` (default)
     - ``widgets``: the theme, the time range with its controls and timeline,
       and the views. Needs egui.
   * - ``workbench``
     - ``workbench``: the layout, the presets, the connections, the toasts
       and the file dialogs. Turns on ``widgets`` and ``websocket``. blip uses
       it.
   * - ``mcp``
     - ``mcp``: the MCP server, native only, with ``tokio`` and ``rmcp``. Needs
       ``websocket``, not ``widgets``. blip does not use it; ``blip-mcp``
       does, see :doc:`/mcp/internals`.
   * - ``test-util``
     - Helpers for the tests of an application, e.g. selecting a view by its
       name. blip's tests use it.

The library is described for its users in :doc:`/library/index`. The example
``kit/examples/dashboard.rs`` is an application built on ``store`` and
``widgets`` alone, see :doc:`/library/app`.

The modules depend on each other in one direction only: ``workbench`` uses
``widgets`` and ``store``, ``widgets`` uses ``store``, ``store`` uses neither.

Structure
---------

.. figure:: /diagrams/blip-modules.drawio.svg
   :target: ../_images/blip-modules.drawio.svg
   :class: diagram
   :alt: The App holds the State (time range and session), the
         connections, the files, the toasts and the layout with its views; the
         sources of the session exchange binary frames with outposts; all use the blip-proto
         crate.

   Modules of blip and its library. The session holds the store, the invoker
   and the sources, among them the WebSocket sources; the connections add them
   to the session and show their status; the table below lists the modules.

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Module
     - Responsibility
   * - ``blip/src/main.rs``
     - Starts eframe natively or on the canvas of ``index.html`` on the web;
       on the web it asks before the page is left with an unsaved recording.
       Natively it
       reads the options ``--layout <file>`` and ``--recording <file>`` into a
       ``Start``, checking the files with the readers of presets and
       recordings and exiting with status 2 and a message on standard error
       before the window opens when it cannot; the web passes an empty
       ``Start``.
   * - ``blip/src/app.rs``
     - ``App``: the panels of the window, the menu, opening and saving files,
       persistence. ``App::new(cc, start)`` imports the presets of a
       ``Start`` without a dialog, makes the first one active and asks to open
       its recording as Open does. ``State``: the time range and the ``Session``, with the
       rules of the session (a recording starts only while connected and
       clears the data; the first connection to open starts afresh, unless
       that drops an unsaved recording). The frame calls ``Session::update``
       and then ``Connections::observe``. The keyboard shortcuts
       (``SHORTCUTS``, listed under Help), the question whether to discard the
       unsaved recording and the "Drop to open" overlay.
   * - ``store``
     - What was received. ``store.rs`` is the ``MemoryStore``, which takes
       typed input and keeps it, and the ``Level`` of the notices for the user.
       Its public parts: ``ingest`` (the ``Ingest`` trait with its ``Input``
       and ``Times``: what puts data into a store), ``value`` (the ``Value`` of
       a sample, ``Rows`` and ``AsValue``), ``traces`` (with ``numbers``, the
       columns of numbers), ``logs``, ``actions`` (the announced actions and
       the ``Invoker``), ``recording`` (the ``Recorder`` that writes what
       arrives to a recording file, and the reader of recording files) and
       ``time_base`` (what the timestamps count from, with ``seconds_since``
       and ``timestamp_at``, re-exported by ``widgets::time``). Its private
       parts: ``cbor`` (the CBOR reader and writer), ``protocol`` (the parser
       of the messages, the only one in front of the store), ``said`` (what
       the parser makes of a message), ``flatten`` (a value into the leaves
       the traces hold) and ``blocks`` (the columns in blocks of a fixed size, which
       count their heap); ``sorted`` is private to
       the crate: the searches of ascending timestamps of the logs.
   * - ``store/query.rs``
     - The ``Store`` trait all widgets read through (as ``&dyn Store``), the
       descriptor of a trace and its five reads of samples. ``query/select.rs``
       is the arguments of the reads (``Every``, ``Pick``), ``query/answer.rs``
       the owned answers, ``query/engine.rs`` what ``MemoryStore`` answers them
       with, ``query/reduce.rs`` the maths the views, the triggers and the MCP
       tools compute their aggregates with (sums, quantiles, histogram, cycles)
       and ``query/checked.rs`` what the library takes of a wrong answer of a
       store of an application. The last two are private to the crate.
       See :doc:`/library/stores`.
   * - ``store/source.rs``, ``store/websocket.rs``
     - The ``Source`` trait and the ``Inbox`` a source hands its messages to,
       and the ``WebSocket`` source on ``ewebsock``. On the web it opens the
       socket itself (``websocket/web.rs``), as ``ewebsock`` 0.8 switches it to
       blobs with the first message sent. See :doc:`/library/sources`.
   * - ``store/session.rs``
     - The ``Session``: the store (any ``Ingest + Store``, the
       ``MemoryStore`` by default), the ``Recorder``, the ``Invoker``, whether
       recording and the sources, whether the data is an unsaved recording
       (``is_unsaved``, ``mark_saved``), and what happens each frame apart from
       the GUI.
   * - ``store/triggers.rs``
     - ``Trigger`` and ``Condition``: the first time a trace crosses a level or
       equals a state, or a log record matches, in what arrived since the last
       check, with the ``Find`` query of the store from the time it scanned to
       the newest sample. See :doc:`/library/stores`.
   * - ``mcp``
     - The MCP server of the feature ``mcp``, not used by blip. See
       :doc:`/mcp/internals`.
   * - ``widgets/time.rs``, ``widgets/time/timeline.rs``
     - The ``TimeRange`` shared by all views, its controls and the timeline
       with the activity bars.
   * - ``widgets/view``
     - The views and what they share: the ``Viewable`` trait, the
       ``trace_selection`` tree, the ``time_axis`` of the views over time,
       ``plotting``, the drawing pieces the plot views share, and the
       properties widgets. ``view::showing`` makes a view in code.
   * - ``widgets/view/custom.rs``
     - The registry of the view types of an application, ``custom::register``,
       and ``CustomView``, the state of a view of such a type, saved by its
       name.
   * - ``widgets/theme.rs``
     - The colours, fonts and shared widgets of the look: the surfaces
       ``band``, ``canvas``, ``panel`` and ``card``, which tell the areas apart
       without lines, and the greys of the states (hover, chosen, pressed, the focus ring it paints at the end of
       each pass, the drop marks). The state fills are the text colour at a fixed
       opacity; buttons, combo boxes, number fields and checkboxes have no frame,
       and ``field`` gives text fields theirs. The fonts are in ``kit/assets/fonts``.
   * - ``workbench/presets.rs``
     - The ``Presets``: the kept presets and which is active, their menu, the
       dialogs to rename, delete, export and import them, the versioned
       ``PresetsFile`` format, and their loading and saving as strings by key.
   * - ``workbench/connections.rs``
     - The list of connections, opened from the status chip in the menu bar.
       Adds one ``WebSocket`` source per open address to the session, with the
       address as its label, and removes it when the user disconnects. Shows
       the status and the ``Hello`` of each from the events of the last update
       (``Session::source_events``) and keeps the warning of a newer protocol.
       It polls and sends nothing: the session does. ``Connections::status``
       gives the ``Status`` for the chip (connecting, failed or lost, while
       none is open) and ``clear_failures`` drops the failures, e.g. when a
       recording is opened. A refused edit keeps its field open with the
       reason.
   * - ``workbench/layout``
     - The ``Layout``: an ``egui_tiles`` tree of views, the menus to add and
       delete them in the center, the properties panel (``properties.rs``), the view
       picker (``picker.rs``) and the saved form
       (``file.rs``, an ``Option<Node>``). Deleting a
       view, tab or group, and ``Layout::clear``, keep the layout before in a
       single undo step, see below.
   * - ``workbench/files.rs``, ``workbench/opening.rs``
     - Open and save dialogs (``rfd`` natively, a file input and a download
       on the web) and dropped files; reading a recording a part in each
       frame. ``files::save`` returns the name it saved, or ``None`` if the
       user cancelled; ``files::save_label`` adds the ellipsis of a dialog
       natively.
   * - ``workbench/toasts.rs``
     - The notices in the bottom right. A ``Toast`` has a ``Level`` of its own
       (``Info``, ``Warning``, ``Error``): the first two expire, errors stay
       until closed. ``Toasts::with_action`` adds a button, e.g. *Undo*; its
       clicks come back from ``take_actions`` as the value given, and
       ``dismiss`` closes the offer.

The modules without a crate before them are in ``kit/src``.

The ``blip-proto`` crate holds the wire types. The store takes typed input and
reads no CBOR. CBOR ends at the parser (``store/protocol.rs``) that the inbox of
a source holds. Values and log records, which arrive all the time, it reads with
the store's own CBOR reader (``store/cbor.rs``) in one scan of the frame: it
borrows the strings of the frame and writes a value into a ``Value``, a tape of
items in a buffer that is kept for the next value. The store then flattens it
(``store/flatten.rs``) into its leaves, the fields of records and their arrays of
numbers. The other messages are decoded with ``serde_cbor_2``. The recorder has
no writer of its own: it keeps the bytes of the frames.

The frame
---------

eframe calls ``App::logic`` and then ``App::ui`` for each frame. blip repaints
when there is input, and the sockets wake it up when a message arrives, so it
draws as often as data arrives, not more. Two states draw on without data: a
range playing back asks for every frame, and a live range while recording with
a connection open asks for a frame within 1/30 s, as its end runs on from the
newest data by the time of the frame (``TimeRange::update``) until new data
arrives.

.. figure:: /diagrams/blip-frame.drawio.svg
   :target: ../_images/blip-frame.drawio.svg
   :class: diagram
   :alt: logic(): update the session, which polls its sources, parses the
         frames, routes what arrives to the recorder, the store and the invoker
         and updates the invoker; the connections observe the update; the
         toasts; open files. ui(): menu, update the time range, bottom, left and
         right panels, the views, then send the invocations.

   What happens in a frame.

* ``logic`` calls ``Session::update``. It sends the invocations queued since
  the last frame, polls each source, which gets an inbox, and then tells the
  invoker which sources are open. The session routes each message the inbox
  reads, see *Receiving*: to the recorder, the store (while recording, or only
  the latest value of a sample otherwise) and, for answers to invocations, the
  invoker. The first connection to open starts afresh, unless recording or
  the data is an unsaved recording.
  ``update`` returns an ``Update``: how many messages arrived, for the rate,
  and whether the session started afresh, on which blip resets the traces
  panel. ``Connections::observe`` then reads what the sources told in the
  update (``Session::source_events``) to show the status and the ``Hello`` of
  each connection. The errors of connections come out with the notices of the
  session, which ``logic`` turns into toasts.
* ``ui`` first updates the time range from the store (the span of the data;
  playing moves the window on, live it runs on past the newest data), then draws the panels and the views, which
  read the store and may change the time range and queue invocations.
  ``Session::send_invocations`` then sends the requests to their sources.
* ``raw_input_hook`` takes mouse wheel events before egui smooths them, so the
  wheel zooms the plot or timeline under the pointer without the rest of a
  notch scrolling what the pointer moves on to (``view::zoom_with_wheel`` and
  ``time::take_wheel``).

An application without the workbench has the same frame, see
:doc:`/library/app`: ``Session::update``, then ``TimeRange::update``, then the
widgets, then ``Session::send_invocations``. blip adds ``Connections::observe``
after ``update``.

What a frame costs follows what is shown, not how much data there is:

* Ingesting a value costs about the same however many arrived before: the
  table of its path is found by its path, the samples are appended to columns.
  A column is a queue of blocks of 4 KiB: a push fills the last block or takes
  a new one and nothing is copied, so also a trace of tens of millions of
  samples grows without a pause.
* A view asks the store a query and gets a small, owned answer: the plot the
  first, lowest, highest and last sample of two buckets of time per pixel of
  its width, the stats and the distribution one bucket of the shown range. The
  store answers from the summaries of groups of 256 samples, and reads the
  samples at the ends of the range only.
* The store finds the sample at a time by a binary search of the first
  timestamps of the blocks and then of one block.
* The traces tree lays out only the rows in sight, the log view only the rows
  in sight and filters only the records of its paths that arrived since the
  last frame, merging them by time with those it shows. When a record arrives
  before others of its path, it filters that path again; it filters all of them
  again only when its filter changes or a path is no longer shown.
* The timeline counts what arrived at most ten times a second, a heatmap
  uploads its image only when it changes. Over time it asks for the values of
  its image again only when samples arrive or the shown window changes
  (``view::cached``): for 512 elements that takes longer than a frame.
* A distribution asks for the counts of its bins of the shown range again in
  each frame; the store reads the samples of the range. The box statistics
  (``distribution/boxes.rs``) are kept by ``view::cached``: they are asked
  again only when the samples version, the shown window, the whiskers or the
  traces change, not on every frame, and the quantiles are exact: one ``scan``
  collects the values of the range and ``query::reduce::Ranked`` selects each
  rank from them and sorts nothing.
* States ask for the runs of the shown range again in each frame; the store
  compares its samples one by one with the value of the run.

Receiving
---------

What happens to a message on its way into the store:

* **Sources and the inbox.** A source is a ``Source`` (see
  :doc:`/library/sources`), in blip one connection, named in the connections;
  the session holds it. When polled it gets an ``Inbox`` and hands over what it has: a frame
  (``Inbox::frame``), e.g. one binary WebSocket message holding one ``Message``
  or several as a CBOR sequence (RFC 8742), e.g. a batch of sonde passed
  through by the outpost, or typed data (``sample``, ``samples``, ``log``,
  ``metadata``, ``actions``, ``hello``, ``action_result``). The inbox holds the
  parser, so a source holds none: it reads a frame message by message in one
  scan, so everything later deals with single messages. Whatever the way in,
  the session's router gets the same thing for it, which it gives to the
  recorder, to the invoker (answers) or to the store as an ``Input``.
* **Paths.** Paths are global, not prefixed with the source. Record fields
  are joined to the path of their record with ``.`` (``imu.acc``), array
  elements written with indices (``imu.acc[0]``); ``fields_start`` marks where
  the field names begin in the path, so the tree can fold a record.
* **Messages.** A ``Sample`` is applied as it comes. A ``Samples`` block is
  read in one pass: each value goes into the rows of the block while its
  timestamps are collected, then the parser checks the form of the borrowed
  times itself (``block_times`` in ``kit/src/store/protocol.rs``), with the same
  rules and error texts as ``proto::SampleTimes::new``, so that reading a block
  allocates nothing; only if all passes is the block applied. So a malformed
  block is dropped whole, with a warning in the log and an error notice, and
  the other messages of the frame are kept. CBOR the protocol does not allow
  inside a value (a byte string, a tag, an indefinite-length array) makes the
  whole message unreadable, not only that value. A message that cannot be read
  is not shown; a recording keeps its bytes. The old names ``Value`` and
  ``ValueMetadata`` are read as ``Sample`` and ``TraceMetadata``. The store
  collects the notices (``Ingest::take_notices``, without repeats),
  ``Session::take_notices`` adds those of the sources and of messages that could
  not be read; ``App::logic`` turns them into toasts, also those of an opened
  recording. A block counts once for the rate of a readback.
* **Hello.** The parser reads the ``Hello`` of a frame like any message; the
  inbox also reports it as an event of the source, so ``Connections::observe``
  can read it from ``Session::source_events`` and show it. The store keeps it as a description of its source and takes the clock from
  it (``Input::Clock``).
* **Kinds.** Integers are stored as ``i64``, as ``u64`` once one is above
  ``i64::MAX``, and the column switches to ``f64`` with the first float.
  Arrays are stored row-major with their shape. A sample of an incompatible
  kind is dropped with a warning in the log, once per trace.
* **Order.** Samples are kept sorted by timestamp; a sample older than the
  newest (e.g. from a second outpost) is moved into place. One older than the
  newest 65 536 values of its path is dropped with a warning, as moving all of
  them for each value of a clock minutes behind would stall blip.
* **Time base.** The store keeps the clock of each source from its latest
  ``Hello``. The base of a sample is the clock of its source, else a guess
  from its timestamp (``TimeBase::guess``: before 10\ :sup:`18` ns is time since
  boot). The first accepted sample or log record, or an epoch ``Hello``, sets
  the store's base, UTC or time since boot, and the first timestamp the
  origin the views count from. A sample or log record of the other base is
  dropped with a single warning, as it would land decades away from the
  others. An epoch ``Hello`` while the base is time since boot removes the
  samples and log records already received (``MemoryStore::drop_samples``, keeping
  metadata, actions and the latest values) and sets the base to UTC;
  later boot samples are dropped. The warning that connections send different
  clocks is given once per store. When the last open source of a name ends, the
  session takes its clock back (``Input::Clock(None)``) and drops its ``Hello``
  from the descriptions a new recording starts with, so that it no longer
  decides the base of the next recording. The base of the data held stays until
  it is cleared.
* **Metadata** comes from ``TraceMetadata`` and is kept by path in ``Traces``,
  also before the first sample, and through ``drop_samples``. A newer message
  of a path replaces all of the earlier one. Lookups of the unit, the
  description, the labels and the expected range fall back from the path of an
  array element (``imu.acc[0]``) to its array trace (``imu.acc``).
  A path with metadata and no column, table or received field below it is a
  **declared trace**: ``Traces`` yields it as a trace of the kind
  ``TraceKind::Declared`` and no samples, so ``all_traces`` and ``trace``
  include it. The metadata of a
  field of a record that has not arrived declares the field as a root-level
  path (``imu.t``) until the record arrives, and the metadata of ``imu`` alone
  declares ``imu`` itself. The panel shows it with a dashed circle, and a view
  can check it. A checked trace that is neither received nor declared is a row
  with a warning, so it can be unchecked.
* **Log records** are kept, all of them, by path, in the order of their
  timestamps. A
  record with the timestamp 0 gets the newest time of the data received so
  far (or the wall clock if there is none), so it lines up with the samples
  of its target. Should the first timestamp then be in another time base,
  e.g. an uptime, such records move to it. Levels above 4 count as errors (``proto::level``), a record without a path is
  at the path ``log/default``. Log records have no component: the part that
  wrote one is in its path, by convention ``log/<part>``. A ``component`` key
  of an old recording is ignored when decoding.
* **Recording versus receiving.** Samples are kept only while recording.
  While not, the parser reads a sample message only up to its latest value,
  which the store keeps for the readbacks of actions (``Input::Latest``), and
  skips log records; a source does nothing for this. What a target sends only
  once or seldom -- its hello, its trace metadata and its actions -- is
  kept regardless, as the latest **description** per source and path, in the
  recorder. Clearing the data, or starting a recording, writes these
  descriptions first, so a new recording starts with them and a saved recording
  is complete on its own.
* **Actions.** A source announces all its actions in one ``Actions`` message;
  a new list replaces the old one of that source. Several sources may announce
  an action at the same path; blip keeps each, and an actions view chooses the
  source it sends to.

The store
---------

The widgets read the store through the ``Store`` trait (``store/query.rs``,
see :doc:`/library/stores`), never from the type. Each view asks with one of
five reads (``at``, ``raw``, ``runs``, ``m4`` and ``scan``) and gets an owned
answer; ``scan`` lends the numbers of a range part by part for the time of the
call. No view reads a column or borrows from the store, and the views compute
the other aggregates from the reads.
The calls are synchronous and must not block. What the readers ask:

.. list-table::
   :header-rows: 1
   :widths: 22 78

   * - Reader
     - Read
   * - Plot curve
     - Buckets of time, two for each pixel of the width, with the selectors
       first, lowest, highest and last sample (``M4``) and the count of the
       gaps. The selectors keep their own times, so a spike stays where it
       was. Points of one time keep the first, lowest, highest and last value;
       a point is dropped only when its time and value equal the one before.
       When the buckets hold four samples or fewer on average, the
       ``raw`` samples of the range are drawn as they are. Two ``at`` reads
       give the sample before and after the range, so that the curve reaches
       its edges. The legend and the range of the axis read the descriptor,
       ``Store::trace``.
   * - Tooltips, table, cursor values
     - ``at`` the shown time: the sample at or before it, or the closest.
       ``Datum::format`` writes it in the shape of its trace.
   * - States
     - The ``runs`` of equal values from the sample before the range to the one
       after it; runs narrower than a pixel merge in the store.
   * - Heatmap over time
     - One bucket for each column of ``Step`` with the last sample and the gaps
       of each element, the buckets ending at the middle of the columns, and
       the sample before for the columns between samples, which the heatmap
       fills itself. A heatmap at the
       cursor reads ``at``.
   * - Stats
     - One ``scan`` of the range, from which the view computes the lowest,
       highest, mean, RMS and standard deviation by time, and the cycles for
       the frequency and the duty. The sample before the range, which holds
       into it, is read by ``at`` and joins the lowest and highest.
   * - Distribution
     - One ``scan`` of the range for the lowest, highest and count, then the
       histogram of the bins. The boxes compute the quantiles, the mean and the
       count, then the whiskers and the outliers, which merge to one value for
       each 0.5 point, from one ``scan``.
   * - XY
     - The count of the points from ``m4`` over the whole range, every n-th
       sample of ``y`` from ``scan`` with the value of ``x`` current at its time
       from ``at``, at most a number of points counted back from the newest, and
       ``at`` for the cursor.
   * - Triggers
     - ``scan`` from the time scanned to the newest sample for a crossing,
       ``runs`` for a state.
   * - MCP ``read_trace``
     - See :doc:`/mcp/internals`.

``MemoryStore`` is the store of blip. The ``Session`` holds it and feeds it
through ``Ingest``. Each read goes to the engine
(``store/query/engine.rs``), which reads the columns by row, never as a slice,
so that the storage below can change.

``MemoryStore`` owns everything received since the data was last cleared:

* ``Traces``: the trace metadata by path, and a table for each path values are sent to, with a column per leaf
  of its values, its traces, sorted by path so the fields of a record follow
  each other. The columns of a table share its ascending timestamps, so the
  fields of a record are kept together. The first record at a path sets its
  fields: a record with other fields is dropped with a warning, a field whose
  value does not fit its trace is null.
  A column holds ``Numbers`` or ``Strings`` (each different text kept once, as
  an id), or, for an array, ``Numbers`` with a shape and the elements in
  rows. ``Numbers`` keeps one ``f64`` per value for plotting, nulls as a
  NaN of their own, and integers exactly beside them only once one does not
  fit a float.
* The **blocks.** The timestamps, the values, the exact integers and the text
  ids of a table are each a ``Blocks`` (``store/blocks.rs``): a queue of boxed
  blocks of 4 KiB, which hold 512 timestamps or floats, or 1 024 ids, and the
  offset of the first kept row. A push fills the last block or takes a new one,
  so a column is never copied into a larger buffer. A drop of the front frees
  whole blocks, and a block of that size is taken again by the next push at the
  back. A row of an array of many elements takes blocks of few rows, or a row
  of its own when it is wider than a block. The search of a time reads the
  first timestamps of the blocks and then one block.
* The **summaries.** Beside the values, ``Numbers`` keeps a ``Summary`` of each
  group of 256 rows and each lane (24 bytes: the lowest and highest finite
  value and the number of values that are not finite), in blocks of their own
  by absolute group. A late sample moves into place and recomputes the groups
  from the group of its row on; a drop leaves the first group partial. A query that
  needs only the extremes takes the groups its range covers whole from their
  summaries and scans the rows at its ends, and the group of the lowest or
  highest value for its row and time: the plot's fold (first, lowest, highest
  and last of a bucket) and the ``M4`` group shortcut work so. The count and the
  gaps come from the summaries as well. Everything else reads the rows: the mean,
  RMS and standard deviation (one pass, by count or by time), ``Find``, the runs,
  the cycles, ``nearest``, ``Outside``, the histogram and the text columns. The
  quantiles are exact: ``Ranked`` collects the finite values of a bucket once and
  selects each rank asked (``select_nth_unstable_by``) within the stretch between
  the ranks placed before. This costs more for the plot than summaries of
  moments did (REQ_MEM_BLOCKS_SPEED allows a frame up to three times as long as
  before the blocks) and keeps the store small.
* ``Logs``: the log records by path, those of each path in the order of their
  times, so that a log view reads only the records of the paths it shows. A
  record put before others of its path changes the order ``Version`` of that
  path only. The timeline counts the records of all paths.
* ``Actions``: the latest list of actions of each source.
* The **latest value** of each path, also while not recording.

.. _memory-limit-internals:

**The memory limit.** The store counts the heap of its blocks and logs and
keeps it under ``limit`` (``set_memory_limit``). A column counts its whole blocks
and the slots of the queue that holds them, so the count is what the allocator
holds, and no column is copied while it grows, so there is no peak above it. A
log buffer that moves counts the new buffer in full, so old and new together,
until the old one is freed. The summaries count with their columns. Before a sample or log record
is put in, the store counts what the heap is with the next row, once the table
took the new block that row starts, and what the buffers keep for their next
move, and checks that it stays under the limit. If not, it cuts: ``cut_off``
finds the one time, by a search in halves, before which everything may go so
that what is left, with what the new data takes, is 90 % of the limit
(``step``), or else the limit, across all traces and logs, and ``drop_before``
removes it from every column and log, frees the dropped blocks at the front
and sets ``dropped_before``. A lower limit (``set_memory_limit``) goes through
the same ``make_room``. Because the front is freed in whole blocks and a block
that is freed is taken again at the back, the samples fill 86 % or more of the
limit after each drop, with 64 MiB of floats. A sample or record older than
``dropped_before`` is not put in. Each ``Numbers`` column drops its summaries
along with the rows, ``Strings`` drops the texts that no sample
holds any more, and the order ``Version`` of the logs changes so that the log
table reads again. Metadata, declared traces,
actions, clocks and the latest values are not dropped. The ``Recorder`` is not
counted and not trimmed. ``Store::memory`` hands ``used``, ``limit`` and
``dropped_before`` to the gauge of ``widgets/memory.rs``; the default of the
trait is ``None``. ``Opening`` passes the limit to the fresh store it reads a
file into, so a recording larger than it ends with its newest part in the
store, and blip warns once with the time kept.

The ``Recorder`` is not in the store: the session holds it beside the store and
gives it each message as it routes it. The parser of the frames hands it the
bytes of each message it read, and ``recording.rs`` appends them as they are:
the old names ``Value`` and ``ValueMetadata``, fields blip does not know and the
number forms of the sender stay, and so does a message it cannot read. Data that
enters typed, e.g. through ``Ingest``, has no bytes: it is made a
``proto::Message`` and written with ``serde_cbor_2`` and the new names, a block
as a block. The source names are written in between where the source changes,
and a recording that starts late begins with the latest ``Hello``, actions and
metadata, written the same way. The messages are compressed fast as they arrive, a gzip member per
64 KiB, each a fraction of a millisecond of work, so the view does not stutter;
saving writes the members one after another as they are. It also keeps the
**descriptions**: the latest hello, metadata and actions of each source, with
which a recording that starts later begins.

Two ``Version`` counters let views and the timeline cache work: the
``paths_version`` changes when a trace, a declaration of a trace (added or
removed), the first log record of a path or a
list of actions arrives (views
expand their wildcards only then), the ``samples_version`` when a value or log
record arrives.

Opening a recording file creates a fresh ``MemoryStore`` and reads the file into
it through ``Ingest`` with a ``FileReader``, which reads the file's messages with the
same parser as those of a frame. ``FileReader::finish`` gives the
``Recorder`` of the file, which holds it as it was opened, and
``Session::start_fresh(store, recorder)`` puts both in place of the old ones.
Saving an opened recording again writes the file as it was opened, byte for byte,
with its version, until a new recording starts.

The time range
--------------

``TimeRange`` holds the window length, the end of the window (``None`` while
live), whether it is playing, the cursor (``None`` while at the end of the
window) and the zoom of the timeline. Each frame ``update`` reads the span of
the data from the store and moves the window on while playing; when it
reaches the newest data it goes live. Views call ``pan_zoom``, ``set_cursor``
and ``go_to``, which pause where the user moved away from live. Only the
window length is persisted.

Its times are seconds as floats, counted from the **origin**, the first
timestamp the store received, so they keep nanoseconds also at Unix times.
The **time base** of the time axes, the log table and the log tooltips is the
one of the store (``MemoryStore::time_base``, time since boot while there is none),
set by the clock of the ``Hello`` or guessed, not guessed again from the
latest timestamp.
Views turn them into integer nanoseconds with ``TimeRange::timestamp`` to look
up samples, and the time axes write the times from those nanoseconds.

The timeline counts what arrived in bins of a round duration with
``Store::activity`` -- a record once, as the values of its table -- and counts
again when the bins change, or the samples changed and a tenth of a second
passed.

``TimeRange::ui`` draws the controls with the timeline; ``controls_ui`` and
``timeline_ui`` draw them apart, for an application that lays them out itself.
``toggle_play`` and ``release_cursor`` do what the play button and Escape do,
and ``set_connected`` tells whether a connection is open, for the hint of the
empty timeline. The window length is one field with a menu of round lengths
(10 ms to 1 h); ``parse_duration`` reads the units in any case, and an entry
it cannot read stays in the field, marked, until replaced. The timeline's
scrubbing of the ruler moves the window with the cursor.

Layout and views
----------------

The ``Layout`` wraps an ``egui_tiles::Tree<View>``: containers are the groups
(tabs, vertical, horizontal; group names are kept beside the tree), panes are
the views. The root of the tree is an ``Option``: nothing, a view or a group, like
any child. No code adds, keeps or re-adds a group of tabs at the root; one
exists where the user made it. A tab holds a view or a group directly.
``replace(old, new)`` swaps a tile for another wherever it sits, the root too.
blip draws the tree with its own ``Behavior`` (cards, tab bars, titles); the
drag and drop is that of ``egui_tiles``: its drop zones, which one wins, and
the preview. Groups nest to any depth.

* The hooks of the ``Behavior`` make the look and tell the tree what to do.
  ``pane_ui`` returns ``DragStarted`` for the title bar of a view and
  ``is_tile_draggable`` allows views and tabs; ``tab_ui`` draws the tab and
  senses its drag at any depth; ``paint_drag_preview`` draws the zone of a
  drop only, ``drop_stroke`` 1 px with a fill of 15 %, and the veil over the
  dragged one comes from ``dragged_overlay_color``; ``on_edit`` tells
  ``Layout::ui`` that a tile was dropped. ``Layout::ui`` then selects the
  dropped tile and forgets the undo. A drop is a side or the middle of a view,
  the edge of a group, or a tab row, as ``egui_tiles`` decides.
* ``tidy`` runs after every change, a drop and a delete included. It calls
  ``Tree::simplify`` with ``SIMPLIFY``: a group of tabs without tabs goes, a
  split of one child is replaced by the child, and a split inside a split of
  the same direction merges into it. A group of tabs with one tab stays. ``tidy``
  then names each new group "Group n", but a split made in a tab takes the
  name of the view the tab showed, and drops the names, the selection and the
  renaming of what is gone. ``Layout::from_saved`` calls it too. Undo brings a
  removed tab back with its view.
* ``fill`` handles a drop onto an empty tab, which ``egui_tiles`` does not
  take in: it moves the dropped tile into the tab and removes the wrapper
  the crate made around it.
* Adding a view at a side from the menu of a view goes through ``place_beside``, which puts a view next to a view when its group splits that way, else into a new split in its place.
  The menu of a view and of every tab has **Add right** and **Add below** with
  the view types and then **Empty group**, a group of tabs with one empty tab.
  Every tab bar has a **+** that adds an empty tab. **View › Add view** goes
  by the selection: into a selected group or tab, to the right of a selected
  view, else to the right of the root; the first view of an empty layout
  becomes the root.
* ``picker.rs`` draws the view types of an empty tab, and of the empty layout.
  ``view_picker`` picks a form from the room it has: buttons with a name, a row
  of icon buttons, or one menu button.
* Every group of tabs whose open tab holds a view is drawn as one card: the ``card`` tab strip is its
  rounded top, with no line under it, and the open view is the body with its
  title bar. A view in a tab leaves its name out of its title bar. What a tab
  holds as a group lies ``GAP_SMALL`` below the strip. A group of tabs that is
  not the root tile (``Behavior::root``), and whose open tab holds a group or
  is empty, draws a 1 px ``border_strong`` outline around its strip and what
  the tab holds, which lies ``GAP_SMALL`` inside it (``Behavior::insets``). A
  view is a card edged only while it is selected; for a view in a tab, the edge
  goes around the card of its own group of tabs. An empty tab shows its view picker on
  the canvas. The centre pane keeps ``GAP`` (8) on all four sides
  (``CENTRE_MARGIN`` in ``app.rs``).
* ``Arrange › Tabs`` turns the group into tabs; each child gets a tab named
  after it.

A ``View`` has a name, a ``ViewKind`` with the state of its type (a variant for
each built-in type, and ``Custom`` for a type an application registered), the number
``Formats`` of its traces and the ``wildcards`` (branch keys checked in the
tree). The state of each type implements ``Viewable``, how it is shown, and
``ViewInfo``, what it is:

.. code-block:: rust

   pub trait Viewable {
       fn view(&mut self, ui: &mut egui::Ui, context: &mut ViewContext<'_>);
       fn properties_ui(&mut self, ui: &mut egui::Ui, context: &PropertiesContext<'_>) {}
       /// The paths it shows of the traces tree, and whether as records.
       fn selection(&mut self) -> Option<(&mut BTreeSet<String>, bool)> { None }
   }

   pub trait ViewInfo {
       const NAME: &'static str;
       const ICON: &'static str;
       // HAS_SELECTION, WRITES_VALUES, SHOWS_ONE_TRACE and SHOWS_ACTIONS
       fn selectable(trace: Trace<'_>) -> Selectable;
       fn shows_apart(trace: Trace<'_>) -> bool { false }
   }

``ViewContext`` gives a view the store (``&dyn Store``), the time range (mutable, to pan and
set the cursor), the invoker (to queue invocations), its formats and the
``Plots`` of the layout; ``PropertiesContext`` gives the properties the
``Plots`` too.
``selectable`` decides per trace what a view type can show -- the trace, its
elements, the whole array, or nothing with a reason -- which the traces tree
uses to enable checkboxes and to filter.

``view::showing::<V>(paths)`` makes a view with its traces in code, for an
application without the layout. ``ViewContext::new(&store, &mut time, &mut
invoker)`` makes a context with the default formats and no plots.

To add a view type to blip: add its struct with ``Default``, ``Viewable`` and
``ViewInfo`` in a file in ``widgets/view``, and a line to the list in ``views!`` in
``widgets/view/mod.rs``, which makes ``ViewKind``, ``ViewType`` and their
dispatch. The name of the line is saved in presets. Its settings are saved
with the layout through serde; give new fields defaults (``#[serde(default)]``)
so older presets still load. ``ViewType::BUILT_IN`` lists the types of the
list, ``ViewType::all()`` those and the registered ones; the menus use the
latter.

An application adds its own view types with ``custom::register::<T>()``
(``widgets/view/custom.rs``, written for users in :doc:`/library/widgets`). The
registry is a static list of ``CustomType``\ s, which keep what ``ViewInfo``
says of the type and functions to make a view and to load one from JSON.
``ViewKind::Custom`` holds a ``CustomView``: the state behind a trait object,
the name of its type and, for a type that is not registered, the saved state.
It is saved as ``{"Custom": {"type": name, "state": ...}}`` and a view of an
unknown type is the *Unknown* placeholder: it shows nothing, keeps the saved
state and writes it back unchanged. The views of the built-in types are saved
as before, so presets of earlier versions load unchanged.

A ``Table`` can carry columns of the application (``Table::column``) with a
``TableCell`` for each row. They are code, not saved with the table.

Tooltips
~~~~~~~~

``view/tooltip.rs`` draws the hover tooltips of the plot-like views. A
``Tooltip`` has a ``Header`` and groups of ``Row``\ s with a rule between the
groups. A row is a ``Label``, either a trace's dot and name or weak text, and
right-aligned ``Value``\ s in the tones strong, text, weak or faint. A view
builds the tooltip from what is under the pointer, so all of them keep the
same frame, spacing and colours.

A labelled number is a ``Value`` with the label and, in the faint tone, the
number (``Value::labelled``). A ``Footer`` below a rule holds the short name of
the trace under the pointer and its description, wrapped to the larger of the
grid's width and 200 points and cut with an ellipsis after three rows
(``Tooltip::describe``). Which trace that is depends on the view: the band row
under the pointer in States (``row_at``), the curve whose value at the hovered
time is nearest the pointer within 12 points in Plot (``nearest_curve``), the
trace of the header in the others.

Trace metadata in the views
~~~~~~~~~~~~~~~~~~~~~~~~~~~

* **Labels** is a ``DisplayFormat``, offered first for number and array traces
  that declare labels (``DisplayFormat::of_kind``). ``Formats`` keeps a choice
  only when it differs from the default of the trace (Labels if it has labels,
  else Default), so layouts saved before give labelled traces Labels.
  ``Number::format_labelled`` writes the label, or the number if it has none.
  A band's colour follows the number, except for a label that is a log level
  name. Stats and distributions keep numbers.
* **The Traces section** of the properties (``traces_ui``) shows per trace its
  format, unit, description, expected range and labels
  (``trace_facts_rows``); the Records layout of a table adds the same rows
  under each column. ``trace_hover`` writes the hover text of the tree, the
  table and the Records headers.
* **Ends.** The ends of the ranges of the axes of Plot (``y_min``, ``y_max``),
  XY, the heatmap and the distribution are set in one place, ``range_rows``,
  which draws *Fit to* (while a trace declares a range) and the **Min** and
  **Max** fields. The XY view, the heatmap and the distribution keep the ends
  as ``Ends``, each end ``None`` to fit; it reads the fixed ``[a, b]`` and
  ``null`` of older presets. ``Ends::over`` gives the range in use over the
  fitted one and ``problems`` the marks of wrong entries (not a number, min
  not below max).
* **Fit.** ``Fit`` (``Expected`` or ``Values``) is saved in ``Plot`` and
  ``Xy``, default ``Expected``, so older layouts get it. The row *Fit to* shows
  only while a shown trace declares a range. ``plotting::fitted_range`` takes the
  union of the declared ranges and the values of the traces without one, with
  the usual margin, values beyond the declared range growing it; the plot uses it
  for its y axis, XY for both axes, and the heatmap for its Auto colour scale,
  which is the declared range of its array.

Undoing a delete
~~~~~~~~~~~~~~~~

Deleting a view, tab or group (``Layout::delete_selected`` or the menus) and
``Layout::clear`` keep the layout from before, with the selection to restore.
``Layout::take_deleted`` gives the name for the toast, *Deleted Plot 1* or *all
views*, which the app shows with an *Undo* button tagged with
``Layout::undo_number``. ``undo_delete`` brings the layout back and keeps the
edits made to the views that were not deleted, e.g. their traces. Any other
change of the layout, e.g. a move or a new size, forgets the kept layout, as undoing it would
lose that change; ``can_undo_delete`` tells whether it is still there, and the
app closes the toast of a delete that no longer can be undone.

Links between views
~~~~~~~~~~~~~~~~~~~

A distribution can be linked to a plot, the only link between views: it shows
the plot's traces and its y range. A view refers to another by a ``ViewId``,
the id of its tile in the tree. Each frame, ``Layout::take_linked_traces``
copies the traces of each linked plot into the distribution, with the plot
view's wildcards and number formats, before anything shows them; ``App::ui``
calls it before the side panels and ``Layout::ui`` again before the views.
The distribution keeps them when unlinked. ``Layout::selected_link`` names the
plot of a selected linked distribution, for the greyed tree of the traces. Each
frame, ``Layout::plots`` lists the plot views in the order of the
layout as ``Plots``: the ``ViewId``, the name and the y range each shows
(``Plot::shown_y``: the range panned or zoomed to, else the fixed min and max,
with the ends not set fitted to all its data). The layout takes the list before
it draws the views and passes it to all of them, so a plot zoomed or panned in
a frame shows its new range to the distributions in the next; the layout repaints
when a range changed during the frame.

``View::relink`` maps the links of a view to other ids and drops those it maps
to none. Deleting views drops the links to them. In the saved form a link is
the number of the view in the saved order, e.g. ``"link": 0`` for the first
view of the layout: ``file::save`` numbers the views as it saves them and
``file::load`` turns the numbers back into the tiles it inserts. A new kind
of link is mapped in ``View::relink`` too.

Presets
~~~~~~~

The ``Layout`` and the ``Connections`` shown are those of the active preset.
``Layout::to_saved`` gives the saved form of the layout, an ``Option<Node>``: nothing, a view
or a group, with the groups and views below, as every child is saved
(``layout/file.rs``), and ``Connections::saved`` the names and addresses. ``App::store_preset``
writes both into the active ``Preset`` before the presets are kept, exported
or switched; ``App::show_preset`` loads the active one and keeps the open
connections it has too, by name and address.
Changing the active preset is not offered while recording, since it changes
the connections.

``PresetsFile`` is the one saved form, for the kept presets and the files: a
version and the presets, as JSON, described for users in
:doc:`/reference/files`. ``presets::read`` reads the version first and
brings older versions up to date, one version after another, before reading
the presets; version 1 needs no migration, as version 2 only adds values and a
field with a default. Version 3 saves the layout of a preset as an ``Option<Node>``
where versions 1 and 2 saved a group: the migration reads the group and turns a
root group of tabs that holds no view into nothing. A file of a newer version is refused, and so are layout files of
the versions before presets and presets without a name or with the same name.
The connections read are kept apart as editing keeps them
(``Connection::sanitized``). Format changes must add a migration there, not
drop old presets, and a line to the versions in :doc:`/reference/files`.

Actions and the invoker
-----------------------

The ``Invoker`` sends invocations and tracks their answers. An invocation
carries an id unique within the connection; the invoker tracks each pending
invocation per (source, path) until its ``ActionResult`` arrives or five
seconds pass. A readback is metadata only: blip shows it and lets toggles and
choices follow it, but never infers success from it.

* ``invoke`` queues an ``Invoke`` request with a new id for an action of a
  source; ``invoke_dragging`` and ``finish_dragging`` throttle a dragged
  slider to one request per 100 ms and send the final value.
* ``App::send_invocations`` calls ``Session::send_invocations``, which takes
  the queue and sends each request to its source, unless the source no longer
  announces the action. Sources may share a name, e.g. two connections without
  one; a request to a name goes to the open source of that name that announced
  its actions last, the set the user sees, else to the first open one.
* ``receive`` matches an ``ActionResult`` to its pending invocation. Only the
  answer to the latest one of an action shows; the arguments of an earlier one
  that was accepted are kept too, as the target holds them when the latest is
  rejected;
  ``update`` marks invocations unanswered after five seconds and knows which
  sources are connected.
* For readbacks, the invoker remembers how many readback samples there were
  when an answer arrived, so toggles and choices follow the readback only once
  a newer sample arrives.

Persistence
-----------

eframe's storage keeps the serialised ``App`` (window length, panel state;
the data, the layout and the connections are skipped) under its app key, the
JSON of the ``PresetsFile`` under ``presets`` and the name of the active
preset under ``active preset``. The workbench does not depend on eframe: the
``Presets::load`` takes a closure that gets the string of a key, and
``Presets::save`` one too and returns the strings to set; ``blip/src/app.rs``
uses eframe's ``get_string`` and ``set_string``. An application that keeps its
presets elsewhere passes its own closure.

Several windows of blip keep their presets in the same place. So ``save`` first
reads what is kept there: a preset that did not change in this window since its
last save is taken from there, changed or deleted, and one it does not know is
added. The paths a view with wildcards adds by itself are no such change. Only the
active preset stays in the window as it is shown. eframe reads
its file natively only at the start, so ``App::save`` reads ``app.ron`` itself.
Two native windows that save in the same moment can still lose a change, as the
file is not locked between reading and writing it.

Kept presets of a newer version are not
overwritten, damaged ones are kept under ``unread presets``. eframe saves every 30 seconds and on exit, on the web when the page is left.
Natively it writes its file ``app.ron`` in place, and starts without a word with
an empty storage when the file was cut off: ``put_unread_aside`` in ``app.rs``
then renames the file before the next save overwrites it.
egui keeps its memory, e.g. the zoom and the
theme.

Web and native
--------------

* **Web**: ``trunk build`` compiles to ``wasm32-unknown-unknown`` and bundles
  ``index.html``, the icons, the manifest and a service worker
  (``assets/sw.js``), so the app can be installed and works offline. Files
  open through a file input and save as downloads.
* **Native**: eframe with the ``glow`` renderer, ``rfd`` file dialogs,
  ``env_logger`` (set ``RUST_LOG=info`` for the connection log).

Checks and tests
----------------

``check.sh`` runs what CI runs: ``cargo check`` natively and for WASM, the
builds of the features of ``blip-kit`` (the store alone, natively and for the
web, then with the widgets), a check that the store alone pulls in no GUI
crate, the build of the example ``dashboard`` for the web, ``rustfmt``,
``clippy``, the tests, the API documentation of the crates with warnings as
errors, ``cargo package --no-verify`` of both library crates, as they would be
published, and a ``trunk build``. ``check.sh --fast`` stops after the tests,
for the checks while a change is in work. cargo calls ``rustc`` through
``.cargo/rustc-wrapper.sh``, which uses ``sccache`` when it is installed, so the
dependencies are compiled once for all checkouts and worktrees. UI behaviour is
tested with ``egui_kittest`` harnesses next to the code, e.g. clicking the
record button or dragging in the trace tree; connection tests run against a
local ``tungstenite`` WebSocket server.

The screenshots of this documentation are the snapshots of the ``blip`` crate
too: the ignored test ``shots()`` in ``blip/src/app/screenshots.rs``, behind the
``screenshots`` feature. It renders the app with wgpu (lavapipe, the software
Vulkan driver) from the recording ``tests/data/demo.blip`` and the preset
``tests/data/demo-presets.json``, the window connected to a WebSocket server in
the test as to an outpost, and compares each shot in both themes with its
reference in ``doc/source/screenshots``. The full ``./check.sh`` and CI run it;
``doc/shots.sh`` lists the shots that differ and ``--update`` accepts them.

The library has its own tests. ``kit/examples/dashboard.rs`` has a test that
runs the application in a harness, receives from its simulator and clicks the
button of a row. ``kit/tests/store.rs`` reads a plot from a second ``Store``
implementation and checks what it asked for.
``kit/tests/baseline.rs`` measures how many samples a second the store takes in
and how long a frame of a plot of a long trace takes; its tests are ignored by
default, see :doc:`/library/stores`.
