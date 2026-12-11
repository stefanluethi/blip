MCP server
==========

The tools, arguments and results of ``blip-mcp``, and its options. The guide is
:doc:`/mcp/index`. A test (``outpost/tests/test_docs.py``) fails when a tool or an
option of ``blip-mcp`` is missing on this page.

Conventions
-----------

* An answer is JSON, as the structured content of the result. A refusal is a
  result marked as an error with a sentence that says what is wrong and what to
  do, e.g. *Not recording: call `record` with `on: true` first, ...*. An argument
  that is missing, of the wrong type or unknown is refused: *Bad arguments for
  <tool>: ...*. An unknown tool is refused and the answer lists the tools.
* **Times** are seconds since the origin of the data, as a number. ``status``
  gives the origin in ``origin_ns`` and what its timestamps count from. A range
  ``from`` .. ``to`` includes ``to``. Both default to the start and the end of the
  data.
* **Caps.** A number outside its bounds is moved to the bound, and the answer
  gets ``"notes": ["max_points 5000 cut to 1000"]`` (*raised to* below the
  minimum). Without a cut, there are no ``notes``.

  .. list-table::
     :header-rows: 1
     :widths: 30 20 20 30

     * - Argument
       - Default
       - Bounds
       - Tools
     * - ``max_points``
       - 100
       - 4 to 1000
       - ``read_trace``, ``wait``
     * - ``limit``
       - 100
       - 1 to 500
       - ``list``
     * - ``limit``
       - 50
       - 1 to 500
       - ``read_logs``
     * - ``timeout_s``
       - 5
       - 0 to 600
       - ``invoke``
     * - ``timeout_s``
       - required
       - 0 to 600
       - ``wait``
     * - ``before_s``
       - 1
       - 0 and up
       - ``wait``

* **Needs a recording.** ``invoke`` and ``wait`` refuse while blip-mcp is not
  recording. ``read_trace`` and ``read_logs`` refuse while a connection is open,
  nothing is recording and no sample was kept; after ``record`` stopped, the data
  can be read. ``list`` answers anyway and adds a note.
* **Paths** are those of the traces, e.g. ``motor.speed_rpm`` for a field of a
  record and ``imu.acc[0]`` for an element of an array.
* **Log levels** are ``trace``, ``debug``, ``info``, ``warn`` and ``error``, in
  that order of severity, written in lowercase.
* **A call that waits** (``connect``, ``invoke``, ``wait``) does not block the
  others. When the client sends a progress token, ``blip-mcp`` notifies every
  10 s.

status
------

No arguments. Result:

.. list-table::
   :widths: 22 78

   * - ``recording``
     - Whether samples are kept.
   * - ``unsaved``
     - Whether the data was not saved yet.
   * - ``connections``
     - ``name``, ``url`` and ``open`` of each connection.
   * - ``span``
     - ``[first, last]`` time of the data, or ``null`` without data.
   * - ``origin_ns``
     - The origin as nanoseconds, in a string.
   * - ``time_base``
     - What the timestamps count from: ``epoch`` (1970) or ``boot``; ``null``
       without data.

connect
-------

Connects to a target or an outpost and answers when the connection is open, or
fails within 5 s.

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``url``
     - text
     - The WebSocket address, e.g. ``ws://127.0.0.1:3000/ws/outpost``.
   * - ``name``
     - text, optional
     - The name of the connection, the last part of the address by default. A
       name in use is refused.

Result: ``{"name": ...}``. Data is kept only while recording.

disconnect
----------

``name``: the connection to close, see ``status``. Result: ``{}``.

list
----

Lists what the targets announced, in the order traces, log paths, actions, in
pages.

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``kind``
     - ``traces``, ``logs`` or ``actions``, optional
     - Only that kind.
   * - ``prefix``
     - text, optional
     - Only paths that start with it.
   * - ``limit``
     - integer, optional
     - Entries in the page, see the caps.
   * - ``cursor``
     - text, optional
     - The ``next_cursor`` of the answer before.

Result: ``traces`` (``path``, ``kind``, ``samples``, and ``unit``, ``labels`` and
``expected`` when the target gave them), ``logs`` (``path``, ``records``) and
``actions`` (the descriptor as announced, see :doc:`/reference/protocol`, with
the ``source`` that announced it), the lists of the kinds asked for;
``next_cursor`` when there are more; ``notes``. A trace that the target declared
with metadata and that has no sample yet has ``samples`` 0 and no ``kind``.

read_trace
----------

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``path``
     - text
     - The trace. An array is refused: read an element.
   * - ``from``, ``to``
     - seconds, optional
     - The range.
   * - ``max_points``
     - integer, optional
     - See the caps.
   * - ``at``
     - seconds, optional
     - Instead of a range: the value current at that time. With ``from``,
       ``to`` or any argument below it is refused.
   * - ``every_s``
     - seconds, optional
     - Buckets of this many seconds, each from a whole multiple of it since the
       origin on (the first starts at ``from``). Not with ``buckets``.
   * - ``buckets``
     - integer, optional
     - This many buckets of equal length across the range, 1 to 1000. Not with
       ``every_s``.
   * - ``aggregates``
     - list of names, optional
     - What each bucket gives, see below. ``count``, ``min``, ``max`` and
       ``mean`` by default.
   * - ``quantiles``
     - list of numbers, optional
     - Quantiles from 0 to 1, each given by every bucket as ``p50``, ``p99``,
       ``p99.9``.
   * - ``fill``
     - ``none``, ``null`` or ``previous``, optional
     - What a bucket without samples gives. ``none`` (the default) leaves it
       out, ``null`` keeps it with ``null`` for each aggregate and ``previous``
       gives the last sample before it, with its own time and a ``count`` of 0.

Without ``every_s``, ``buckets``, ``aggregates``, ``quantiles`` and ``fill``,
the result of a range of a **numeric trace** is ``path``, ``samples`` (in the
range, those without a value too), ``points`` (``[t, value]``, ``null`` for a
gap) and ``thinned``, whether ``points`` has fewer than ``samples``. The points
are the samples themselves when there are at most ``max_points``, else the
first, lowest, highest and last sample of each of ``max_points / 5`` parts of
the time, with a ``null`` point where a part has a gap, as the plot draws.
Open ends of the range are those of the data. For a **bool, a trace with labels
or a text**: ``changes`` (``[t, value]`` where the value differs from the one
before, a label for a labelled number), at most ``max_points``, ``more`` and,
when true, ``next_from``, the time to read on from. With ``at``: ``path``, ``t``
of the sample and its ``value``; refused if the trace starts later. A trace
without values, e.g. a declared one, answers with no samples, not with an
error.

With any of ``every_s``, ``buckets``, ``aggregates``, ``quantiles`` or ``fill``
the store answers with buckets, whatever the kind of the trace, and
``max_points`` does not apply. A range without ``every_s`` and ``buckets`` is
one bucket. The result is ``path``, ``samples``, ``every_s`` (the length of a
bucket, left out for a range of one bucket) and ``buckets``, each with ``t``,
its start in seconds, and one entry per aggregate and quantile:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Name
     - Value of the bucket
   * - ``count``
     - How many samples with a value there are.
   * - ``first``, ``last``, ``min``, ``max``
     - ``[t, value]`` of that sample, with its own time. Of equal values the
       first is ``min`` and ``max``.
   * - ``mean``, ``rms``, ``stddev``
     - Each sample counts once, as in InfluxDB.
   * - ``mean_time``, ``rms_time``, ``stddev_time``
     - Each value weighs by the time it holds until the next sample, as the
       stats of a plot do.
   * - ``p50``, ``p99``, ...
     - The quantile, as asked in ``quantiles``. It is an estimate: its rank is
       within 0.5 % of the one asked for, and 0 and 1 give the exact lowest and
       highest value (``p0``, ``p100``).

A name without a value in a bucket is ``null``.

The call is refused, with a sentence that says what to change, for ``every_s``
together with ``buckets``, for an ``every_s`` under a nanosecond, for a
quantile outside 0 to 1, and for more than 1000 buckets: the answer then names
the smallest ``every_s`` that gives at most 1000, as a smaller step would
answer another question than the one asked. An array is refused, as before.

read_logs
---------

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``from``, ``to``
     - seconds, optional
     - The range.
   * - ``paths``
     - list of text, optional
     - Only these log paths, else all.
   * - ``min_level``
     - level, optional
     - This level or more severe.
   * - ``pattern``
     - text, optional
     - A regular expression the message matches; case sensitive unless it starts
       with ``(?i)``.
   * - ``limit``
     - integer, optional
     - See the caps.
   * - ``cursor``
     - text, optional
     - The ``next_cursor`` of the answer before.

Result: ``records`` in time order (``t``, ``path``, ``level``, ``message``),
``next_cursor`` when more records follow; ``notes``. Each record is given
exactly once, also when several share a time.

invoke
------

Carries out an action of a target and waits for its answer. Needs a recording.

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``action``
     - text
     - The path of the action, see ``list``.
   * - ``source``
     - text, optional
     - The connection that announced it, needed when several did.
   * - ``args``
     - object, optional
     - The value of each parameter by name; all are needed and no other is
       allowed. An integer is accepted for a float.
   * - ``confirmed``
     - bool, optional
     - ``true`` to carry out an action that asks for confirmation; else it is
       refused.
   * - ``timeout_s``
     - seconds, optional
     - How long to wait for the answer, see the caps.

Result: ``{"outcome": "accepted"}``, ``{"outcome": "rejected", "reason": ...}``
or ``{"outcome": "unanswered"}`` after ``timeout_s``; ``notes``. It is refused if
the action is unknown, disabled (with the reason the target gave), asks for
confirmation, or is announced by several connections without ``source``, if
a value is missing, unknown or does not fit, and if its connection is not open.

wait
----

Blocks until a condition holds for data that arrives from the time of the call, or
``timeout_s`` passes. Needs a recording: a pending ``wait`` ends with the
not-recording error when recording is switched off.

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``condition``
     - object
     - One of the conditions below.
   * - ``timeout_s``
     - seconds
     - How long to wait at most, see the caps.
   * - ``before_s``
     - seconds, optional
     - The part of a trace before the hit that the window holds.
   * - ``max_points``
     - integer, optional
     - The points of the window of a trace, see the caps.

Result: ``{"hit": false}`` after the timeout, else ``{"hit": true, "t": ...,
"window": ...}``; ``notes``. The window of a trace condition is the answer of
``read_trace`` for the range from ``before_s`` before the hit up to the newest
data; the window of a log condition is ``{"records": [...]}``, the 11 newest
records at or before the hit, of the path of the condition or of all paths,
whatever they say.

Conditions
~~~~~~~~~~

Written as an object with one key:

``{"crosses": {"path": ..., "level": ..., "edge": "rising" | "falling"}}``
   The numeric trace goes from below the level to the level or above (``rising``)
   or from above to at or below (``falling``). The value at the call is the one it
   starts from. A gap is skipped.

``{"equals": {"path": ..., "state": ...}}``
   The trace holds the state: a bool, a number or a text. A text matches a text
   sample, or the label of a number, e.g. ``"running"``. If the newest value
   holds it at the call, the wait hits at once.

``{"log": {"pattern": ..., "path": ..., "min_level": ...}}``
   A log record whose message matches the regular expression (as in
   ``read_logs``), of ``path`` and of ``min_level`` or more severe if given. A
   pattern that is no regular expression is refused at once.

record
------

Starts or stops recording.

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``on``
     - bool
     - ``true`` starts: **the data kept so far is dropped, saved or not**. It is
       refused without a connection. ``false`` stops; the data stays for reading.
   * - ``path``
     - text, optional
     - With ``on: false``: the file to save the recording to, on the host of the
       server, overwritten if it exists.

Result: ``{"recording": true}`` or ``{"recording": false, "messages": ...}``, and
``"path"`` when saved.

open_recording
--------------

``path``: a recording file on the host of the server. It replaces the data
and **closes all connections**. Result: ``messages``, ``span`` (as in
``status``) and ``problem`` if the file was cut off or damaged and was read as
far as it goes.

write_layout
------------

Writes a presets file with one preset for the user, on the host of the server.

.. list-table::
   :header-rows: 1
   :widths: 18 12 70

   * - Argument
     - Type
     - Meaning
   * - ``path``
     - text
     - The file, overwritten if it exists.
   * - ``preset``
     - text, optional
     - The name of the preset; ``blip-mcp`` and the date and time by default.
   * - ``views``
     - list
     - At least one view: ``type`` (``plot``, ``states``, ``table``, ``xy``,
       ``distribution``, ``heatmap``, ``logs`` or ``actions``), ``paths`` (the
       traces; the log paths of ``logs``; the action paths of ``actions``) and
       optionally ``name`` (the type by default, *Plot*, *States*, *Table*,
       *XY*, ...).
   * - ``arrange``
     - ``tabs``, ``rows`` or ``columns``, optional
     - How several views sit: ``tabs`` (default), one above the other, or side
       by side. One view is the layout itself.

Result: ``{"path": ..., "preset": ...}``. The file is of version 3 (see
:doc:`/reference/files`) and holds the connections of the session, by name and
address, as blip lists them without opening them. Open it with ``blip --layout``
or **Presets › Import presets**.

blip-mcp command line
---------------------

``blip-mcp --help`` prints the same.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Option
     - Description
   * - ``--connect <url>``
     - Connects to a target or an outpost at the start; may be given several
       times. A connection that cannot be made ends the start with status 2.
   * - ``--http <addr>``
     - Serves HTTP at ``http://<addr>/mcp`` instead of standard input and
       output. Needs ``BLIP_MCP_TOKEN``. The address is that of one interface,
       e.g. ``127.0.0.1:8765``; ``0.0.0.0`` and ``[::]`` are refused.
   * - ``--help``
     - Prints the options.

``BLIP_MCP_TOKEN``
   The token of the HTTP clients, sent as ``Authorization: Bearer <token>``.
   Required with ``--http``, not empty. Not read without it.

Without ``--http``, MCP runs on standard input and output and ``blip-mcp`` ends
when standard input does; the log goes to standard error (``RUST_LOG``). An
unknown option or a bad address ends it with status 2 and the help. HTTP is
plain, without TLS, see :ref:`mcp-http`.

blip options
------------

The native ``blip`` takes two options to show what an agent collected, see
:doc:`/blip/files`; the web app takes none.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Option
     - Description
   * - ``--layout <file>``
     - Imports the presets of the file, a presets file of any version blip reads,
       without the dialog of the import, replacing a preset of the same name, and
       makes its first preset the active one.
   * - ``--recording <file>``
     - Opens the recording as **Open recording** does.

Either or both. An unknown option, an option without a file, a file that cannot
be read, a presets file that is none and a recording that is none are told on
standard error with status 2, before a window opens.
