Outpost command line
====================

The ``blip-outpost`` command: its options, the passthrough of sockets and the
translation of protobuf targets.

.. req:: Command line of the outpost
   :id: REQ_OUTPOST_CLI
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF

   The ``blip-outpost`` command shall have the commands ``tcp``, ``udp``,
   ``protobuf`` and ``replay``. Each shall serve blip at ``127.0.0.1``, port
   ``3000`` and path ``/ws/outpost``, unless ``--ws-host``, ``--ws-port`` or
   ``--ws-path`` say otherwise, record with ``--record``, and print debug
   output with ``-v``. It shall run until it is interrupted with SIGINT or
   SIGTERM, and exit with status 1 and the error when it cannot start or
   fails.

.. req:: Listening for a socket target
   :id: REQ_OUTPOST_SOCKET_LISTEN
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF

   With ``--listen``, the ``tcp`` and ``udp`` commands shall wait for the target
   to connect (TCP) or to send datagrams (UDP) at the host and port given,
   instead of connecting to it.

.. req:: Connecting to a socket target again
   :id: REQ_OUTPOST_SOCKET_RETRY
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF

   After an error, or when a TCP target does not answer for about 10 seconds, e.g.
   as it lost its power, the outpost shall connect to the TCP target, or set
   up the UDP endpoint, again every three seconds, and go on serving blip meanwhile.

.. req:: Samples without a time of the target
   :id: REQ_OUTPOST_UNTIMED
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF

   While the outpost passes a target through or translates its protobuf, what a
   script sends without a timestamp shall have the time of the target. Until
   the target has sent its first timestamp, the outpost shall drop it, with one
   warning, as the time of the computer would be far from that of the target.

.. req:: Protobuf targets
   :id: REQ_OUTPOST_PROTOBUF
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_CONTROL

   The outpost shall translate the protobuf messages that a target sends over
   a WebSocket into what blip shows, as the annotations of a schema say: traces
   with units and scales, records, series of samples with a period, log records
   and the actions of the target. A schema without annotations shall make each
   field a trace named after it. The outpost shall read the schema when it
   starts. An invocation of an action by blip shall become a message to the
   target, and its answer, if the schema has one, the outcome of the
   invocation, rejected when none comes in time.

.. req:: Options of the protobuf command
   :id: REQ_OUTPOST_PROTOBUF_OPTIONS
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF

   The ``protobuf`` command shall take the address of the target, the schema
   files, the directories its imports are looked up in, the type of the
   messages the target sends, optionally that of the messages it receives,
   without which no actions are offered, the seconds to wait for the answer of
   the target to an action, one by default, and the seconds without a message
   after which the target counts as lost, five by default, ``0`` for never.

.. req:: Connection to a protobuf target
   :id: REQ_OUTPOST_PROTOBUF_LINK
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_CONTROL

   The outpost shall connect to the protobuf target again every three seconds
   after an error, when the target closes the connection, and when it sends
   nothing for the time of the idle timeout. While the target is not connected
   the outpost shall offer its actions disabled, with that as the reason.

.. req:: Counters of the protobuf link
   :id: REQ_OUTPOST_PROTOBUF_STATS
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   The outpost shall publish counters of its own for a protobuf target once per
   second, from the first timestamp of the target on, as the traces
   ``outpost/frames`` (messages received), ``outpost/decode_errors`` (messages that
   could not be decoded or translated) and, when the schema has a sequence field,
   ``outpost/seq_gaps`` (messages lost) and ``outpost/resets`` (restarts of the
   target).
