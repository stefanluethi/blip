Outpost command line
====================

Tests of the requirements in :doc:`/requirements/system/outpost-cli`.

.. test:: The command line serves and stops
   :id: TEST_OUTPOST_CLI
   :status: draft
   :component: outpost
   :verifies: REQ_OUTPOST_CLI

   ``TODO`` -- checks that each command serves at ``127.0.0.1:3000/ws/outpost``
   without options and at the address given with ``--ws-host``, ``--ws-port``
   and ``--ws-path``, that ``--record`` writes a recording, that SIGINT and
   SIGTERM end it, and that a port in use and a schema that does not load end it
   with status 1 and the error. ``outpost/tests/test_docs.py`` checks that every
   option and command is documented.

.. test:: The passthrough listens for the target
   :id: TEST_OUTPOST_SOCKET_LISTEN
   :status: draft
   :component: outpost
   :verifies: REQ_OUTPOST_SOCKET_LISTEN

   ``TODO`` -- checks that with ``listen`` a TCP target that connects, and a
   UDP target that sends datagrams, reach blip, and that the passthrough does
   not connect to the target itself.

.. test:: The passthrough connects again
   :id: TEST_OUTPOST_SOCKET_RETRY
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_SOCKET_RETRY

   ``outpost/tests/test_socket.py::test_unexpected_errors_reconnect_instead_of_stopping``
   -- a TCP client keeps trying after an error;
   ``test_failing_udp_endpoints_are_retried`` -- the UDP endpoint is set up
   again after an error.

.. test:: Samples without a time of the target
   :id: TEST_OUTPOST_UNTIMED
   :status: draft
   :component: outpost
   :verifies: REQ_OUTPOST_UNTIMED

   ``TODO`` -- checks that a value sent without a timestamp before the first
   timestamp of the target is dropped with exactly one warning, however many
   are dropped. ``outpost/tests/test_socket.py::test_what_the_script_sends_untimed_has_the_time_of_the_target``
   already checks the drop and the time of the target afterwards.

.. test:: The outpost translates protobuf
   :id: TEST_OUTPOST_PROTOBUF
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_PROTOBUF

   ``outpost/tests/test_protobuf.py::test_fields_are_traces_with_their_names_units_and_scale``,
   ``test_a_series_in_a_record_is_one_value_per_sample``,
   ``test_log_records_take_level_text_and_the_component_as_a_path_level`` and
   ``test_a_schema_without_annotations_works`` -- fields become traces, series
   and log records as annotated, and every field of a schema without
   annotations a trace;
   ``test_the_members_of_the_invoke_oneof_are_the_actions``,
   ``test_an_invocation_sends_a_downlink_message_and_waits_for_the_answer``,
   ``test_an_invocation_without_an_answer_times_out`` and
   ``test_the_link_translates_the_target_and_forwards_actions`` -- the actions
   are offered, an invocation is sent to the target and answered by its result.

.. test:: Options of the protobuf command
   :id: TEST_OUTPOST_PROTOBUF_OPTIONS
   :status: draft
   :component: outpost
   :verifies: REQ_OUTPOST_PROTOBUF_OPTIONS

   ``TODO`` -- runs ``blip-outpost protobuf`` against a WebSocket target with
   ``--proto``, ``-I``, ``--uplink`` and ``--downlink``, and checks that the
   traces and the actions arrive; that without ``--downlink`` no actions are
   offered; and that ``--timeout`` and ``--idle-timeout`` reach the link.

.. test:: The outpost connects to a protobuf target again
   :id: TEST_OUTPOST_PROTOBUF_LINK
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_PROTOBUF_LINK

   ``outpost/tests/test_protobuf.py::test_a_target_that_falls_silent_is_connected_again``
   -- a target that sends nothing is connected to again after the idle
   timeout; ``test_actions_are_disabled_while_the_target_is_not_connected`` --
   the actions are disabled without a connection and refuse invocations.

.. test:: The outpost counts what it translates
   :id: TEST_OUTPOST_PROTOBUF_STATS
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_PROTOBUF_STATS

   ``outpost/tests/test_protobuf.py::test_the_link_translates_the_target_and_forwards_actions``
   -- ``outpost/frames`` is published;
   ``test_sequence_gaps_and_restarts_are_counted`` and
   ``test_bytes_that_are_no_message_are_counted`` -- the counters count frames,
   gaps, resets and decode errors.
