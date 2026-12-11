MCP tools
=========

Tests of the requirements in :doc:`/requirements/system/mcp-tools`, one by one, on
``poll`` of a session fed by a source of the test and with no transport; the walk
over the built application is :need:`TEST_LIB_MCP_WALK`. Their locations are
filled in by the developer.

.. test:: Status, connect and list
   :id: TEST_LIB_MCP_STATUS_LIST
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_STATUS, REQ_LIB_MCP_CONNECT, REQ_LIB_MCP_LIST

   ``kit/src/mcp/tests.rs``,
   ``status_tells_the_session``, ``list_gives_kinds_prefixes_and_pages``,
   ``connect_answers_once_open_or_with_the_failure`` and
   ``connect_to_a_closed_port_fails``:
   ``status`` of a fresh session and of a recording one (recording, unsaved, span,
   time base); ``list`` gives traces, logs and actions with unit, labels, expected
   range and source, by kind and by prefix, and pages through 250 traces with the
   cursor without repeating one. ``connect`` to a WebSocket server of the test
   answers with the name once the connection is open and ``status`` lists it; a
   second ``connect`` of the same name is refused; ``disconnect`` removes it, and a
   name that is none is refused with a pointer to ``status``; ``connect`` to a port
   with no server answers with the failure within 6 s.

.. test:: Reading traces and logs
   :id: TEST_LIB_MCP_READ
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_READ_TRACE, REQ_LIB_MCP_READ_LOGS

   ``kit/src/mcp/tests.rs``,
   ``read_trace_thins_reads_changes_and_values`` and
   ``read_logs_filters_and_pages`` and ``read_logs_pages_through_records_of_one_time``: a trace of 10 000 samples with a spike and a
   gap thinned to at most ``max_points`` keeps the spike and the gap as null, says
   ``thinned`` and the number of samples of the range, and a range gives the
   samples within it; bool, labelled and text traces give their changes with
   ``more`` and ``next_from``; ``at`` gives the value at a time; an element of an
   array is read by its path and the array itself is refused; logs by range, path,
   level and pattern, paged with ``next_cursor``, two records at one time given
   one per page without a repeat, and a pattern that is not an expression is
   refused.

.. test:: The tools list and read a declared trace
   :id: TEST_LIB_MCP_DECLARED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_LIST, REQ_LIB_MCP_READ_TRACE

   ``kit/src/mcp`` unit test ``the_tools_list_and_read_a_declared_trace`` checks on
   a session that got metadata for a trace and no sample that ``list`` has the
   entry ``{path, samples: 0, unit}`` for it, without ``kind``, on the first of two
   pages and under a prefix, and the next page goes on after it; that
   ``read_trace`` of it answers with 0 samples and no changes, and with ``at`` the
   error "b has no samples yet."; and that after the
   first sample ``list`` gives its kind and ``read_trace`` its sample.

.. test:: The tools say that a recording is needed
   :id: TEST_LIB_MCP_NEEDS_RECORDING
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_NEEDS_RECORDING

   ``kit/src/mcp/tests.rs``,
   ``reads_say_that_nothing_is_recorded`` and ``invoke_and_wait_need_a_recording``:
   while connected and not recording, ``read_trace`` and ``read_logs`` are refused
   with a message that names ``record``, ``list`` answers with the same text as a
   note, and the session is still not recording; ``invoke`` and ``wait`` are
   refused with a message that names ``record``, the source gets no invocation and
   the session is still not recording. ``a_pending_wait_ends_when_recording_stops``:
   a ``wait`` pending while recording is answered at the next poll after ``record``
   is switched off with the same message that names ``record``.

.. test:: Invoking actions
   :id: TEST_LIB_MCP_INVOKE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_INVOKE

   ``kit/src/mcp/tests.rs``, ``invoke_sends_and_tells_the_outcome``: a source of the
   test answers accepted and rejected with a reason, and does not answer
   (``unanswered`` after ``timeout_s`` of the clock of ``poll``); an integer for a
   float parameter is sent as a float; an action that needs confirmation is refused
   without ``confirmed: true`` and sent with it; a disabled action is refused with
   its reason; an action announced by two sources is refused without ``source`` and
   sent to the source of the call; an unknown action, an unknown argument and a
   missing argument are refused; the sources get no invocation in each refusal. A
   ``timeout_s`` of 900 is cut to 600 and the answer says so in ``notes``.

.. test:: Waiting for a trigger
   :id: TEST_LIB_MCP_WAIT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_WAIT, REQ_LIB_MCP_PENDING

   ``kit/src/mcp/tests.rs``, ``wait_answers_hits_and_timeouts`` and
   ``a_pending_wait_blocks_no_call_and_is_dropped_when_cancelled``, with the clock of
   ``poll`` stepped by the test: a crossing, a state that already holds and a log
   record answer with a hit, its time and a window of the trace or the records
   before it; a wait pending until the time of its deadline answers ``hit: false``;
   a timeout of 900 s is cut to 600 s with a note; a pattern that is no expression
   is refused at once; while a wait is pending another call is answered; a wait
   whose receiver is dropped is removed from the pending calls. The progress
   notifications are checked in ``TEST_LIB_MCP_WALK``.

.. test:: Recording and opening a recording
   :id: TEST_LIB_MCP_RECORD_OPEN
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_RECORD, REQ_LIB_MCP_OPEN

   ``kit/src/mcp/tests.rs``, ``record_and_open_recording``: ``record`` on with a path
   is refused, on clears the data and starts, off with a path writes a recording
   file and answers path and number of messages; ``open_recording`` of a fresh
   session reads it back with the same number of messages, the span and the trace;
   ``open_recording`` in the session that recorded closes its source; a file cut by
   8 bytes answers the problem; a file that is not a recording is refused with the
   data unchanged; ``record`` on while not connected is refused with a pointer to
   ``connect``.

.. test:: The written layout loads in blip
   :id: TEST_LIB_MCP_LAYOUT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_LAYOUT

   ``kit/src/mcp/layout/tests.rs`` (the features ``mcp`` and ``workbench``),
   ``written_layouts_load_in_the_workbench`` and
   ``one_view_is_the_layout_and_the_preset_joins_the_others``: a layout with a view
   of each type for each arrangement is loaded with ``presets::read`` and
   ``Layout::from_saved``; the version is 3, the group has the kind of the
   arrangement, the views have their default names, types and paths, the
   connection comes back and ``to_saved`` gives a layout. One view is the layout
   itself, and importing the preset into the default ``Presets`` gives the names
   ``Default`` and its own. ``kit/src/mcp/tests.rs``,
   ``write_layout_writes_the_preset_with_the_connections``: the tool answers a
   default name of ``blip-mcp`` and a date, writes the file with that name and the
   connection of the session, and refuses no views.

.. test:: read_trace answers with buckets
   :id: TEST_LIB_MCP_READ_BUCKETS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_READ_BUCKETS, REQ_LIB_MCP_READ_AGGS, REQ_LIB_MCP_READ_LIMITS

   ``kit/src/mcp/tests.rs``, ``read_trace_answers_with_buckets``, table-driven on a
   session with a trace of six known samples: ``every_s: 1`` with ``fill`` left out,
   ``none``, ``null`` and ``previous``, ``buckets: 2``, ``fill`` alone and
   ``aggregates`` alone answer the samples of the range, the step in seconds and
   the buckets with their start and the count, min and max as ``[t, value]`` and
   mean of a pass over the samples; the empty bucket is left out, kept with
   ``null``, or given the sample before it with a count of 0. Without ``every_s``
   and ``buckets`` the answer is one bucket with count, min, max and mean only.
   All eleven names of ``aggregates`` with ``quantiles`` ``[0.5, 0.99]`` give the
   values worked out by hand (``mean`` by count, ``mean_time`` by the time each
   value holds) and numpy's ``p50`` and ``p99``. More than 1000 buckets, by
   ``every_s`` from the origin, by ``buckets``, and by ``every_s`` later in the
   data, are refused with a step that then gives exactly 1000 buckets, while a
   step 1 ns shorter is refused with 1001. Refused with a message: ``every_s`` with
   ``buckets``, ``at`` with ``every_s`` or ``fill``, ``buckets: 0``, a step below
   a nanosecond and a quantile above 1. The read tests that pass none of the new
   arguments (``read_trace_thins_reads_changes_and_values``, with ``max_points``
   5000 cut to 1000, and ``answers_stay_small_whatever_the_data``) are unchanged.
