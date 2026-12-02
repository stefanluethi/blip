The MCP server
==============

The feature ``mcp`` of ``blip-kit`` is an `MCP <https://modelcontextprotocol.io>`_
server that an application owns: agents read its data, wait for conditions in it
and drive its targets through a fixed set of tools. ``blip-mcp`` is such an
application, a command without a window, see :doc:`/mcp/index`; the tools are
listed in :doc:`/reference/mcp`. The server is native only, needs ``websocket``
and no ``widgets``, so it works in an application without a GUI. An application
cannot add tools of its own.

.. code-block:: toml

   [dependencies]
   blip-kit = { version = "0.1", default-features = false, features = ["mcp"] }

Serving and polling
-------------------

An application creates a ``Server``, tells it where to serve and calls ``poll`` on
it with its session in the loop it has anyway. The tools read and change the
session, which is used from one thread only, so they run inside ``poll``; the
protocol runs on a thread of its own that ``Server::new`` starts.

.. code-block:: rust

   use blip_kit::mcp::Server;
   use blip_kit::store::session::Session;
   use std::time::{Duration, Instant};

   let mut server = Server::new("my-tool", env!("CARGO_PKG_VERSION"));
   server.serve_stdio(); // standard output is now the transport: print nothing there
   // or, with a token, on the address of one interface:
   // let bound = server.serve_http("127.0.0.1:8765".parse()?, &token)?;

   let mut session = Session::default();
   // a source you connect yourself wakes the loop when data arrives:
   // let socket = WebSocket::connect(&url, server.wake_up())?;
   let start = Instant::now();
   while server.is_open() {
       let now = start.elapsed().as_secs_f64();
       session.update(now);
       server.poll(&mut session, now);
       server.wait(Duration::from_secs(1));
   }

.. list-table::
   :header-rows: 1
   :widths: 32 68

   * - Function
     - What it does
   * - ``Server::new(name, version)``
     - Starts the thread of the runtime. It serves nothing yet; ``name`` and
       ``version`` are what the clients see.
   * - ``serve_stdio()``
     - Serves MCP on standard input and output until standard input ends. Nothing
       else may write to standard output.
   * - ``serve_http(addr, token)``
     - Serves MCP at ``http://addr/mcp`` until the server is dropped, to
       requests with ``Authorization: Bearer <token>``; others get 401. Returns
       the address bound, for port 0. It fails, before it binds, with an empty
       token and with an address of all interfaces. There is no TLS, see
       :doc:`/mcp/index`.
   * - ``poll(&mut session, now)``
     - Answers the calls that arrived and those that waited and are done.
       ``now`` is seconds of the clock of the application, the same for the
       session's ``update``; the deadlines of calls that wait are in it.
   * - ``wait(timeout)``
     - Blocks until a call, a wake-up or the nearest deadline of a waiting call, or
       ``timeout``, so a loop does not spin.
   * - ``wake_up()``
     - A function for the sources the application connects itself, e.g. the
       second argument of ``WebSocket::connect``: it wakes ``wait`` when data
       arrives.
   * - ``is_open()``
     - Whether a transport is open. An application that serves stdio ends
       when this is false.

An application with a window, which has its frames to poll in, does not call
``wait``: it calls ``poll`` once a frame and asks for a repaint. The ``Session`` it
passes is the one of its widgets; the tools ``connect`` and ``open_recording``
add and remove its sources, so an application with its own list of connections
shows the changes.

``Session::sources()`` gives the sources of the session with their name, label
and whether they are open, as the tools list them. ``name_of(address)`` of
``store::websocket`` is the name a connection to an address gets by default.

What the tools need
-------------------

* The store is any ``Ingest + Store + Default``: ``poll`` is generic over it.
* ``write_layout`` writes a presets file without the ``workbench``, so an
  application that has none can still leave a layout for blip.
* ``wait`` uses the triggers of the store, see :doc:`stores`.
* Files are written and read by the process of the server, with its rights.

The tests of an application can drive a ``Server`` as ``kit/src/mcp/tests.rs``
does, with a source that is scripted.
