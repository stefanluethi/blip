Architecture Elements
=====================

The components of the software (``ARCH_*``) and the requirements each
satisfies. How each is built is described on the internals page of its part.

.. arch:: blip frontend
   :id: ARCH_BLIP
   :status: implemented
   :component: blip
   :satisfies: REQ_VIS_PLOT, REQ_VIS_LOG, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PICK, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_STATES, REQ_VIS_TABLE, REQ_VIS_XY, REQ_VIS_HEATMAP, REQ_VIS_HIST, REQ_VIS_HIST_BINS, REQ_VIS_HIST_COUNTS, REQ_VIS_HIST_MARKERS, REQ_VIS_HIST_ORIENT, REQ_VIS_HIST_LINK, REQ_VIS_HIST_HOVER, REQ_VIS_HIST_EMPTY, REQ_VIS_HIST_SAVED, REQ_VIS_DIST_SHOW, REQ_VIS_DIST_BOX, REQ_VIS_DIST_WHISKERS, REQ_VIS_DIST_STATS, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_DIST_BOX_EMPTY, REQ_VIS_DIST_PROPS, REQ_VIS_CURSOR, REQ_VIS_TOOLTIP, REQ_CONN_WS, REQ_PLAT_WEB, REQ_PLAT_NATIVE, REQ_PERSIST_STATE, REQ_PRESETS, REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_VIEW, REQ_CTRL_SAFE, REQ_PROTO_TIME, REQ_PROTO_LOG_NOW, REQ_PROTO_LEVELS, REQ_PROTO_NAMES, REQ_PROTO_METADATA, REQ_PROTO_SAMPLES_APPLY, REQ_CONN_HELLO, REQ_CONN_HELLO_SHOW, REQ_CONN_NEWER, REQ_CONN_TIMELINE, REQ_FILE_VERSION, REQ_FILE_PRESETS_V3, REQ_META_LABELS, REQ_META_PROPS, REQ_META_TOOLTIP, REQ_META_HOVER, REQ_META_FIT_PLOT, REQ_META_FIT_XY, REQ_META_HEATMAP, REQ_META_SAVED, REQ_LIB_CRATES, REQ_LIB_REFERENCE, REQ_LIB_NO_CHANGE, REQ_LIB_COMPAT, REQ_LIB_PLATFORMS, REQ_LIB_INGEST_NO_CHANGE, REQ_LIB_CONN_SOURCES, REQ_LIB_CONN_NO_CHANGE, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_ROWS, REQ_VIS_EMPTY, REQ_VIS_RANGE, REQ_VIS_PLOT_AXES, REQ_VIS_LEGEND, REQ_VIS_XY_PROPS, REQ_VIS_HEATMAP_PROPS, REQ_SEL_MARKS, REQ_SEL_FILTER, REQ_SEL_HIDDEN, REQ_SEL_BULK, REQ_SEL_STAY, REQ_SEL_EMPTY, REQ_SEL_NO_VIEW, REQ_SEL_SCOPE_LIFE, REQ_SEL_KEYS, REQ_SEL_DECLARED, REQ_SEL_DECLARED_ROW, REQ_SEL_DECLARED_PICK, REQ_SEL_STALE, REQ_META_DECLARED_PLOT, REQ_LAY_UNDO, REQ_LAY_TABS, REQ_LAY_PROPS, REQ_LAY_NEST, REQ_LAY_NEST_SAVED, REQ_LAY_BARE, REQ_LAY_BARE_SAVED, REQ_LAY_DRAG, REQ_LAY_DROP_ZONES, REQ_LAY_DROP_TABBAR, REQ_LAY_DROP_PREVIEW, REQ_LAY_COLLAPSE, REQ_LAY_ADD_VIEW, REQ_LAY_ADD_MENU, REQ_LAY_EMPTY, REQ_LAY_PICKER_SMALL, REQ_LAY_PRUNE, REQ_LAY_CARD, REQ_LAY_NEST_ROW, REQ_VIS_LIVE, REQ_VIS_LIVE_RUNS, REQ_VIS_PLAY, REQ_VIS_WINDOW, REQ_VIS_TIMELINE, REQ_VIS_RECORD_HINT, REQ_APP_SHORTCUTS, REQ_APP_NOTICES, REQ_APP_LABELS, REQ_CONN_STATUS, REQ_CONN_EDIT, REQ_PRESETS_DIALOGS, REQ_FILE_UNSAVED, REQ_FILE_OPEN, REQ_FILE_SAVED, REQ_CTRL_TYPED, REQ_CTRL_PENDING, REQ_APP_ARGS, REQ_APP_ARGS_ERRORS, REQ_APP_HL_CHOSEN, REQ_APP_HL_STATES, REQ_APP_HL_FOCUS, REQ_APP_HL_NO_HUE, REQ_VIS_LIVE_LOOK, REQ_APP_SF_SCALE, REQ_APP_SF_EDGES, REQ_APP_SF_NO_LINES, REQ_APP_SF_TEXT, REQ_APP_SF_LAYERS, REQ_APP_SF_CLICK_FILLS, REQ_MEM_SETTING, REQ_MEM_SIZES, REQ_MEM_OPEN_NOTICE, REQ_MEM_CHIP, REQ_VIS_PLOT_WHEEL, REQ_VIS_PLOT_PROPS, REQ_VIS_PLOT_LINE_STYLE, REQ_VIS_PLOT_STATS, REQ_VIS_STATES_PROPS, REQ_VIS_STATES_NARROW, REQ_VIS_TIMELINE_ZOOM, REQ_VIS_TIMELINE_THUMB, REQ_VIS_TIMELINE_JUMP, REQ_VIS_TIMELINE_SCRUB, REQ_VIS_TIMELINE_BARS, REQ_VIS_TIMELINE_LOGS, REQ_VIS_XY_EQUAL, REQ_VIS_XY_TRAIL, REQ_VIS_XY_LINES, REQ_VIS_XY_ARRAYS, REQ_VIS_XY_THIN, REQ_VIS_HEATMAP_MODE, REQ_VIS_HEATMAP_SCALE, REQ_VIS_HEATMAP_ZOOM, REQ_VIS_TABLE_ROWS, REQ_VIS_TABLE_COLUMNS, REQ_VIS_LOG_LEVEL_FILTER, REQ_VIS_LOG_MESSAGE_FILTER, REQ_VIS_LOG_FILTER_CLEAR, REQ_VIS_LOG_FILTER_SAVED, REQ_CTRL_CONFIRM, REQ_CTRL_SENDING, REQ_CTRL_NUMBER, REQ_CTRL_MISSING, REQ_PRESETS_RULES, REQ_PERSIST_UNREAD, REQ_FILE_PRESETS_CHECKED, REQ_CONN_LIST, REQ_CONN_CHIP, REQ_LAY_SPLIT, REQ_APP_PANELS, REQ_META_FORMATS

   egui/eframe application compiled to WebAssembly (served by Trunk) or to a
   native binary: ``main.rs`` and the ``App`` in ``blip/src``, built on the
   library ``blip-kit`` in ``kit/src`` (``store``, ``widgets`` and
   ``workbench``). Main modules, see :doc:`/blip/internals`:

   * ``app.rs`` -- the panels of the window, the menu, the keyboard shortcuts,
     the question before an unsaved recording is dropped, files and
     persistence, and the ``State`` of the time range and the session with the
     store, the recorder, the invoker and whether it records. ``main.rs`` also
     holds the size of the native window and the warning of the browser on
     reload. Natively it reads the options ``--layout <file>`` and ``--recording
     <file>``, checks the files with the readers of presets and recordings and
     exits with a message before the window opens when it cannot; ``App::new``
     takes them as a ``Start``, imports the presets without a dialog, makes the
     first of them active and opens the recording as Open does. The web
     application starts with an empty ``Start``.
   * ``memory limit`` -- ``App`` holds the setting of the limit as a type with the
     default of 4 GB (2 GB in the WebAssembly build), that of the store, saved with the state of the application and not in the
     presets; an older state, which has none, loads with the default. A change
     calls ``set_memory_limit`` of the store, which trims at once; ``App::start`` and
     ``App::open`` give the setting to the store and to ``Opening``. The sizes
     offered are 1, 2, 4, 8 and 16 GB, and in the WebAssembly build 1, 2 and 4 GB.
     The gauge of ``blip-kit`` sits in the status area of the menu bar left of the
     connections chip, and a warning notice tells when the opening dropped data.
   * ``workbench/presets.rs`` -- the presets, each a layout with its connections,
     their menu and dialogs and their versioned saved form, kept and in
     files. The file is of version 3, where the layout of a preset is nothing or
     one node, as every child of a group is saved; ``read`` migrates the
     versions 1 and 2, whose layout is a group, and turns a group of tabs that
     holds no view into nothing.
   * ``workbench/connections.rs`` -- the WebSocket connections and their panel,
     with the reasons of refused edits, the confirmation of a delete and the
     ``Status`` of all of them. It adds a ``WebSocket`` source per open address
     to the session, labelled with the address, and shows the status and the
     ``Hello`` of each from the events of the last update
     (``Session::source_events``), with the warning of a newer protocol. The
     session polls the sources and sends their requests; a connection error is
     one of its notices.
   * ``store`` -- the data model: ``traces`` with the samples and the
     metadata of each, the clock of each source from its ``Hello`` and the
     time base, ``logs``, the announced ``actions`` with the ``Invoker``, which
     sends invocations and tracks their answers, and ``sorted`` (not public),
     the searches of ascending timestamps. What reaches it, and the recorder
     of the received messages, are described at :need:`ARCH_KIT_CORE`.
   * ``widgets/time.rs`` -- the time range shared by all views, its controls
     (Live, Play, the field of the window length) and the timeline.
   * ``workbench/layout`` -- the layout of the views as a tree of groups, shown
     with ``egui_tiles``, with the undo of a delete, the properties panel and
     its saved form. The tree holds nothing, a view or a group at its root, like
     any child: no group of tabs is added, kept or added again around the
     content, and an empty layout shows the view types. Groups of any kind nest
     to any depth: the tabs of every group shown as tabs are drawn as a tabbed
     card with its tab bar on top, the outermost too, every tab bar has a
     **+**, and a tab holds a view or a group directly. Dragging and dropping
     are those of ``egui_tiles``, with its drop zones and its preview, which
     the ``Behavior`` of the layout restyles (``is_tile_draggable``,
     ``preview_dragged_panes``, ``on_edit``); the layout has no drop code of
     its own, only the placing of a new view or group beside another for the
     menus. The simplification options of ``egui_tiles`` do what the pruning
     of own code did: a group left empty is removed, a split left with one
     child is replaced by it and a split in a split of its direction merges
     into it, while a group shown as tabs and an empty tab stay. A tab
     of ``egui_tiles`` has no name for a group, so the layout keeps the group
     names beside the tree. The view types of an empty tab shrink to fit
     (``picker.rs``), and View › Add view puts a view where the selection
     says. ``Layout::from_saved`` and ``to_saved`` take and give an
     ``Option<Node>``, in ``file.rs``, which is blip's own form and not the
     serde form of ``egui_tiles``.
   * ``workbench/toasts.rs`` -- the notices, of three levels, with a button of
     their own where an action is offered, such as Undo.
   * ``widgets/view`` -- views: time-series ``plot``, ``states`` over time,
     ``table`` of values, ``xy`` plot, ``distribution`` of values, ``heatmap``
     of arrays, ``log_table`` and the ``actions`` form; ``time_axis`` shared
     by the views over time, ``plotting`` shared by the plot views with the
     legends, ``tooltip`` shared by their hover tooltips, and the
     ``trace_selection``, the tree of the traces, actions and logs to choose those of
     the selected view. The fields that set the ends of an axis, with their
     marks of errors, are shared by ``plot``, ``xy``, ``heatmap`` and
     ``distribution`` in ``mod.rs``, which also holds the ``Ends`` that the
     last three keep.

.. arch:: blip-proto crate
   :id: ARCH_PROTO
   :status: implemented
   :component: proto
   :satisfies: REQ_PROTO_CBOR, REQ_PROTO_LOG, REQ_CTRL_ANNOUNCE, REQ_PROTO_TIME, REQ_PROTO_LEVELS, REQ_PROTO_NAMES, REQ_PROTO_METADATA, REQ_PROTO_HELLO, REQ_PROTO_SAMPLES, REQ_PROTO_TYPES, REQ_LIB_PROTO_CRATE, REQ_LIB_PUBLISH, REQ_PROTO_SCHEMA, REQ_PROTO_ENCODING

   Rust crate defining the serde-serialisable wire types: ``Hello``,
   ``Sample``, ``Samples``, ``TraceMetadata``, ``Log`` with its ``level``
   constants, the actions, the protocol ``VERSION`` and the old names
   ``Value`` and ``ValueMetadata`` as aliases when reading. It holds the
   schema of the protocol, ``proto/blip.cddl``, and its tests check the three
   encoders against it: its own, the outpost's, which mirrors the types in
   ``outpost/src/blip_outpost/proto.py``, and sonde's.

.. arch:: blip-kit core
   :id: ARCH_KIT_CORE
   :status: draft
   :component: blip-kit
   :satisfies: REQ_LIB_CRATES, REQ_LIB_FEATURES, REQ_LIB_NO_GUI, REQ_LIB_PLATFORMS, REQ_LIB_COMPAT, REQ_LIB_SOURCE, REQ_LIB_SOURCE_OWN, REQ_LIB_SESSION, REQ_LIB_STORE, REQ_LIB_STORE_ONLY, REQ_LIB_STORE_MEMORY, REQ_LIB_STORE_INFLUX, REQ_LIB_ACTIONS, REQ_LIB_PUBLISH, REQ_LIB_INGEST_TYPED, REQ_LIB_INGEST_SAME, REQ_LIB_INGEST_LATEST, REQ_LIB_INGEST_PRIVATE, REQ_LIB_INGEST_NO_CHANGE, REQ_LIB_CONN_SOURCES, REQ_LIB_SOURCE_SAME_NAME, REQ_LIB_UNSAVED, REQ_LIB_MCP_READ_TRACE, REQ_LIB_STORE_DECLARED, REQ_MEM_LIMIT, REQ_MEM_STEP, REQ_MEM_WINDOW, REQ_MEM_KEPT, REQ_MEM_CONSISTENT, REQ_MEM_LATE, REQ_MEM_API, REQ_MEM_REPORT, REQ_MEM_RECORDING, REQ_MEM_SPEED, REQ_MEM_OPEN_NEWEST, REQ_LIB_SOURCE_ADDRESSEE, REQ_PROTO_TRACE_TYPE, REQ_PROTO_RECORD_FIELDS

   The part of the ``blip-kit`` library that is always built and has no GUI
   dependency, in ``kit/src/store``: the ``Store`` and ``Source`` traits, the
   in-memory store, the invoker of actions, the session that does the receive
   and send logic of each frame and knows whether the recording is unsaved,
   and the recorder (:need:`ARCH_KIT_RECORDER`).
   It uses the wire types of ``blip-proto``.

   * ``ingest`` -- the ``Ingest`` trait, what puts data into a store, with its
     ``Input``: a sample, a block of samples, the latest value of a path, a log
     record, trace metadata, the actions of a source, or the clock of a source.
     No CBOR and no bytes. ``MemoryStore`` implements it, and the session works
     against it, so a store of an application is fed through the same entry.
     While not recording, the session sends the latest value of each path in
     place of samples, and no log records.
   * ``value`` -- the value of a sample as ``Value``, ``ValueRef`` and ``Rows``,
     the data model of the protocol held in two reused buffers, and ``AsValue``,
     with which an application hands over a number, text, array or record
     without building a protocol message. The store flattens it into its
     tables.
   * ``source`` -- the ``Source`` trait, which hands what it has to an ``Inbox``
     when polled: ``frame`` takes blip-protocol bytes as they are, and
     ``sample``, ``samples``, ``log``, ``metadata``, ``actions``, ``hello`` and
     ``action_result`` take typed data, as do ``opened``, ``closed`` and
     ``failed``. The inbox holds the private parser, ``protocol``, the only
     reader of CBOR in front of the store, and knows whether the session
     records, so a source does not.
   * ``session`` -- ``Session<S: Ingest + Store>``: routes what the sources
     said, parsed or typed, by one function to the store, the recorder, the
     invoker and the notices; hands the bytes of a message it cannot read to the
     recorder outside the entry of the store; holds its sources, each with an
     id and a label (several may share a name), polls them and sends their
     requests; and reports the events of the last update (opened, ``Hello``,
     closed, failed) with the id of the source.
   * ``triggers`` -- the conditions an application can wait for, built on the
     reads of the ``Store`` trait, see :need:`ARCH_KIT_TRIGGERS`.
   * ``Traces`` -- the in-memory ``Traces`` also yields each path with metadata
     and no column or table as a trace without samples (``TraceKind::Declared``),
     so that ``all_traces`` and ``trace`` of the ``Store`` trait include it with
     no change of a signature;
     ``set_metadata`` tells whether the set of paths changed, and only then does the
     store bump ``paths_version``.
   * ``query`` -- the five reads of the ``Store`` trait, ``at``, ``raw``, ``runs``,
     ``m4`` and ``scan``, with their owned answers (:need:`ARCH_KIT_QUERY`).
     The plot of the ``widgets`` and the MCP server read through them, so that a
     window reads the same in blip and for an agent.
   * ``Session::update`` is called once per frame, or per turn of the loop of an
     application without frames, as ``blip-mcp`` does.
   * The memory limit (:need:`REQ_MEM_LIMIT`) is kept inside ``MemoryStore``, so
     that the session, ``Opening``, the example and ``blip-mcp`` get it with no
     change of ``Ingest`` or ``Session``. ``sample`` and ``log`` add an estimate
     of what they appended to a pending count; when the count passes the limit the
     store counts its blocks and buffers (one walk over tables, columns and log
     paths, no pass over samples, with the block the next row takes) and, if it is
     over the limit, trims down to 90 % of it. The cut-off time is found by a binary search over the time span
     for the smallest time whose earlier data frees the bytes needed;
     ``Traces::drop_before`` and ``Logs::drop_before`` then drop the rows before
     it from every table and column, and the entries from the front of every log
     path, and bump the order of each log path so that the log table filters it
     again. Paths, tables and columns stay, so ``paths_version`` does not change.
     The store keeps the cut-off and drops a sample or timestamped log record older
     than it when it arrives. ``origin``, the metadata, declared traces, actions,
     clocks and the latest values are not touched. The recorder is not touched.
   * ``blocks`` (private) holds each column in blocks of a fixed size, in place
     of ``growing`` (:need:`ARCH_KIT_BLOCKS`): a drop of the front frees whole
     blocks and no column is copied as it grows. The store counts the whole blocks
     against the limit, so that the heap, also in the browser, is within the limit.
   * Interned texts (``Strings``) carry a use count, taken off on a drop, and free a
     text at zero, so that dropped texts are not held. ``Numbers`` keeps its
     summaries by absolute row, so that no summary includes a value that was
     dropped.
   * ``MemoryStore`` has ``DEFAULT_MEMORY_LIMIT`` (4 GiB, 2 GiB on wasm32), ``set_memory_limit``,
     ``memory_limit``, ``memory_used`` and ``dropped_before``. The ``Store`` trait
     has ``memory()``, with a default that gives ``None`` for a store that does not
     know its memory, and ``MemoryStore`` answers it. The public read API of the
     store is the descriptor of a trace and the reads; ``Series``, ``Window`` and
     ``Traces::tables`` are not public.
   * ``cbor``, ``protocol``, ``flatten`` and ``blocks`` are private, and
     ``sorted`` is private to the crate; the lookups of a view of an
     application are reads (the value at a time, a bounded range of raw
     samples).

.. arch:: blip-kit store queries
   :id: ARCH_KIT_QUERY
   :status: implemented
   :component: blip-kit
   :satisfies: REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_CHECKED, REQ_LIB_QUERY_RANGE, REQ_LIB_QUERY_SCAN, REQ_LIB_QUERY_BUCKETS, REQ_LIB_QUERY_SELECTORS, REQ_LIB_QUERY_AGGREGATES, REQ_LIB_QUERY_QUANTILES, REQ_LIB_QUERY_HISTOGRAM, REQ_LIB_QUERY_FILL, REQ_LIB_QUERY_BOXES, REQ_LIB_QUERY_AT, REQ_LIB_QUERY_RUNS, REQ_LIB_QUERY_JOIN, REQ_LIB_QUERY_FIND, REQ_LIB_QUERY_RAW, REQ_LIB_QUERY_PRIVATE, REQ_LIB_STORE, REQ_LIB_INGEST_PRIVATE

   The reads of the store, in ``store/query`` of ``kit/src/store``, public and
   re-exported from ``store``, always built and with no GUI. The ``Store`` trait
   stays object-safe and has five reads of samples: ``at(path, time, pick)``,
   ``raw(path, range, limit)``, ``runs(path, range, min_width, limit)``,
   ``m4(path, range, every)`` and ``scan(path, range, visit)``; ``trace(path)`` gives
   the descriptor of a trace (path, kind, number of samples, range), ``logs`` takes
   an optional range of time and ``pending`` tells whether more is being loaded. A
   second store implements these and no aggregate.

   * ``select`` -- the arguments of the reads: ``Every`` (a step with an offset, a
     count or all), ``Pick`` (at or before, at or after, nearest). ``Bins``, the bins of a
     histogram, is private to the crate. There is no query value, builder or
     selection to match.
   * ``answer`` -- the owned answers: ``M4`` (the starts of the buckets, the number of
     lanes, and for each bucket and lane the first, smallest, greatest and last sample
     with their times, the count and the gaps; every bucket of the cut, also an
     empty one), ``Sample`` (a time and a ``Datum``: number, text or array), ``Runs``
     and ``Rows`` with the time to go on from, and, private to the crate, ``Counts`` of the bins.
   * ``scan`` lends the times and the values of a range block by block in time order
     to a closure; a null is NaN. It answers false for a path not held and for one
     that is not numeric. A reader that needs them all collects them in a ``Vec``.
   * ``reduce`` (private to the crate) -- the maths that was the aggregates of the
     engine, with no store: the sums for the mean, RMS and standard deviation, the
     ranked values for the quantiles, the histogram, the values outside a band, the
     cycles across a level, and the moments of a trace weighted by count or by time,
     shared by the stats and the MCP tools. Where each aggregate is computed: the
     quantiles, the fences and the outliers of a box plot in the distribution view
     (one ``scan``); the cycles and the time-weighted moments of the stats; the join
     of the XY plot (the count from ``m4`` over the whole range, every n-th ``y`` from
     ``scan``, ``x`` by ``at``); the crossing of a trigger over ``scan`` and ``Equals``
     over ``runs``; the fill by the previous bucket in the heatmap; the aggregates of
     each bucket of ``read_trace`` by one ``scan`` per bucket, at most the cap of
     buckets, with ``reduce``. A quantile is exact (type 7): the finite values are
     collected and sorted or selected on each read, with no digest and no cache
     kept between reads.
   * ``engine`` (private) -- what ``MemoryStore`` calls for each read, reading columns
     by row and never as a slice: ``at``, ``raw``, ``runs``, the fold of ``m4`` that
     reads whole groups from their summaries (count, gaps, smallest and greatest; the
     row of a smallest or greatest found by a scan of the one group that holds it) and
     the ``scan`` of the blocks of a range, with the cuts of a range into buckets.
   * A reader that is given a wrong answer of an application's store takes what fits
     (:need:`REQ_LIB_QUERY_CHECKED`): it indexes no list beyond its length and takes no
     time out of order; there is no checking layer between the store and the reader.
   * A widget knows no row, column, index or ``Samples``; the store knows no
     pixel: the plot passes a number of buckets, the boxes a resolution in time
     or in value. ``Window``, ``Series`` and the public ``Samples`` are removed.
   * Removed with the query: ``Query``, ``Select``, ``Reply``, ``Answer``, ``Agg``,
     ``Weight``, ``Fill``, ``Column``, ``Loaded`` and the builder chain ``from(path)``;
     the fill of a bucket is a choice of the reader.

.. arch:: blip-kit blocks
   :id: ARCH_KIT_BLOCKS
   :status: draft
   :component: blip-kit
   :satisfies: REQ_MEM_BLOCKS_FILL, REQ_MEM_BLOCKS_NOCOPY, REQ_MEM_BLOCKS_SAME, REQ_MEM_BLOCKS_SUMMARIES, REQ_MEM_BLOCKS_SPEED, REQ_MEM_LIMIT, REQ_MEM_STEP

   The storage of the columns of ``MemoryStore``, in ``store/blocks.rs`` and its
   users ``traces``, ``numbers`` and ``strings``, behind the reads of
   :need:`ARCH_KIT_QUERY`, which do not change with it.

   * ``Blocks<T>`` replaces ``Growing<T>``: a queue of boxed blocks of 4 KiB (512
     timestamps, 512 floats or exact integers, 1 024 text ids) and an offset to the
     first kept row. A push fills the back block or takes a new one, a drop of the
     front frees whole blocks, a late sample goes to its place as before, and the
     search of a time reads the first timestamps of the blocks and then one block.
     An array of many lanes takes blocks of a few rows, or one row of its lanes
     when it is wider than a block.
   * The summaries of a group of 256 rows of a lane (smallest, greatest and the
     number of values that are no number, the gaps) are kept in blocks of their own
     by absolute group, as the minima and maxima of ``Numbers`` are, and a late
     sample or a drop updates the groups it touches.
   * The count against the memory limit is the whole blocks and the summaries; as
     the blocks have a few fixed sizes, a block freed at the front is taken again at
     the back, and the count is exact with no copy peak. The
     committed count, the compaction and ``growing`` go.

.. arch:: blip-kit recorder
   :id: ARCH_KIT_RECORDER
   :status: draft
   :component: blip-kit
   :satisfies: REQ_FILE_RECORDING, REQ_FILE_REENCODE, REQ_FILE_UNREADABLE, REQ_FILE_REOPEN, REQ_FILE_VERSION, REQ_LIB_COMPAT, REQ_LIB_INGEST_SAME, REQ_FILE_CONTAINER

   The ``Recorder`` in ``kit/src/store/recording``, held by the session beside
   the store, not behind its entry. The session feeds it everything a file
   holds: the same messages as the store gets, the whole ``Hello`` and the
   results of actions, and the bytes of the messages that cannot be read. The
   parser of the frames hands the recorder the bytes of each message it read, with
   what it said, and the recorder appends them as they are, with no CBOR writer of
   its own: the old names, the fields that are not known and the number forms
   stay as the sender wrote them. A message handed over typed has no bytes: it
   is made a ``proto::Message`` from what the session routes and written with
   ``serde_cbor_2``, a block as a block. The bytes go into gzip members of 64 KiB,
   the source name between messages where the source changes, and the header and
   version 3 as before. It keeps
   the latest ``Hello``, actions and trace metadata of each source whether or not
   the session records, with which a recording that starts later begins.
   ``FileReader`` reads a file of the versions 1 to 3 into any ``Ingest`` and
   gives a recorder that holds the file as it was opened, which is what saving
   writes.

.. arch:: blip-kit widgets
   :id: ARCH_KIT_WIDGETS
   :status: draft
   :component: blip-kit
   :satisfies: REQ_VIS_PLOT_M4, REQ_VIS_PLOT_SPARSE, REQ_LIB_QUERY_READERS, REQ_LIB_QUERY_VIEWS_SAME, REQ_LIB_FEATURES, REQ_LIB_PLATFORMS, REQ_LIB_WIDGETS, REQ_LIB_WIDGETS_OWN, REQ_LIB_TABLE_COLUMNS, REQ_LIB_ACTIONS, REQ_LIB_EXAMPLE, REQ_LIB_TIME_API, REQ_VIS_TIMELINE_BEYOND, REQ_VIS_LIVE_RUNS, REQ_APP_HL_CHOSEN, REQ_APP_HL_STATES, REQ_APP_HL_FOCUS, REQ_APP_HL_NO_HUE, REQ_VIS_LIVE_LOOK, REQ_APP_SF_SCALE, REQ_APP_SF_EDGES, REQ_APP_SF_NO_LINES, REQ_APP_SF_TEXT, REQ_APP_SF_LAYERS, REQ_APP_SF_CLICK_FILLS, REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED, REQ_MEM_GAUGE_POPUP

   Feature ``widgets`` of ``blip-kit``, on by default and needing egui: the
   theme, the time range controls, the timeline, all views and the action
   widgets, each usable on its own in any egui UI and configured in code, the
   tree to choose the traces of a view, and the registry of the view types an
   application adds. No view thins or aggregates samples in code of its own: the
   plot draws buckets of time with the selectors first, last, min and max of the
   store (two for each pixel of its width, with the real times), and the other views
   read the runs, buckets, aggregates, quantiles, histograms, joins and values at a
   time of :need:`ARCH_KIT_QUERY`; what they keep is the drawing and a cache of
   the passes that remain while paused. The
   theme tells the areas apart by surface fills, from ``band`` over ``canvas``
   and ``panel`` to ``card``, and draws no lines between them; a plot has no
   frame of its own and shows its card. ``control``, ``hover``, ``selected``
   and ``pressed`` are the text colour at a fixed opacity, so a control shows
   on every surface; buttons, combo boxes, number fields, the segmented track
   and the checkboxes have no frame (a checkbox a filled box), and
   ``theme::field`` gives text and search fields their own frame, as egui
   shares one stroke between them and the buttons.

   The memory gauge (:need:`REQ_MEM_GAUGE`) is a widget of this feature, usable by any
   application on the kit: it reads ``Store::memory()`` and draws the chip with its
   bar, its text, its hover and its popup (:need:`REQ_MEM_GAUGE_POPUP`), and gives
   back the size the user chose from the sizes that the application passes it. It
   draws nothing for a store whose ``memory()`` is ``None``.

.. arch:: blip-kit workbench
   :id: ARCH_KIT_WORKBENCH
   :status: implemented
   :component: blip-kit
   :satisfies: REQ_LIB_FEATURES, REQ_LIB_PLATFORMS, REQ_LIB_REGISTRY, REQ_LIB_NOTICES, REQ_LIB_LAYOUT_UNDO, REQ_LIB_CONN_STATUS, REQ_LIB_LAYOUT_SAVED, REQ_APP_SF_NO_LINES, REQ_APP_SF_CLICK_FILLS, REQ_MEM_OPEN_NEWEST

   Feature ``workbench`` of ``blip-kit``, needing ``widgets``: the
   user-configurable layout with the properties of its views, the presets, the
   list of connections, the toasts and the file dialogs. The shipped ``blip`` application is built on it. The saved
   form of the layout is an ``Option<Node>`` (``Node`` is re-exported with
   ``Group`` and ``GroupKind`` by ``workbench::layout``): ``Layout::to_saved``
   gives it and ``Layout::from_saved`` takes it, and ``None`` is the empty layout.
   It is blip's own form, independent of the version of ``egui_tiles``, and a
   tab may hold a view directly in it.

   ``Opening``, which reads a file into a store of its own while the application keeps
   its connections, takes the memory limit of the application
   (``Opening::set_memory_limit``), so that the store it fills keeps the newest part of
   a recording larger than the limit.

.. arch:: blip-kit WebSocket source
   :id: ARCH_KIT_WEBSOCKET
   :status: implemented
   :component: blip-kit
   :satisfies: REQ_LIB_FEATURES, REQ_LIB_PLATFORMS, REQ_LIB_SOURCE_WS

   Feature ``websocket`` of ``blip-kit``, on by default: the ``Source`` for
   the WebSocket connection to an outpost, for web and native. It calls
   ``frame`` of its inbox with each binary message as received, and ``opened``,
   ``closed`` and ``failed``; it splits and reads nothing.

.. arch:: blip-kit triggers
   :id: ARCH_KIT_TRIGGERS
   :status: draft
   :component: blip-kit
   :satisfies: REQ_LIB_TRIGGERS, REQ_LIB_TRIGGER_CROSS, REQ_LIB_TRIGGER_EQUALS, REQ_LIB_TRIGGER_LOG, REQ_LIB_QUERY_FIND, REQ_LIB_FEATURES

   Module ``triggers`` of the store in ``kit/src/store``, always built and with no
   clock and no MCP in it. A ``Trigger`` holds a ``Condition`` (a trace crosses a
   level on an ``Edge``, a trace equals a ``State``, a log record matches a
   regular expression, of a path and at a level or above) and how far it has
   scanned. ``check`` reads what arrived since the last call through the
   ``Store`` trait and gives the timestamp of the first hit, so that it works for
   any store and for an opened recording. The condition on a trace is the
   first match from the time scanned to the newest sample, found by the trigger over
   ``scan`` of the store (a crossing) or its ``runs`` (an equals,
   :need:`ARCH_KIT_QUERY`); the log condition reads the logs. Nothing is done on the intake of data;
   the timeout belongs to whoever waits. ``regex`` is a dependency of the store
   for the log condition.

.. arch:: blip-kit MCP server
   :id: ARCH_KIT_MCP
   :status: draft
   :component: blip-kit
   :satisfies: REQ_LIB_FEATURES, REQ_LIB_NO_GUI, REQ_LIB_PLATFORMS, REQ_LIB_SESSION, REQ_LIB_MCP, REQ_LIB_MCP_TRANSPORTS, REQ_LIB_MCP_HTTP_TRUST, REQ_LIB_MCP_SMALL, REQ_LIB_MCP_TIME, REQ_LIB_MCP_ERRORS, REQ_LIB_MCP_STATUS, REQ_LIB_MCP_CONNECT, REQ_LIB_MCP_LIST, REQ_LIB_MCP_READ_TRACE, REQ_LIB_MCP_READ_BUCKETS, REQ_LIB_MCP_READ_AGGS, REQ_LIB_MCP_READ_LIMITS, REQ_LIB_MCP_READ_LOGS, REQ_LIB_MCP_NEEDS_RECORDING, REQ_LIB_MCP_INVOKE, REQ_LIB_MCP_WAIT, REQ_LIB_MCP_PENDING, REQ_LIB_MCP_RECORD, REQ_LIB_MCP_OPEN, REQ_LIB_MCP_LAYOUT

   Feature ``mcp`` of ``blip-kit``, native only, in ``kit/src/mcp``: it uses the
   store and never ``widgets`` or ``workbench``. An application owns a ``Server``,
   serves stdio and, when it switches it on, HTTP with a token, and calls
   ``poll`` on it with its session each turn of its loop; the session is not
   ``Send``, so the tools run on the thread that polls.

   * The protocol and the two transports are done by the ``rmcp`` crate on one
     thread of its own that runs a ``tokio`` runtime. Its handler only forwards
     each call through a channel to ``poll`` and awaits the answer, so a ``wait``
     held open blocks no other call; the calls that are not answered yet, with
     their deadlines, stay in the ``Server`` until a later ``poll`` answers them.
   * ``Server::wait`` blocks until a call, data (through the ``wake_up`` that the
     application gives its sources) or the nearest deadline, so that the loop
     does not spin.
   * The arguments of each tool are one structure with a schema, which gives the
     list of tools and the check of a call; a call that fails is answered with an
     error result.
   * HTTP is served by ``hyper`` with a check of the bearer token before ``rmcp``,
     whose service, stateless and at ``/mcp``, checks the ``Origin`` and ``Host``
     headers; a bind to all interfaces is refused before anything is bound.
   * The sources of the session, with name, address and whether they are open,
     come from ``Session::sources``; the default name of a connection is
     ``name_of`` of the WebSocket source, which the workbench uses too.
   * ``layout`` writes the presets file of version 3 itself from a description of
     views, without the types of the workbench; a test loads it with the reader
     of the workbench.
   * ``wait`` uses the triggers of :need:`ARCH_KIT_TRIGGERS`. ``read_trace`` reads
     through the reads of :need:`ARCH_KIT_QUERY`: the samples of a range by
     the count of one bucket (``m4``) or raw, the changes by runs, the value ``at`` by
     the value at a time, and with ``every_s`` or ``buckets`` the aggregates,
     quantiles and fill asked for, computed for each bucket from one ``scan`` of it
     with the shared maths of the store. ``ReadTrace`` stays a structure of its own,
     with the arguments in seconds since the origin and the names of the aggregates
     as the tool lists them; more than 1000 buckets is an error and not a cut.

.. arch:: blip-mcp application
   :id: ARCH_MCP_CLI
   :status: implemented
   :component: blip-mcp
   :satisfies: REQ_MCP_CLI, REQ_MCP_HTTP, REQ_LIB_CRATES, REQ_LIB_PLATFORMS, REQ_MEM_MCP

   The crate ``blip-mcp`` in ``mcp``, a binary only and not published, on
   ``blip-kit`` with the feature ``mcp`` and no default features. ``main`` parses
   ``--connect <url>`` and ``--http <addr>``, reads ``BLIP_MCP_TOKEN`` (the library
   takes the token as an argument) and logs to standard error, standard output
   being the transport. Its loop updates the session, polls the server and waits
   for a call or data while a transport is open. ``--connect`` adds a WebSocket
   source to the session as the tool ``connect`` does. It keeps the default memory
   limit of the store (4 GiB), with no option (:need:`REQ_MEM_LIMIT`).

.. arch:: Example application
   :id: ARCH_LIB_EXAMPLE
   :status: implemented
   :component: blip-kit
   :satisfies: REQ_LIB_EXAMPLE, REQ_LIB_SOURCE_OWN, REQ_LIB_TABLE_COLUMNS

   A small application in the repository that uses ``blip-kit`` without the
   ``workbench`` feature: a fixed dashboard fed by a simulated source in its
   own process, which hands over its samples, log records, metadata and
   actions with the typed calls of the inbox.

.. arch:: outpost
   :id: ARCH_OUTPOST
   :status: implemented
   :component: outpost
   :satisfies: REQ_OUTPOST_SOCKET, REQ_OUTPOST_SIM, REQ_OUTPOST_PROTOCOL, REQ_OUTPOST_BATCH, REQ_OUTPOST_TRACERS, REQ_OUTPOST_LOGGING, REQ_CONN_WS, REQ_CTRL_ANNOUNCE, REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_PROTO_NAMES, REQ_CONN_TIMELINE, REQ_FILE_VERSION, REQ_OUTPOST_HELLO, REQ_OUTPOST_METADATA, REQ_OUTPOST_SAMPLES, REQ_OUTPOST_STRESS, REQ_OUTPOST_SERVE, REQ_OUTPOST_EXIT, REQ_OUTPOST_WAIT_CLIENT, REQ_OUTPOST_DRAIN, REQ_OUTPOST_QUEUE, REQ_OUTPOST_FRAMES, REQ_OUTPOST_ACTIONS_CHANGE, REQ_OUTPOST_ACTIONS_REGISTER, REQ_OUTPOST_CLI, REQ_OUTPOST_SOCKET_LISTEN, REQ_OUTPOST_SOCKET_RETRY, REQ_OUTPOST_UNTIMED, REQ_OUTPOST_PROTOBUF, REQ_OUTPOST_PROTOBUF_OPTIONS, REQ_OUTPOST_PROTOBUF_LINK, REQ_OUTPOST_PROTOBUF_STATS

   Python library ``blip-outpost`` (``outpost/src/blip_outpost``) managed
   with ``uv``, see :doc:`/outpost/internals`. The user's script talks to the target and
   calls the public API exported by ``blip_outpost/__init__.py``.

   * ``outpost.py`` -- ``Outpost``, which serves blip from a thread of its own
     or from the running event loop, takes messages from any thread, alone or
     in batches, and holds the tracers and the actions declared with
     ``@action``.
   * ``tracer.py``, ``records.py`` -- ``Tracer``, named like a logger, the
     bridge from Python's ``logging``, and the metadata of dataclass records.
   * ``actions.py`` -- the ``Actions`` registry, which takes the parameters of
     actions from the type hints of their functions, checks the arguments and
     runs the invocations of an action one after another.
   * ``server.py`` -- ``OutpostServer``, an asyncio WebSocket server that
     broadcasts messages to all connected clients, sends the ``Hello``, the
     metadata and the list of actions to clients connecting later, and passes the invocations
     of each client on, answering that client and logging to all.
   * ``passthrough.py``, ``replay.py`` -- the TCP/UDP passthrough and the
     replay of recordings.
   * ``protolink.py``, ``protobuf.py``, ``schema.py`` -- the link to a
     protobuf target over a WebSocket, which connects again after errors and
     publishes its counters, the translation of its messages as the
     annotations of the schema say, and the loading of the schema.
   * ``main.py`` -- ``click`` based command line (``blip-outpost``) for the
     passthrough, the protobuf link and the replay.

   The ``minimal``, ``app`` (a program that traces itself) and ``simulator``
   scripts (the simulator also the reference) and ``fast`` (the stress test)
   are examples in
   ``outpost/examples``, outside the library.

.. arch:: sonde
   :id: ARCH_SONDE
   :status: implemented
   :component: sonde
   :satisfies: REQ_PROTO_CBOR, REQ_PROTO_TYPES, REQ_SONDE_LOG, REQ_PROTO_NAMES, REQ_FILE_VERSION, REQ_SONDE_HELLO, REQ_SONDE_METADATA, REQ_SONDE_SAMPLES, REQ_SONDE_STORAGE, REQ_SONDE_HANDOVER, REQ_SONDE_DROP, REQ_SONDE_CLOCK, REQ_SONDE_TRACER, REQ_SONDE_LOGF, REQ_SONDE_TYPES, REQ_SONDE_SINKS, REQ_SONDE_BUILD, REQ_SONDE_TARGET

   C++17 library (``sonde``) for firmware and unit tests, see :doc:`/sonde/internals`.
   Encodes ``proto`` messages with tinycbor into batches of whole messages, a
   lock-free single-producer single-consumer queue per context, for the
   firmware to send to the outpost's socket passthrough, or for a sink to
   write as a recording file.

   * ``include/sonde/sonde.hpp`` -- ``Queue``, ``Tracer`` (a named part of the
     code on a queue, as the tracers of the outpost), ``Storage``, ``Sink`` and
     the encoding of values, blocks of samples and metadata, and the ``Hello``
     each queue sends first.
   * ``include/sonde/file_sink.hpp`` -- ``FileSink`` and ``MemorySink``
     (hosted builds).
   * ``src/`` -- ``queue.cpp``, ``tracer.cpp``, ``encoder.cpp``, ``logf.cpp``, ``file_sink.cpp``.
   * ``CMakeLists.txt``, ``cmake/arm-none-eabi.cmake``, ``examples/`` -- the
     target ``sonde::sonde`` and its options, the Cortex-M toolchain file and the
     ``bare_metal`` and ``desktop`` examples.

Component traceability
----------------------

.. needflow::
   :types: arch, req
   :link_types: satisfies
   :show_link_names:
