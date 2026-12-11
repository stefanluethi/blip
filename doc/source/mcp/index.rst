blip-mcp
========

``blip-mcp`` lets an agent or a script test a target through blip. It is an
`MCP <https://modelcontextprotocol.io>`_ server: an MCP client, e.g. a coding
agent, connects to it and calls its tools to connect to an outpost, record, carry
out the target's actions, wait for something to happen in the data and read just
the part of it that it needs. There is no window: ``blip-mcp`` is a command, and
the data stays in its memory, up to the default memory limit of 4 GB, after which
the oldest data goes.

.. admonition:: Before you begin

   An outpost or a target to connect to; the simulator of the outpost does, see
   :doc:`walkthrough`. An MCP client that starts a command (standard input and
   output) or reaches a URL (HTTP). Rust, to build ``blip-mcp``, see
   :doc:`/start/installation`.

What it is for
--------------

A person looks at plots; an agent cannot, and a recording of minutes holds
millions of samples, far more than an agent should read. The tools are made for
that:

* An answer is small. A numeric trace is thinned to at most 1000 points (100 by
  default), a list and the log have a page size, and what was cut says so. The
  agent asks for another range, for one value at a time, or lets the store do
  the sums: ``read_trace`` answers with buckets of a step or a count, each with
  its count, extremes, mean or quantiles, as a time-series database does.
* ``wait`` blocks until a condition holds in the data that arrives, e.g. the motor
  speed rises through 2900 rpm or a log record says *flash write failed*, and
  answers with the time and a window of the data around it, so the agent need not
  poll.
* ``invoke`` carries out an action of the target and tells whether the target
  accepted it.
* ``record`` saves the run to a file, and ``write_layout`` writes a set of views of
  it. The user then opens both in blip, see :ref:`mcp-show-user`.

``blip-mcp`` is the same library as blip, ``blip-kit``, without the window, see
:doc:`internals` and :doc:`/library/mcp`. The tools are listed in
:doc:`/reference/mcp`.

Start it
--------

Build it from the repository, see :doc:`/start/installation`::

   cargo build --release -p blip-mcp

The binary is ``target/release/blip-mcp``. It serves MCP on its standard input
and output, so it is started by the client and nothing else may write to standard
output; it logs to standard error (``RUST_LOG=info`` for more) and ends when its
standard input ends.

``--connect <url>`` connects to a target or an outpost at the start, e.g.
``--connect ws://127.0.0.1:3000/ws/outpost``, and may be given several times.
Without it nothing is connected and the agent calls ``connect`` itself. A
connection made at the start only receives; nothing is recorded or carried out
before the agent calls ``record`` and ``invoke``.

Register it with a client over standard input and output
--------------------------------------------------------

An MCP client starts the command and talks to it on the pipes. For Claude Code,
put this in ``.mcp.json`` of the project (or add it with ``claude mcp add``); the
path is that of your build:

.. code-block:: json

   {
     "mcpServers": {
       "blip": {
         "command": "/path/to/blip/target/release/blip-mcp",
         "args": ["--connect", "ws://127.0.0.1:3000/ws/outpost"]
       }
     }
   }

Other clients take the same command and arguments in their own file. The agent
then sees the tools of :doc:`/reference/mcp`. A wait holds one call open, so a
client may cut it short: keep ``timeout_s`` of ``wait`` below the timeout of the
client. While a call waits, ``blip-mcp`` sends a progress notification every 10 s
to a client that asked for one.

.. note::

   The entry follows the format of Claude Code. It was written from its
   documentation and from the options of ``blip-mcp``; it was not tried against
   a client.

.. _mcp-http:

Serve it over HTTP
------------------

For a client on another machine, or one that cannot start a command, serve HTTP:

.. code-block:: console

   export BLIP_MCP_TOKEN="$(openssl rand -hex 32)"
   blip-mcp --http 127.0.0.1:8765

It prints ``blip-mcp serves MCP at http://127.0.0.1:8765/mcp`` on standard error
and serves HTTP **instead of** standard input and output, until it is killed.
Every request must carry the token as ``Authorization: Bearer <token>``, else it
is answered with 401. ``blip-mcp`` does not start without the token in
``BLIP_MCP_TOKEN``, and refuses an address that binds all interfaces
(``0.0.0.0``, ``[::]``): give the address of one. It also checks the ``Origin``
and ``Host`` headers of the request, so a web page in the browser of the user
cannot steer it.

.. code-block:: json

   {
     "mcpServers": {
       "blip": {
         "type": "http",
         "url": "http://127.0.0.1:8765/mcp",
         "headers": {"Authorization": "Bearer ${BLIP_MCP_TOKEN}"}
       }
     }
   }

.. warning::

   HTTP is **plain**: ``blip-mcp`` has no TLS, and whoever has the token can read
   the data, carry out the actions of the connected targets and write files on
   the machine of ``blip-mcp``. For a client on another device, keep the bind on
   the loopback address and tunnel to it, e.g. from the client's machine:

   .. code-block:: console

      ssh -N -L 8765:127.0.0.1:8765 user@bench

   and point the client at ``http://127.0.0.1:8765/mcp``. Bind to the address of
   a network interface only on a network you trust.

The HTTP entry is, like the one above, written from the documentation of the
client and was not tried against one; the server itself is tested with a plain
HTTP client.

What to take care of
--------------------

* **Data is kept only while recording**, as in blip. ``connect`` only learns what
  there is; ``list`` shows the traces and actions, but ``read_trace``,
  ``read_logs``, ``invoke`` and ``wait`` need a recording: call ``record`` first.
* **record clears without asking.** Starting a recording drops what was collected
  and not saved, which blip asks about. Save with ``record`` ``on: false`` and a
  ``path`` first. ``open_recording`` replaces the data and the connections the
  same way.
* **Actions that ask for confirmation** (``confirm``) run only with ``confirmed:
  true``. That is the agent's statement that the user agrees: tell the agent
  when it may.
* **A wait ends within 600 s** at most; a larger ``timeout_s`` is cut and the
  answer says so.
* **Files are written on the host of blip-mcp**, with its rights: ``record``,
  ``write_layout`` and what ``open_recording`` reads. Over HTTP that is not the
  machine of the client.
* **HTTP has no TLS**, see above.
* One agent at a time: the session is one, and a second client sees and changes
  the same data.

See also :doc:`/help/limits` and :doc:`/help/troubleshooting`.

.. _mcp-show-user:

Show the result to the user
---------------------------

The agent saves the run with ``record`` and writes a layout with ``write_layout``;
the user opens both in the native blip:

.. code-block:: console

   blip --layout bench-layout.json --recording bench-run.blip

blip imports the presets, makes the first one active and opens the recording in
it, see :doc:`/blip/files`. The connections of the preset are listed and not
opened.

.. toctree::
   :maxdepth: 1

   walkthrough
   internals
