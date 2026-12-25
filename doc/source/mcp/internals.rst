blip-mcp internals
==================

How the MCP server is built, for those who change it. How to use it is in
:doc:`index`, its tools are in :doc:`/reference/mcp`. The requirements it
satisfies are on the architecture items :need:`ARCH_KIT_MCP`,
:need:`ARCH_KIT_TRIGGERS` and :need:`ARCH_MCP_CLI`.

Crates
------

* ``blip-kit`` has the server in the feature ``mcp`` (``kit/src/mcp``), native
  only, with the store and no ``widgets`` or ``workbench``. The triggers it waits
  with are in the store, ``kit/src/store/triggers.rs``, built whatever the
  features.
* ``blip-mcp`` (``mcp/``) is a binary on ``blip-kit`` with ``mcp`` and without
  default features, not published. ``check.sh`` fails if ``cargo tree`` lists
  ``egui`` or ``eframe`` for it or for ``blip-kit`` with ``mcp`` alone, and if
  ``blip-kit`` without ``mcp`` lists ``tokio`` or ``rmcp``.

One thread polls, one thread serves
-----------------------------------

The ``Session`` is not ``Send`` and the tools read and change it, so they run on
the thread that owns the session, the one that calls ``Server::poll``. The
``rmcp`` crate, which does the protocol, runs on a thread of its own with a
single-threaded ``tokio`` runtime that ``Server::new`` starts:

.. code-block:: text

   MCP client <-> rmcp (runtime thread) --channel--> Server::poll (loop thread) -> Session
                        ^ oneshot answer <-----------------+

* The handler of ``rmcp`` (``handler.rs``) gives the tools to the client, with the
  schema of the arguments. On a call it sends the tool, its arguments and a
  ``oneshot`` sender through a channel and awaits the receiver; a transport that
  ends sends ``Closed``.
* ``Server::poll(session, now)`` takes what arrived, runs the tools
  (``tools::run``) and answers with the ``oneshot``. A call that is not done yet,
  i.e. ``connect``, ``invoke`` and ``wait``, becomes a ``Pending`` with a deadline
  in the clock of the application, the ``now`` it passes, and is checked each
  ``poll`` (``tools::check``). Nothing blocks, so other calls are answered
  while a ``wait`` is open. A call whose client went away is dropped; a dropped
  ``connect`` also removes its source.
* ``Server::wait(timeout)`` blocks on the channel until a call, a wake-up or the
  nearest deadline, so the loop of ``blip-mcp`` sleeps without data. The function
  of ``Server::wake_up`` goes to the sources, e.g. ``WebSocket::connect``, so that
  data wakes the loop.
* While a call is open the handler sends a progress notification every 10 s to a
  client that gave a progress token.

The tools
---------

* The arguments of each tool are one structure with ``serde`` and ``schemars``
  (``deny_unknown_fields``); the same type gives the schema in the tool list and
  checks the call. A bad call is answered with ``Bad arguments for <tool>: ...``.
* ``tools.rs`` has the session tools, the pending calls and the list of tools;
  ``read.rs`` the reads, the caps (``limit``, which adds a note when it moves a
  number to a bound) and the conversion of times, seconds since the origin of the
  store.
* Answers are structured JSON; a refusal is a result with ``isError`` and a
  sentence that says what is wrong and what to do.
* ``read_trace`` and the window of ``wait`` read the store through its five
  reads (``at``, ``raw``, ``runs``, ``m4`` and ``scan``, see
  :doc:`/library/stores`) and keep no column. The samples of a range are counted
  by the ``m4`` of the whole range. The
  points of a numeric trace are the ``raw`` samples when they fit in
  ``max_points``, else the selectors first, min, max and last of ``max_points / 5``
  buckets, the ``M4`` the plot draws with, which keeps the extremes of each
  bucket and its gaps. The changes of a bool, label or text are its ``runs``
  with a limit, and ``at`` is the sample at or before the time.
* With ``every_s``, ``buckets``, ``aggregates``, ``quantiles`` or ``fill``,
  ``read_trace`` cuts the range into buckets: ``every_s`` is a ``Step`` at whole
  steps since the origin, ``buckets`` a ``Count``, neither the whole range. It
  reads the numbers of each bucket with one ``scan`` and computes the
  ``aggregates`` and ``quantiles`` (named ``p50``) with the maths of
  ``query/reduce.rs``, private to the crate, and the ``fill`` itself; each bucket
  becomes JSON by the names of the aggregates. More than 1000 buckets is refused, with the smallest
  step that fits, so that an agent is not answered another question than it
  asked.
* ``wait`` builds a ``Trigger`` from its condition at the newest time of the store
  and calls ``check`` on each ``poll``. A trigger reads only what arrived since
  its last check: it keeps, per watched path, the newest time it scanned and how
  many records or samples it saw at that time, as more of the same time may
  follow.
* ``invoke`` remembers the id of its invocation. The ``Invoker`` keeps the latest
  invocation of an action only, so a call whose invocation is no longer the latest
  is answered with an error.
* The tools use ``Session::sources`` (name, address, open) for ``status``,
  ``disconnect`` and ``open_recording``.

HTTP
----

``Server::serve_http`` refuses an empty token and an unspecified address before it
binds. ``hyper`` accepts each connection, a function compares the bearer token in
constant time and answers 401 with an empty body, and ``rmcp``'s streamable HTTP
service, in its stateless mode, serves ``/mcp`` and checks ``Origin`` and
``Host``. The origin allowed is that of the bound address; for an address that is
not loopback, so is the host.

blip-mcp
--------

``mcp/src/main.rs`` parses ``--connect`` and ``--http``, reads
``BLIP_MCP_TOKEN``, adds a ``WebSocket`` source per ``--connect`` (named by
``name_of`` of ``store::websocket``, labelled with the address, as blip's
connections are) and loops while a transport is open: ``Session::update``,
``Server::poll``, ``Server::wait`` of up to a second. Every failure at the start
is a message on standard error and exit status 2.

Tests
-----

``kit/src/mcp/tests.rs`` tests the tools on a session with a scripted source;
``mcp/tests/stdio.rs`` and ``http.rs`` run the built ``blip-mcp`` against a fake
target (``tests/common``) over standard input and output and over HTTP with a
raw client. The tests of the triggers are in ``kit/src/store/triggers/tests.rs``.
``outpost/tests/test_docs.py`` checks that the reference page lists every tool and
option.
