blip-mcp
========

The headless command line application ``blip-mcp``, an application on ``blip-kit``
like blip is, that serves the MCP server of :doc:`mcp`. Native only.

.. req:: blip-mcp, a headless MCP server
   :id: REQ_MCP_CLI
   :status: implemented
   :component: blip-mcp
   :satisfies: STK_AGENT, STK_DEVICE_IF
   :rationale: An agent or a script on a machine without a screen, or in a test
      run, observes and controls a target without blip's window.

   The repository shall provide the command line application ``blip-mcp``, for
   native only, built on ``blip-kit`` with the feature ``mcp`` and without egui.
   It shall hold a session and serve its MCP server on standard input and output,
   until its input ends. It shall connect, as one more client, to the WebSocket
   address of an outpost or a target for each option ``--connect <url>``, and to
   others on the call of the tool ``connect``. It shall write nothing but the
   protocol to standard output, its log going to standard error, and it shall not
   record, connect or invoke an action unless told by an option or a call.

.. req:: blip-mcp over HTTP, with a token
   :id: REQ_MCP_HTTP
   :status: implemented
   :component: blip-mcp
   :satisfies: STK_AGENT
   :rationale: The token comes from the environment, not from an option, so that
      it does not show in the list of processes. Naming the address makes the
      user choose which interface is open.

   ``blip-mcp`` shall serve over HTTP only when started with ``--http <addr>``,
   and then over HTTP only, until it is stopped, and say the address it is bound
   to on standard error. Without the option it shall open no port. It shall
   take the token that its clients carry (:need:`REQ_LIB_MCP_HTTP_TRUST`) from
   the environment variable ``BLIP_MCP_TOKEN``, and shall not start, with a
   message on standard error and a status other than 0, and bind nothing, when
   the variable is not set or is empty, or when the address is for all
   interfaces (``0.0.0.0`` or ``[::]``).
