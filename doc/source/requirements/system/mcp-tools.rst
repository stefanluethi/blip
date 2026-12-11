MCP tools
=========

The tools of the MCP server of ``blip-kit`` (:doc:`mcp`): what each does, what it
gives back and its caps (:need:`REQ_LIB_MCP_SMALL`). Times are seconds since the
origin of the store (:need:`REQ_LIB_MCP_TIME`).

.. req:: Tool status
   :id: REQ_LIB_MCP_STATUS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   The tool ``status`` shall tell whether the session records, the connections
   with their name, address and whether each is open, the time span of the data
   held, the origin of the store and its time base, and whether recorded data is
   unsaved.

.. req:: Tools connect and disconnect
   :id: REQ_LIB_MCP_CONNECT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT, STK_DEVICE_IF

   The tool ``connect`` shall open a WebSocket connection to an address of an
   outpost or a target, under a name that the call may give, and answer with
   its name once it is open, or with the failure, waiting at most 5 s. The tool
   ``disconnect`` shall close a connection by its name. The data a connection
   delivers shall be handled as that of any source of the session.

.. req:: Tool list
   :id: REQ_LIB_MCP_LIST
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   The tool ``list`` shall list what the store holds, by kind and by a prefix of
   the path: traces with their path, kind, unit, labels, expected range and
   number of samples, where a trace that a target declared with metadata and
   that has no samples yet is listed with 0 samples and without a kind; logs with their path and number of records; and actions
   with their source, path, description, parameters, readback trace, whether
   they need confirmation and whether they are enabled. It shall give 100
   entries by default and at most 500, and a cursor for the next ones.

.. req:: Tool read_trace
   :id: REQ_LIB_MCP_READ_TRACE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   The tool ``read_trace`` shall give the samples of a trace in a range of time,
   the whole data when none is given, thinned to at most ``max_points`` points,
   100 by default and 1000 at most, in the way the plot thins
   (:need:`REQ_VIS_PLOT_M4`): the first, last and extremes of each part of the
   range are kept, so that a spike is not lost, and the samples as they are when
   they fit. It shall say
   whether it thinned, and how many samples the range holds, and give a gap as a
   null value. For a text, a bool or a number with labels it shall give the
   changes of the value instead, at most ``max_points`` of them, and say whether
   there are more. With a time instead of a range it shall give only the value
   of the trace at that time. A trace of an array shall be read by the path of
   one element. A declared trace with no samples yet shall be answered as a trace
   with no samples, not as an unknown one. Given none of the arguments of
   :need:`REQ_LIB_MCP_READ_BUCKETS`, it shall answer as it did before them.

.. req:: read_trace answers with buckets
   :id: REQ_LIB_MCP_READ_BUCKETS
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_AGENT
   :rationale: An agent asks for the mean of each second or the shape of an hour in
      twenty parts and gets the store's answer, not the samples to compute it from.

   The tool ``read_trace`` shall take, besides its arguments, either ``every_s``,
   a step of time in seconds, or ``buckets``, a number of buckets of equal length
   (:need:`REQ_LIB_QUERY_BUCKETS`), and then answer, for the range, the number of
   samples and a list of buckets, each with its start time and the aggregates
   asked for. With neither of them but with ``aggregates`` or ``quantiles`` it
   shall answer for the whole range as one bucket. It shall be the same tool, with
   no other tool for it, and an array shall be read by the path of one element.

.. req:: Aggregates, quantiles and fill of read_trace
   :id: REQ_LIB_MCP_READ_AGGS
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_AGENT

   The argument ``aggregates`` of ``read_trace`` shall take the names ``count``,
   ``first``, ``last``, ``min``, ``max``, ``mean``, ``rms`` and ``stddev``, where
   ``mean``, ``rms`` and ``stddev`` weigh each sample once, as a time-series
   database does, and ``mean_time``, ``rms_time`` and ``stddev_time``, which weigh
   by the time a value holds, as the stats of a plot do
   (:need:`REQ_LIB_QUERY_AGGREGATES`); ``first``, ``last``, ``min`` and ``max``
   shall give the time of the sample with its value. Without it the aggregates
   shall be ``count``, ``min``, ``max`` and ``mean``. The argument ``quantiles``, a
   list of numbers from 0 to 1, shall add the estimated quantile of each
   (:need:`REQ_LIB_QUERY_QUANTILES`), answered as ``p50``, ``p99``, and the
   argument ``fill`` shall be ``none`` (the default), ``null`` or ``previous``
   (:need:`REQ_LIB_QUERY_FILL`).

.. req:: What read_trace refuses
   :id: REQ_LIB_MCP_READ_LIMITS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT
   :rationale: A step that the tool changed to fit the cap would answer another
      question than the one asked.

   The tool ``read_trace`` shall refuse, with a message that says why, a call that
   gives both ``every_s`` and ``buckets``, one that gives ``at`` with any
   argument of buckets, and one that would give more than 1000 buckets, the last
   with the smallest step that would give at most 1000, and shall not cut the
   number of buckets to the cap (a call that asks for more points than the cap of
   ``max_points`` is still cut, :need:`REQ_LIB_MCP_SMALL`).

.. req:: Tool read_logs
   :id: REQ_LIB_MCP_READ_LOGS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   The tool ``read_logs`` shall give the log records of a range of time with their
   time, path, level and message, optionally only of some paths, at or above a
   level, or whose message matches a regular expression. It shall give 50 records
   by default and at most 500. An answer that leaves records out shall carry a
   cursor; a call with that cursor shall go on after the last record given. Every
   record shall be given exactly once, also when several share a time, and the
   last page shall carry no cursor.

.. req:: Say what a recording is needed for
   :id: REQ_LIB_MCP_NEEDS_RECORDING
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT
   :rationale: While not recording the session keeps the latest value of each
      trace and no samples or log records (:need:`REQ_LIB_INGEST_LATEST`), so
      the data of a window and a trigger need a recording, and blip invokes an
      action only while recording. The agent must be told, not left with an
      empty answer.

   The tools ``invoke`` and ``wait`` shall refuse while the session does not
   record, with a message that says to call ``record`` first. The tools that
   read, when connected and there is nothing to read because nothing is
   recorded, shall say that nothing is recorded and to call ``record``. The
   server shall not start recording on its own.

.. req:: Tool invoke
   :id: REQ_LIB_MCP_INVOKE
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_CONTROL, STK_AGENT
   :rationale: An action acts on real hardware. As blip asks the user before it
      sends an action that needs confirmation (:need:`REQ_CTRL_SAFE`), the agent
      must say in the call that it knows.

   The tool ``invoke`` shall send an announced action, named by its path and,
   when several sources announce it, its source, with the arguments of the call,
   and answer with the outcome: accepted, rejected with the reason the target
   gives, or unanswered when the target has not answered within a time that the
   call may set, 5 s by default. It shall send nothing, and say why, for an action
   that needs confirmation unless the call carries ``confirmed: true``, for an
   action that is disabled, with its reason. It shall send an action only when
   called.

.. req:: Tool wait
   :id: REQ_LIB_MCP_WAIT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT
   :rationale: The agent waits for the target to do something instead of reading
      its data again and again.

   The tool ``wait`` shall block until a condition of :doc:`triggers` holds in the
   data that arrives from the time of the call on, or the timeout of the call
   runs out, at most 600 s: a longer timeout shall be cut to it. On a hit it shall
   answer with its time and a small window around it: for a trace, the samples
   from ``before_s`` before the hit (1 s by default) to the newest sample,
   thinned as ``read_trace`` does; for a log record, the record and up to 10
   records before it. On a timeout it shall answer that there was no hit. While it
   waits it shall send the client a progress notification every 10 s, if the
   client asked for progress.

.. req:: A pending call blocks no other
   :id: REQ_LIB_MCP_PENDING
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   While a ``wait``, an ``invoke`` or a ``connect`` is not answered yet, the
   server shall answer the other calls. A call that the client cancels, or whose
   client is gone, shall be dropped and what it waited for stop.

.. req:: Tool record
   :id: REQ_LIB_MCP_RECORD
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT, STK_REVIEW

   The tool ``record`` shall start recording, which clears the data held, as the
   Record button of blip does, or stop it. When it stops recording and the call
   gives a path, it shall save what was recorded to that file as a recording file
   (:need:`REQ_FILE_VERSION`) and answer with the path and the number of messages
   in it.

.. req:: Tool open_recording
   :id: REQ_LIB_MCP_OPEN
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT, STK_REVIEW

   The tool ``open_recording`` shall open a recording file, replacing the data and
   closing the connections, as Open does in blip, and answer with the number of
   messages, the time span and the problem of a file that was cut or unreadable
   in part (:need:`REQ_FILE_UNREADABLE`). A file that is not a recording shall
   be refused with the reason, and nothing change.

.. req:: Tool write_layout
   :id: REQ_LIB_MCP_LAYOUT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT, STK_REVIEW
   :rationale: The user opens what the agent collected in blip: the recording
      holds the data, the layout the views of it. Importing the file must not
      replace a preset the user keeps, so the default name has the date and time.

   The tool ``write_layout`` shall write a presets file of version 3
   (:need:`REQ_FILE_PRESETS_V3`) with one preset, whose layout holds the views of
   the call: each of the type plot, states, table, XY, distribution, heatmap, log
   table or actions, with an optional name and the paths it shows, arranged as
   tabs, rows or columns, and whose connections are those of the session. The
   preset shall have the name the call gives, or "blip-mcp" and the date and time.
   blip shall import the file as any presets file (:need:`REQ_FILE_PRESETS`) and
   show the views with their paths. The server shall write it without a GUI and
   without the workbench. A file written by a call goes to the host of the server,
   which is not the host of the client when it runs over HTTP.
