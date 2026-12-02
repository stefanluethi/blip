MCP server
==========

Tests of the requirements in :doc:`/requirements/system/mcp`. The end-to-end tests
run the built ``blip-mcp`` against a fake target of the test, in the same process
as the test. Their locations are filled in by the developer. Run by ``check.sh``
by the developers: no job of the continuous integration runs them.

.. test:: The MCP server builds without widgets
   :id: TEST_LIB_MCP_BUILD
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP, REQ_LIB_FEATURES, REQ_LIB_NO_GUI, REQ_LIB_PLATFORMS

   ``check.sh`` -- builds ``blip-kit`` with ``--no-default-features --features
   mcp`` and fails if ``cargo tree`` for it lists ``egui`` or ``eframe``; fails if
   the tree of the build with no features lists ``tokio`` or ``rmcp``; runs the
   tests of the server in that build (``cargo test ... --features mcp --lib
   mcp``). The check of the web (all features, ``--lib``) is the existing line of
   ``check.sh``; the server is left out of it by the ``cfg`` of ``kit/src/lib.rs``.

.. test:: The server runs on the session of an application
   :id: TEST_LIB_MCP_POLL
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP, REQ_LIB_SESSION

   ``kit/src/mcp/tests.rs``,
   ``the_server_answers_through_the_session_of_a_loop``: a session fed by a source
   of the test, polled in a loop of three turns with no frames and no GUI, answers
   ``status`` with the connection of the source each turn; every tool of the list
   has a description and an input schema of type object, and is called with no
   arguments without an "Unknown tool" answer.

.. test:: The built blip-mcp over stdio
   :id: TEST_LIB_MCP_WALK
   :status: implemented
   :component: blip-kit, blip-mcp
   :verifies: REQ_LIB_MCP_TRANSPORTS, REQ_MCP_CLI, REQ_LIB_MCP_STATUS, REQ_LIB_MCP_CONNECT, REQ_LIB_MCP_LIST, REQ_LIB_MCP_READ_TRACE, REQ_LIB_MCP_READ_LOGS, REQ_LIB_MCP_INVOKE, REQ_LIB_MCP_WAIT, REQ_LIB_MCP_PENDING, REQ_LIB_MCP_RECORD, REQ_LIB_MCP_OPEN, REQ_LIB_MCP_LAYOUT, REQ_LIB_MCP_SMALL, REQ_LIB_MCP_TIME

   ``mcp/tests/stdio.rs``, ``blip_mcp_walks_the_acceptance_over_stdio`` and
   ``pending_waits_answer_other_calls_and_send_progress``, with the fake target of
   ``mcp/tests/common/mod.rs`` (a WebSocket server in a thread that sends its
   ``Hello``, actions of which one needs confirmation, a sine, a bool state and
   log records, and answers invocations) and the built binary with piped standard
   input and output. The walk: ``status`` until the connection is open, ``record``
   on, ``list`` of the traces, at most 20 points of the sine, ``invoke`` accepted
   and ``invoke`` of the confirming action refused, each kind of wait with a hit and
   with a timeout, ``record`` off to a file. Three waits that cannot hit, each with
   a progress token, are pending while ``status`` is answered first, then answer
   ``hit: false`` and each token got at least one progress notification. Before
   ``record`` off, ``write_layout`` with a plot and a log view arranged in rows
   writes a file whose JSON has a preset named ``blip-mcp ...``, the name the
   answer gives, and a vertical group as layout. ``open_recording`` is not walked.

.. test:: The built blip-mcp over HTTP with the token
   :id: TEST_LIB_MCP_HTTP
   :status: implemented
   :component: blip-kit, blip-mcp
   :verifies: REQ_LIB_MCP_HTTP_TRUST, REQ_LIB_MCP_TRANSPORTS

   ``mcp/tests/http.rs``, ``http_needs_the_token_its_origin_and_host``: the binary
   with ``--http 127.0.0.1:0`` and the token ``secret`` in ``BLIP_MCP_TOKEN``, and a
   client of the test on a plain TCP stream. ``initialize`` without the token, with
   a wrong token and with a token that has one more character gets 401 with no body;
   with the token and the ``Origin`` ``http://evil.example`` it gets 403; with the
   token and the ``Host`` ``evil.example`` it gets 403; with the token and no
   ``Origin`` it gets 200 and a result. The walk of :need:`TEST_LIB_MCP_WALK` then
   runs over HTTP with the token and passes.

.. test:: The answers read the minimum
   :id: TEST_LIB_MCP_SMALL
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_SMALL

   ``kit/src/mcp/tests.rs``,
   ``answers_stay_small_whatever_the_data``: with a trace of a million samples,
   20 000 log records and 20 000 traces, ``list``, ``read_trace`` and ``read_logs``
   answer with no more than their default count, a limit or ``max_points`` above
   the cap is cut to it with a note, a cut answer has ``next_cursor``, ``thinned``
   or ``next_from``, and with ten times the samples and records an answer is at
   most 1.5 times as long.

.. test:: Times and errors
   :id: TEST_LIB_MCP_TIME_ERRORS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_MCP_TIME, REQ_LIB_MCP_ERRORS

   ``kit/src/mcp/tests.rs``,
   ``times_are_seconds_since_the_origin_and_errors_say_what_is_wrong``: with a
   trace whose first timestamp is an epoch time in nanoseconds, ``status`` gives
   ``origin_ns`` as the string of that timestamp and ``read_trace`` gives its
   points at 0.0 and 1.5 s. An unknown tool, an argument of the wrong type, a
   missing argument and an unknown argument get an error result that names the
   problem (the tool, ``invalid type``, ``missing field``, ``unknown field``), and
   ``status`` is answered after them.
