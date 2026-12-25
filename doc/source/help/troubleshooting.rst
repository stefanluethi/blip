Troubleshooting
===============

The common problems, by what you see. The messages are quoted as blip and the
outpost write them; … stands for the parts that vary.

Where the messages are
----------------------

blip
   Errors show as notices in the bottom right of the views, and the reason of
   a failed connection when you hover its red dot. Problems with the data,
   e.g. a value of the wrong type, are written to blip's log: in the web app
   to the console of the browser (developer tools), in the native app to the
   terminal when started with ``RUST_LOG=warn``::

      RUST_LOG=warn target/release/blip

outpost
   Warnings and errors go to the terminal of the script or the
   ``blip-outpost`` command. ``blip-outpost`` also logs each blip that connects;
   ``--verbose`` adds debug output. In a script of your own, the info messages
   show with ``logging.basicConfig(level=logging.INFO)``.

blip does not connect
---------------------

The dot of the connection turns red, with *Cannot connect to ws://…: …*.

The outpost is not running, or listens elsewhere
   An outpost logs where it serves when it starts, e.g. *Serving blip on
   ws://127.0.0.1:3000/ws/outpost*. Make the address of the connection
   the same, see :doc:`/blip/connecting`.

The path differs
   The outpost logs *Connection rejected: Path '…' does not match expected
   '…'*. Use the path of ``--ws-path`` (``/ws/outpost`` by default) in the
   address, or ``/``.

blip runs on another machine
   An outpost serves only its own machine by default (``127.0.0.1``). Start it
   with ``--ws-host 0.0.0.0``, or ``start(host="0.0.0.0")`` in a script, and
   read :doc:`/help/limits` first. A firewall may block the port too.

The web app is served over ``https``
   The hosted web app cannot open ``ws://`` connections to other machines;
   browsers block them. Use the native app, serve the web app over ``http``,
   or put the outpost behind ``wss://``, see :doc:`/start/installation`.

The connection breaks
---------------------

*The connection to ws://… broke: …* or *ws://… closed the connection*: the
outpost stopped, or the network went away. Connect again once it is back. While
recording, a connection that broke can be connected again and the recording goes
on; the others cannot be changed until you stop recording.

Connected, but nothing shows
----------------------------

The chip in the menu bar shows the messages received per second. If it counts
but the views stay empty:

Not recording
   blip keeps values and log records only while **Record** is on. Start it,
   see :doc:`/blip/time`.

The view shows nothing
   A view shows the traces checked for it. Select the view and check traces in
   the **Traces, actions and logs** tree, see :doc:`/blip/traces`.

The window is elsewhere
   Paused, the window stays where it was. Press **Live** to follow the newest
   data.

If the chip shows no messages, the target sends nothing the outpost passes on:
see the log of the outpost.

A trace is missing or stops
---------------------------

blip's log has *…: dropped a value, … (further ones are dropped silently)*.
The first value of a path sets its kind, and the first record its fields:

* *a record cannot become …*, *a … trace cannot become a record* -- a path
  got a value of another kind than before. Keep the kind of a path the same,
  or send the other kind to a path of its own.
* *its fields are not those of the first record at the path* -- a record got
  other fields than the first one at its path. Send records of one path with
  the same fields, or ``null`` for a field without a value.
* *another trace has the path of a field*, *a field of a record has the
  path* -- a path is both a trace and a field of a record, e.g. ``imu.acc``
  sent as a value and as the field ``acc`` of the record ``imu``. Rename one.

*…: dropped a value older than the newest 65536, e.g. from a clock behind the
others sending to the path* -- two sources send to the same path, one with a
clock far behind. Send to different paths, or set the clocks alike.

Times look wrong
----------------

Times show as ``0:01:23.456`` instead of a time of day
   Without a ``Hello`` that names the clock, blip shows timestamps before 2001
   as time since boot. That is right for a target that counts its uptime. A
   target that means the time of day sends nanoseconds since 1970: a timestamp
   in milliseconds or microseconds is too small, and shows as time since boot.
   Send the clock in the ``Hello`` (``clock="epoch"``) so blip need not guess; the
   connection shows it, see :doc:`/blip/connecting`.

All values of a sonde queue are at 0
   The queue has no clock. Pass one to the queue, see :doc:`/sonde/index`.

Two targets do not line up
   Each target stamps its own samples. Targets that send their uptime line up
   only as far as they were started at the same time. Send the time of day
   from both, or let a script stamp the values as they arrive:
   ``value`` without ``timestamp_ns`` uses the time of the PC, unless
   the outpost passes a target through or translates it, which gives them the
   time of that target.

Samples are dropped for their time base
   blip shows one time base, that of the first sample. A sample of the other
   one, e.g. at the time of day while the target sends its uptime, is dropped
   with a warning. Send all samples in one time base, or clear the data to
   start with another. If connections declare different clocks in their
   ``Hello``, blip warns once and keeps the time of day: it removes the data of
   the uptime it already has and drops the later. To record the uptime,
   disconnect the one with the time of day and record again.

*Dropped a malformed block of samples from …*
   A ``Samples`` message is not well formed: neither or both of a period and
   timestamps, lists of different lengths, or times beyond 2\ :sup:`64` ns. Only
   that block is dropped. Fix the sender, see :doc:`/reference/protocol`.

*… sends protocol N, blip reads up to 1*
   The target speaks a newer protocol than this blip. blip reads on and shows
   what it knows; update blip to see all of it.

The data after a restart of the target is shifted
   When a target restarts and its uptime starts over, the outpost shifts the
   timestamps of the new run to follow the ones before, and logs a warning, so
   the two runs do not overlap.

The outpost drops messages
--------------------------

*Client … does not keep up, dropping messages*, later *Dropped … messages for
client …*: blip took the messages slower than the outpost sent them, and the
queue of that blip (10 000 messages) was full. Show fewer views or traces, send
less often, or call ``drain()`` in the script to slow it to blip instead, see
:doc:`/outpost/index`.

*Dropping … bytes that are no messages (…)*, *Dropping … bytes of an incomplete
message …*, *Dropping … bytes of a message that does not end …* (``tcp``,
``udp``): the target sends something that is not blip messages in CBOR, or
cuts them up. Over UDP each datagram must hold whole messages; send each batch
of sonde whole. See :doc:`/reference/outpost-cli`.

protobuf targets
----------------

*Nothing from ws://… for 5 s, connecting again in 3 s*
   The target sent nothing for ``--idle-timeout`` seconds. Check that it
   sends, or raise the timeout (``0`` waits forever).
*… holds no message of kind KIND_INVOKE, so there are no actions*
   The ``--downlink`` message has no oneof of actions; see the rules in
   :doc:`/reference/outpost-cli`.
*Action '…': parameter '…' has an unsupported type, the action is left out*
   Parameters are integers, floats, bools, strings and enums.

Files
-----

*… is no blip recording or presets file*
   blip tells recordings and presets files apart by their contents; the file
   is neither, or damaged.
*… is no blip presets file: …*
   The file has a version but does not read as presets, e.g. it was edited by
   hand. The message tells where it went wrong.
*… is a layout file of an earlier version of blip, which presets replace*
   Layout files of the development versions before presets are no longer
   opened. Arrange the views again and export them as a preset, see
   :doc:`/blip/presets`.
*… holds presets of a newer version of blip*
   The presets were exported by a newer blip. Update blip, see
   :doc:`/reference/files`.
*… holds no presets*, *… holds a preset without a name*, *… holds two presets named …*
   Each preset in a file needs a name, and the names differ. Fix the file,
   e.g. one that was generated.
*… is not imported while a dialog of the presets is open*
   A presets file was dropped while renaming, deleting, exporting or importing.
   Close the dialog and drop the file again.
*The kept presets are of a newer version of blip: …*
   A newer blip kept its presets in the same place, e.g. another build served
   from the same address. This blip shows the default preset and leaves the
   kept presets as they are, so changes to presets are not kept. Use the newer
   blip, or export the presets from it and import them here.
*The kept presets … : blip starts with the default preset and keeps the unread presets aside*
   The kept presets are damaged. blip starts afresh and keeps the damaged
   ones in its storage under ``unread presets``, e.g. to recover them by hand.
   When the notice ends with *in app.ron.unread*, the whole file of the native
   blip was damaged, e.g. as the power went while it was written. It is kept
   under that name in the folder of blip: ``~/.local/share/blip`` on Linux,
   ``~/Library/Application Support/blip`` on macOS and ``%APPDATA%\blip\data``
   on Windows.
*… was opened up to message …, …*
   The recording ends in the middle of a message, e.g. as the outpost was
   killed while recording. blip shows what it holds up to there.
*Opening … was cancelled by connecting*
   Connecting while a recording is read stops reading it. Disconnect and open
   it again.

The outpost's ``replay`` warns *… is cut off*, *… is damaged* or *… ends with a
message that cannot be read: …* for the same reasons, and replays the messages
before. It refuses *… has version …, the outpost reads up to …*: a newer
recording.

Actions
-------

An action that is rejected or disabled shows the reason below it in the
actions view, if the target gives one; an invocation the target does not answer
within five seconds counts as unanswered. An action is also disabled while its
connection is not connected. See :doc:`/blip/actions`.

blip-mcp
--------

*Not recording: call `record` with `on: true` first*, *Nothing is recorded: …*
   ``invoke``, ``wait`` and the reads need a recording, as blip keeps data only
   while recording. Call ``connect``, then ``record`` with ``on: true``.
*Nothing to record: call `connect` first.*
   ``record`` needs an open connection.
*Cannot connect to …* or *… did not answer within 5 s*
   The address is wrong or the outpost does not run. Check it with blip, see
   :doc:`/blip/connecting`.
*… asks for confirmation: call again with `confirmed: true`*
   The action is marked ``confirm``. Call again with ``confirmed: true`` if the
   user agrees.
A ``wait`` answers ``hit: false``
   The condition did not hold within ``timeout_s`` in the data that arrived
   after the call. Data that came earlier is not looked at: read it with
   ``read_trace`` and ``read_logs``, or wait with a condition that stays true.
The client times out on a ``wait``
   Keep ``timeout_s`` below the timeout of the client; ``blip-mcp`` sends a
   progress notification every 10 s.
``blip-mcp`` says *--http needs the token …* or *binding to all interfaces is refused*
   Set ``BLIP_MCP_TOKEN`` and give the address of one interface, e.g.
   ``127.0.0.1:8765``. See :ref:`mcp-http`.
HTTP answers 401 or 403
   401: the ``Authorization: Bearer`` header is missing or has another token.
   403: the ``Origin`` or ``Host`` is not that of the address ``blip-mcp``
   serves; through an SSH tunnel use ``127.0.0.1`` and the local port. Over HTTP
   on an address that is not loopback, use the IP address the server was bound
   to: a DNS name is refused with 403 by the ``Host`` check.
blip does not start with ``--layout`` or ``--recording``
   It says why on standard error and exits with status 2: an unknown option, a
   file it cannot read, or a file of the wrong kind. See :doc:`/blip/files`.

Still stuck
-----------

Open an issue at https://github.com/stefanluethi/blip/issues with what you see,
the messages of blip and the outpost, and, if you can, a recording.
