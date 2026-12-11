MCP server
==========

The MCP server of ``blip-kit`` (feature ``mcp``, native only): what an
application that serves it, and an agent or script that is its client, can rely
on. The tools are on :doc:`mcp-tools`, the application ``blip-mcp`` that serves
it on :doc:`mcp-cli`, the conditions of ``wait`` on :doc:`triggers`.

.. req:: MCP server on the session of an application
   :id: REQ_LIB_MCP
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT, STK_OWN_DATA
   :rationale: An application that only holds a session, such as a headless
      one, shall be observable and steerable by an agent as blip is by its user.

   With the feature ``mcp``, ``blip-kit`` shall provide an MCP server that an
   application serves on its own session and the store of that session, whatever
   the store (:need:`REQ_LIB_SESSION`). The application shall run it from its own
   loop, giving the server the session each turn, so that it needs no frames and
   no GUI. The server shall list its tools, each with a description and the
   schema of its arguments. The tools are those of :doc:`mcp-tools`: an
   application cannot add tools of its own in this version.

.. req:: Standard input and output, and HTTP when asked for
   :id: REQ_LIB_MCP_TRANSPORTS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT
   :rationale: HTTP lets the application run on another device than the client,
      and an open port is a risk: it is off unless asked for.

   An application shall be able to serve its MCP server on its standard input
   and output, until its input ends, and, when it switches HTTP on, over HTTP on
   the address it gives. No port shall be open until the application switches
   HTTP on. Standard output shall carry the protocol only: the library shall
   write nothing else to it.

.. req:: HTTP only for who holds the token
   :id: REQ_LIB_MCP_HTTP_TRUST
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_AGENT
   :rationale: The tools invoke actions on real hardware and write files, so a
      page in a browser or anyone on the network must not reach them. Binding to
      all interfaces would also turn off the check of the ``Host`` header, which
      keeps a page from reaching a server on the loopback through a changed DNS
      name. Plain HTTP carries the token in clear text; the documentation advises
      an SSH tunnel or a trusted network.

   The HTTP transport shall not start without a token that is not empty. It
   shall answer a request that does not carry the token as a bearer token, a
   wrong one included, with 401 and no body, whatever the request asks,
   ``initialize`` and the list of tools too. It shall refuse a request that has
   an ``Origin`` header other than its own address with 403, and a request whose
   ``Host`` header is not its own address (the names of the loopback for a bind
   to it); a request without ``Origin``, as a client that is no browser sends it,
   shall be accepted. It shall refuse with an error, before anything is bound,
   a bind to all interfaces (``0.0.0.0`` or ``[::]``). It shall offer no TLS.

.. req:: An answer reads the minimum
   :id: REQ_LIB_MCP_SMALL
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_AGENT
   :rationale: This is why the server exists: an agent has a limited context, and
      the samples of a trace that has run for an hour must not fill it.

   The size of an answer shall not grow with the data in the store. Each tool
   that gives data shall give at most the number of items it caps, thin or page
   what is more, and say in the answer that it cut something and how to go on,
   with a cursor or the time to go on from. A number above the cap of a tool
   shall be cut to the cap, not refused, and the answer shall say so, except where
   a cut would change what was asked, as the number of buckets of ``read_trace``
   (:need:`REQ_LIB_MCP_READ_LIMITS`). The caps
   are those of the tools of :doc:`mcp-tools`.

.. req:: Times are seconds since the origin of the store
   :id: REQ_LIB_MCP_TIME
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT
   :rationale: Timestamps are nanoseconds, and an epoch timestamp has more digits
      than a JSON number keeps.

   The times in the arguments and answers of the tools shall be seconds since
   the origin of the store, as numbers. The tool ``status`` shall give the origin
   as a timestamp in nanoseconds written as a string, so that the client can
   turn a time into a date.

.. req:: A call that cannot be done is answered with the reason
   :id: REQ_LIB_MCP_ERRORS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT
   :rationale: The agent reads the answer and can correct itself; a closed
      connection tells it nothing.

   A call of an unknown tool, with arguments that do not fit the schema of the
   tool, or that cannot be done, shall be answered with an error result that says
   what is wrong and, where there is one, what to do instead, such as which
   tool to call first. The server shall go on serving.
