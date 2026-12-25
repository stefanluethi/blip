outpost internals
=================

How the outpost is built, for those who change it. How to use it is in
:doc:`index`.

The outpost is the Python library ``blip-outpost``, imported as
``blip_outpost`` (``outpost/src/blip_outpost``), managed with uv. The user's
script owns the link to the target and calls the library: it sends what it
decodes and declares its actions as functions. The public API is exported by
``blip_outpost/__init__.py``; everything else is internal. The outpost runs on
``asyncio`` with the ``websockets`` and ``cbor2`` libraries, in a thread of its
own or in the event loop of the script. The examples live next to it in
``outpost/examples`` and are not part of the library.

Structure
---------

.. figure:: /diagrams/outpost-architecture.drawio.svg
   :target: ../_images/outpost-architecture.drawio.svg
   :class: diagram
   :alt: The user's script, or the command line with the passthrough and the
         replay, talks to the target and uses the Outpost; its send functions
         pass messages to the server's broadcast, which writes the recording
         and queues the messages per blip client; invocations from blip are
         decoded, carried out by the outpost's actions and answered.

   Inside the outpost.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Module
     - Responsibility
   * - ``__init__.py``
     - The public API, and functions that use one ``Outpost`` of the program:
       ``start``, ``value``, ``get_tracer``, ``action``, … for scripts that
       need only one.
   * - ``outpost.py``
     - ``Outpost``: serves from a thread of its own (``start``) or from the
       running event loop (``async with``); ``value``, ``series``, ``unit``,
       ``metadata`` (unit, description, labels and range of a trace, merged per
       path), ``log`` and ``send`` from any thread, and ``batch``, which collects what
       a thread sends and hands it over at once; the tracers of
       ``get_tracer``; the ``actions`` and the ``action`` decorator and
       ``register``; ``drain`` and ``wait_for_client``; ``on_invoke`` to carry
       out invocations in place of the actions.
   * - ``tracer.py``
     - ``Tracer``: adds its name to the paths, also of its log
       records, and sends with its outpost. ``LogHandler``: a handler of
       Python's ``logging`` that sends the records.
   * - ``records.py``
     - The metadata of the fields of dataclass records, from ``Unit``,
       ``Description``, ``Labels`` and ``Range`` in their annotations.
   * - ``actions.py``
     - ``Range``, ``Unit``, ``ActionError`` and ``Actions``: derives the
       parameters of an action from the signature, converts and checks
       arguments, and runs the invocations of each action one after another
       behind a lock.
   * - ``server.py``
     - ``OutpostServer``: the WebSocket server, the broadcast to all clients,
       the cache of units and actions, and carrying out invocations.
   * - ``proto.py``
     - The wire types mirrored from the Rust ``blip-proto`` crate, CBOR encoding,
       splitting CBOR sequences and decoding requests.
   * - ``recording.py``
     - ``RecordingWriter`` and ``read_frames`` for recording files.
   * - ``passthrough.py``, ``replay.py``
     - ``SocketPassthrough`` (TCP/UDP) and ``Replay``, which use an
       ``Outpost`` as a script of the user does.
   * - ``main.py``
     - The ``blip-outpost`` command line (``click``): ``tcp``, ``udp`` and
       ``replay``, serving until interrupted.
   * - ``timing.py``
     - ``sleep_until``, for asyncio code that samples at a steady rate.
   * - ``../examples/``
     - Not in the library: ``minimal`` (blocking code, the module functions),
       ``simulator`` (asyncio, actions as methods, trace metadata, blocks of samples, also the reference) and
       ``fast`` (the stress test, encoding its messages from templates).

Threads
-------

``start`` runs a new event loop in a daemon thread, which serves until
``stop``; ``stop`` is also registered with ``atexit``, so the recording is
finished when the script just ends. An async action that calls ``stop`` runs in
that thread and cannot wait for it: the next ``wait`` or ``stop`` of another
thread, or the one at exit, does. ``async with`` serves from the running event
loop instead, without a thread.

The ``Hello`` is built by the server's ``hello`` callback in the event loop
when a client connects, so ``name`` and ``clock`` may be changed from any
thread; a change reaches later clients only.

``send_*`` may be called from any thread. Called in the thread of the event
loop, or while the outpost does not serve, the message goes straight to the
server's ``broadcast``. From another thread it is appended to a queue
(``collections.deque``), and a flush is scheduled in the event loop with
``call_soon_threadsafe`` -- once for all messages queued until it runs, so a
script sending in a tight loop does not wake the loop per message. A flush
passes on for 0.1 s at most and schedules the next, so the loop gets to send to
blip while threads send without a pause, and the queue of a blip that does not
keep up fills, so that it loses messages and does not fall behind. What threads
send faster than the loop passes it on waits in the queue between them, which
has no limit. The messages keep the order
in which they were sent: one sent in the event loop, and the result of an
action, go after a flush of all that waits.

Actions run in the event loop if they are ``async`` functions, else with
``asyncio.to_thread``, so a blocking action does not hold up the outpost.
``Actions`` guards its registry with a lock, so actions may be changed from
any thread, also from an action.

Message flow
------------

* ``series`` sends a block of samples of one trace as one ``Samples`` message,
  with a first timestamp and a period (an integral ``period_ns``) or a list of
  timestamps; nothing for no values. ``send`` encodes a ``Message`` (or splits bytes of complete messages, a CBOR
  sequence, dropping what is no CBOR and going on with the next message) and hands one message at a time to the
  server's ``broadcast``.
* ``broadcast`` drops ``ActionResult`` messages sent by the script (their ids
  are not those of any blip), keeps the latest ``Actions`` message and the
  latest ``TraceMetadata`` of each path (or ``ValueMetadata``, the name before
  protocol version 3, which is read and forwarded unchanged) and the latest
  ``Hello`` for blips connecting later, writes the
  message to the recording, and queues it for each client. While the outpost
  does not serve, only the cache is updated.
* Each client has its own queue and a sender task, so a slow blip neither holds
  up the script nor the other blips; when 10 000 messages wait in it, further ones
  are dropped and counted in the log, but not metadata, ``Actions`` and
  ``ActionResult``, which are sent once and would be missing for good. The sender sends
  what is queued together, as a CBOR sequence in frames of up to 64 KiB, so a
  busy target does not cost a frame per message; a client connecting with
  ``?batch=0`` after the path gets one message per frame.
* ``drain`` waits until the queue of every client is at most half full; a
  script sending faster than real time calls it now and then and loses no
  messages, as long as it sends fewer than half a queue in between.
* A connecting client is checked against the path, gets the ``Hello``, the
  cached metadata and the actions first, then everything broadcast from then
  on. The ``Hello`` is the latest one broadcast, e.g. of a passthrough target
  or one a script sent with ``send``, else the outpost's own: the hostname
  (or ``name``), the clock (``epoch`` or ``boot``) and the sender
  ``blip-outpost`` with its version, read when the client connects. A
  recording starts with the same messages. The passthrough, the replay and
  the protobuf link set ``send_hello`` to ``False``: the outpost does not know
  the clock of their timestamps, so it sends no ``Hello`` of its own until the
  target's arrives. A ``Hello`` is never retimed.

Invocations
-----------

Each binary frame from a blip is decoded as a ``Request``. The invocation runs
in a task of its own, so a slow action does not hold up the others:

#. ``on_invoke(path, args)`` if set, else ``Actions.invoke``, which looks the
   action up, rejects it if unknown or disabled, converts and checks each
   argument against its parameter, and calls the function under the action's
   lock -- the invocations of one action run one after another, in order.
#. The answer, ``ActionResult`` with ``Ok`` or ``Err`` and the reason, goes into
   the queue of the invoking client, in order with the broadcast messages.
   Nothing about the invocation is broadcast or recorded; a rejection only
   goes to the console log of the outpost.

The passthrough sets ``on_invoke`` to forward an ``Invoke`` request with an id
of its own to the target and accept once it is sent; the replay rejects every
invocation.

Changes to ``actions`` (add, remove, enable, disable) announce the whole list
again; ``register`` adds the methods of an object in a ``batch``, announced
once.

Socket passthrough
------------------

``SocketPassthrough`` connects to the target or listens for it. Over TCP it
reads the stream in chunks, keeps the start of an incomplete message until the
rest arrives (at most 16 MiB) and forwards each complete message; data that is
no CBOR is dropped up to the next message. That one is found by its first bytes,
the name of a known message, and must have the fields of it, as a part of the
damaged message may look like one. A message whose length is damaged does not end; it
is given up once two known messages follow one another in it. TCP keepalive
ends a connection whose target vanished without closing it. Over UDP each
datagram is a CBOR sequence of complete messages; an invocation goes to where the
last one came from.

Target time
-----------

``TargetClock`` keeps the time of a target going forward: a timestamp is a
restart if it is more than a second behind the newest one, or at least 10 ms
behind and less than half of it (a run shorter than a second, e.g. in a crash
loop); after a new connection, if it is more than 100 ms behind (less is a
sample that was late); after a sequence number that started over, if it is
behind at all. From then on the outpost
adds an offset, so the new run continues at the newest time sent plus the time
since it arrived, and sends a warning to the log. The protobuf link maps each
timestamp field through it; the passthrough changes the timestamp of a
``Sample`` (or the old ``Value``, forwarded unchanged
otherwise) or ``Log`` in place (``retime``), wherever it is in the map; of a
``Samples`` block the one ``timestamp`` (the rest follow at the period) or each
entry of ``timestamps``, all by the shift of the first. Whether a block, or a
series of a protobuf message, is of a new run is judged by its last sample, as it
is sent once that was taken: its first may be seconds behind the newest timestamp.
After a new connection, a series that starts more than 100 ms before the end of
the last one of the same trace is of a new run too, e.g. of a target in a crash
loop that sends one series a run.
A timestamp 0
stays 0, and a block with an entry that is no unsigned integer stays as it is. It
forwards a frame unchanged until the first restart. It keeps a clock per host,
so that targets sending at once are not taken for restarts of each other.

The outpost does not time what a target sends with the time of its computer:
before the first timestamp of the target it drops, holds or skips what has no
timestamp of its own. While a link runs, ``Outpost.target_time`` gives what a
script sends without a timestamp the time of the target, and such messages
are dropped before it is known.

Recording and replay
--------------------

``RecordingWriter`` writes the version 3 header, the cached units and actions,
and then each broadcast message to a gzip file. The event loop only collects
the messages. A task of the server has a worker thread write and flush them
every second, so the file is readable up to then also if the process is killed.
Compressing in the event loop would make blip fall behind a script that sends
without a pause: Python lets the other thread run with each piece compressed.
An error while writing, e.g. of a full disk, is logged and ends the recording;
blip still gets the messages. ``read_frames``
reads versions 1 to 3, compressed or not, several gzip members, and stops where
the file is cut off or damaged. The replay sends the frames at the pace of their
timestamps (scaled by ``speed``), with ``drain_async`` after each, as many may be
due at once, and rewrites ``Actions`` messages to disabled ones.

Tests
-----

``outpost/tests`` covers the outpost as a script uses it (serving from a
thread, sending from other threads, the cache of units and actions), the
actions registry, the server (broadcast, ordering, answering, slow clients),
the socket passthrough, the recordings and the examples, with ``pytest`` and
``pytest-asyncio``::

   cd outpost && uv run pytest
