Outpost command line
====================

Tests of the requirements in :doc:`/requirements/system/outpost-cli`.

.. test:: The command line serves and stops
   :id: TEST_OUTPOST_CLI
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_CLI

   ``outpost/tests/test_cli.py::test_each_command_serves_blip_at_the_default_address``
   -- each command serves at ``127.0.0.1:3000/ws/outpost``;
   ``test_the_ws_options_set_where_the_command_serves`` -- each command serves
   at ``--ws-host``, ``--ws-port`` and ``--ws-path`` and not at the default
   address or path; ``test_record_writes_what_blip_received_to_a_recording``
   -- ``--record`` writes a finished recording with the message blip got;
   ``test_dash_v_prints_debug_output`` -- ``-v`` prints debug output, without
   it there is none; ``test_a_signal_ends_the_command_with_status_0`` -- SIGINT
   and SIGTERM end it with status 0;
   ``test_a_port_in_use_ends_the_command_with_status_1_and_the_error`` and
   ``test_a_schema_that_does_not_load_ends_the_command_with_status_1_and_the_error``
   -- a port in use and a schema that does not compile end it with status 1 and
   the error. ``outpost/tests/test_docs.py`` checks that every option and
   command is documented.

.. test:: The passthrough listens for the target
   :id: TEST_OUTPOST_SOCKET_LISTEN
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_SOCKET_LISTEN

   ``outpost/tests/test_socket.py::test_a_listening_passthrough_receives_the_target_and_does_not_connect``
   -- for TCP and for UDP, a target that connects or sends to the port given
   reaches blip, and the passthrough neither opens a connection nor a UDP
   endpoint towards a remote address.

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
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_UNTIMED

   ``outpost/tests/test_socket.py::test_what_the_script_sends_untimed_has_the_time_of_the_target``
   -- a value sent without a timestamp before the first one of the target is
   dropped, and afterwards has the time of the target;
   ``test_what_is_sent_untimed_before_the_first_timestamp_of_the_target_warns_once``
   and
   ``outpost/tests/test_protobuf.py::test_what_is_sent_untimed_before_the_first_timestamp_of_the_target_warns_once``
   -- three values dropped before the first timestamp of the target give one
   warning, for the passthrough and for the protobuf link.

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
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_PROTOBUF_OPTIONS

   ``outpost/tests/test_cli.py::test_proto_include_uplink_and_downlink_bring_the_traces_and_the_actions``
   -- runs ``blip-outpost protobuf`` against a WebSocket target with ``--proto``,
   ``-I`` (the schema imports a file found by it), ``--uplink`` and
   ``--downlink``: the traces arrive, the actions are offered and an
   invocation is answered;
   ``test_without_downlink_no_actions_are_offered`` -- no actions without
   ``--downlink``;
   ``test_timeout_is_the_wait_for_the_answer_to_an_action`` -- with
   ``--timeout 0.2`` an action the target does not answer fails with no answer
   within 0.8 s, the default being 1 s;
   ``test_idle_timeout_is_the_silence_after_which_the_target_is_connected_again``
   -- with ``--idle-timeout 0.3`` a silent target is connected again within
   6 s, the default being 5 s of silence.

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
