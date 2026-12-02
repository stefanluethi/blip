blip-mcp
========

Tests of the requirements in :doc:`/requirements/system/mcp-cli`, of the built
application against a fake target of the test. Their locations are filled in by
the developer.

.. test:: blip-mcp is a headless application on the library
   :id: TEST_MCP_CLI
   :status: implemented
   :component: blip-mcp
   :verifies: REQ_MCP_CLI

   ``mcp/tests/stdio.rs``, ``blip_mcp_walks_the_acceptance_over_stdio`` and
   ``without_connect_nothing_happens``: with ``--connect`` to the fake target the
   connection is open in ``status`` and no invocation reached the target before the
   walk; without it ``status`` has no connection, nothing records and the target has
   no client; every line on standard output is a JSON-RPC 2.0 message; the process
   exits with status 0 within 5 s of the end of its standard input; ``check.sh``
   fails if ``cargo tree -p blip-mcp -e normal`` lists ``egui`` or ``eframe``. The
   log on standard error is not tested.

.. test:: HTTP only with --http and the token
   :id: TEST_MCP_HTTP_START
   :status: implemented
   :component: blip-mcp
   :verifies: REQ_MCP_HTTP

   ``mcp/tests/http.rs``, ``blip_mcp_starts_http_only_when_asked`` (and the start of
   ``http_needs_the_token_its_origin_and_host``): with ``--http 127.0.0.1:0`` and a
   token the first line on standard error is ``blip-mcp serves MCP at
   http://127.0.0.1:{port}/mcp`` and the port serves; a run without ``--http``
   refuses a connection to that port; without ``BLIP_MCP_TOKEN``, with it empty, and
   with ``0.0.0.0:0`` and ``[::]:0`` the process exits with status 2 and a message on
   standard error that names ``BLIP_MCP_TOKEN`` or "all interfaces". That nothing is
   bound in those runs is not checked.
