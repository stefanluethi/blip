Connectivity
============

Tests of the requirements in :doc:`/requirements/system/connectivity`.

.. test:: Trace values encode as plain CBOR
   :id: TEST_PROTO_DATA
   :status: implemented
   :component: proto
   :verifies: REQ_PROTO_TYPES, REQ_PROTO_CBOR

   ``proto/src/data.rs`` unit tests -- encode every kind of ``Data`` to the
   expected CBOR bytes, round-trip nested arrays and records, decode values
   encoded by the Python outpost, and reject byte strings, non-text map keys,
   duplicate fields and integers out of range.

.. test:: Frames are split into their messages
   :id: TEST_BLIP_CBOR_SEQUENCE
   :status: implemented
   :component: blip
   :verifies: REQ_PROTO_SEQUENCE

   ``kit/src/store/protocol/tests.rs::a_frame_gives_its_messages_in_order`` and
   ``kit/src/store/cbor/tests.rs::a_sequence_is_split_into_its_items`` -- the tests of the parser of the protocol and of the CBOR reader
   (``a_sequence_is_split_into_its_items``; ``a_frame_is_read_as_its_items_are``
   in ``kit/src/store/protocol/tests.rs`` checks that a frame is read item by item): a
   frame of a value and a log record, handed to the inbox as bytes, gives both
   messages in order, and one cut off or broken in the middle gives the messages
   before it and a warning in the log, no notice.

.. test:: Connections are edited, opened and their errors notified
   :id: TEST_BLIP_CONNECTIONS
   :status: implemented
   :component: blip
   :verifies: REQ_CONN_WS, REQ_CONN_ERRORS

   ``kit/src/workbench/connections.rs``, ``kit/src/workbench/toasts.rs`` and
   ``blip/src/app.rs`` tests -- name connections after their address, add
   them with the + button, open several at once, pass on when the first one
   opens before its messages and start afresh then unless recording, keep
   them from being changed while recording but connect again those that
   broke, report why an invalid address fails to connect, with what to check
   (``an_invalid_address_fails_to_connect``), show errors and warnings as toasts
   until they expire or, for errors, are closed, count a repeated one instead of
   stacking it, and warn when a recording is opened in part;
   ``kit/src/store/session/tests.rs`` --
   ``the_first_source_to_open_keeps_an_unsaved_recording`` keeps the recorded
   data of an unsaved recording when a connection opens and starts afresh once
   it is saved, ``a_kept_recording_takes_no_logs_of_a_new_connection`` takes no
   logs of the new connection into it; ``kit/src/store/traces.rs``
   tests -- put the samples of a path in the order of their timestamps,
   also when several connections send it.

.. test:: Samples stay on one timeline
   :id: TEST_TIMELINE
   :status: implemented
   :component: blip, outpost
   :verifies: REQ_CONN_TIMELINE

   ``kit/src/store.rs`` tests -- drop values and log records of another
   time base than the first sample, move records without a timestamp to a
   first timestamp in another time base, and start afresh when cleared;
   ``outpost/tests/test_timing.py`` -- keep the time of a target, shift a run
   after a jump back, a short run, or an earlier time after a new connection
   or a sequence reset to follow the newest time plus the time since, but not
   a late or a little out of order sample, shift timestamps of another clock
   alike, and change the timestamp of a message in place wherever it is in
   the map; ``test_protobuf.py`` and ``test_socket.py`` -- shift the times
   after a restart of a protobuf or socket target and those of the bridge,
   log it, keep a clock per host, and drop untimed values, also of the script,
   before the first timestamp; ``a_declared_clock_decides_the_time_base`` and
   ``different_clocks_share_the_utc_axis`` in the model tests -- take the base from the
   ``Hello`` clock and show the log times of the timeline and table in the base of the model.

.. test:: Connections with different clocks share the epoch axis
   :id: TEST_BLIP_CLOCKS
   :status: implemented
   :component: blip
   :verifies: REQ_CONN_TIMELINE

   ``kit/src/store`` unit tests (``different_clocks_share_the_utc_axis``)
   -- check that two connections with ``Hello`` clocks ``epoch`` and
   ``boot`` warn once and that the axis is the UTC one, that the boot data already
   received is removed when the UTC connection appears and later boot samples
   are dropped, that two with the same clock do not warn, and that the first
   sample sets the axis as declared by its ``Hello``. The ``kit/src/store/actions``
   unit test (``readbacks_follow_after_another_clock_dropped_the_data``) checks that the
   readback sample count does not go down when that data is dropped, so an accepted
   action's inputs follow the next readback sample.

.. test:: The outpost shifts the timestamps of blocks
   :id: TEST_OUTPOST_TIMELINE_SAMPLES
   :status: implemented
   :component: outpost
   :verifies: REQ_CONN_TIMELINE

   ``outpost/tests/test_timing.py::test_the_timestamp_of_a_block_with_a_period_is_changed_in_place``,
   ``outpost/tests/test_timing.py::test_every_timestamp_of_a_block_is_changed_in_place``,
   ``outpost/tests/test_timing.py::test_zero_and_malformed_timestamps_of_a_block_are_left_alone``,
   ``outpost/tests/test_socket.py::test_a_restart_shifts_the_timestamps_of_blocks`` --
   checks that after a restart of a target the outpost shifts the
   ``timestamp`` of a ``Samples`` block with a period and every entry of the
   ``timestamps`` of one without, like those of single ``Sample`` messages.

.. test:: A Hello is kept, shown and replaced
   :id: TEST_BLIP_HELLO
   :status: implemented
   :component: blip
   :verifies: REQ_CONN_HELLO, REQ_CONN_HELLO_SHOW

   ``kit/src/workbench/connections`` unit tests
   (``hello_lines_name_the_target_sender_and_clock``,
   ``a_hello_is_kept_and_replaced``) check that a ``Hello`` is kept for its connection and that a
   second replaces the first; that the popup row shows the target name right
   aligned unless it equals the connection name, and the sender with the time
   of day or the time since boot on the third line; and that these lines stay,
   faint, after disconnecting until the next ``Hello``.

.. test:: A newer protocol is warned of
   :id: TEST_BLIP_HELLO_NEWER
   :status: implemented
   :component: blip
   :verifies: REQ_CONN_NEWER

   ``kit/src/workbench/connections`` unit test
   ``a_newer_protocol_is_warned_once_per_connect`` checks that a ``Hello`` of a newer version warns once in the log
   and as a notice for each connect and does not stop reading messages, that
   the dot of the row and the chip are amber while connected and the hover and
   the third line say ``protocol N is newer than blip``, and that a ``Hello`` of
   the known version does none of it.

.. test:: Log records have no component
   :id: TEST_PROTO_LOG
   :status: implemented
   :component: proto
   :verifies: REQ_PROTO_LOG

   ``proto/tests/log.rs`` and ``proto/tests/sonde.rs`` tests, and the
   ``kit/src/store/protocol`` and ``kit/src/store/recording`` unit tests
   -- checks that a ``LogRecord`` without a component round-trips
   with its timestamp, path, level and message, that an empty path is left
   out, and that a record encoded with a ``component`` field still decodes and
   the field is ignored.

.. test:: Sonde logs without a component
   :id: TEST_SONDE_LOG
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_LOG

   ``sonde/tests/test_encoding.cpp`` (``logs have no component and leave out
   an empty path``) -- checks the encoded ``Log`` map of ``Queue::log`` with and
   without a path and a timestamp: it has no ``component`` key.
   ``sonde/tests/test_tracer.cpp`` (``a log of a tracer is at its name and has
   no component key``, ``a tracer logs at its name, without a component``) --
   checks that a ``Tracer`` record, also of a child, is at its full name and has
   no ``component`` key, and equals the record of ``Queue::log`` at that path.

.. test:: The status of the connections is shown
   :id: TEST_BLIP_CONN_STATUS
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_CONN_STATUS

   ``kit/src/workbench/connections/tests.rs`` --
   ``a_connection_closed_by_the_other_side_is_lost`` checks that a connection
   the other side closes is "Connection lost" with the reason and not a failure
   to connect; ``the_status_sums_up_the_connections`` that the status is none,
   being opened, open (with a problem while another failed) or failed (lost or
   not), open beating being opened beating failed;
   ``clearing_the_failures_leaves_no_status`` that forgetting the failures
   leaves none. ``blip/src/app/tests.rs::an_opened_recording_is_named_in_the_chip_until_other_data_replaces_it``
   checks that the chip names the file while none is open.

.. test:: Connections are edited and deleted with reasons
   :id: TEST_BLIP_CONN_EDIT
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_CONN_EDIT

   ``kit/src/workbench/connections/tests.rs`` --
   ``a_refused_edit_stays_open_and_tells_why`` checks that a blank or a taken
   name or address keeps the field open with the reason;
   ``a_refused_address_is_shown_in_the_list`` that the reason shows in the list;
   ``an_address_without_a_scheme_gets_ws`` that ``ws://`` is added;
   ``editing_the_address_of_a_connection_tells_it_disconnects`` that the note
   shows for an active connection; ``deleting_a_connection_is_confirmed`` that
   Delete asks "Delete <name>?" or "Disconnect and delete <name>?", Enter
   confirms and Escape or Cancel keeps the connection.

.. test:: Connections are added, named and managed from their row
   :id: TEST_BLIP_CONN_LIST
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_CONN_LIST

   ``kit/src/workbench/connections/tests.rs`` --
   ``an_address_is_added_with_the_plus_button``,
   ``connections_are_named_after_their_address`` and
   ``several_connections_are_opened_at_once`` (connect and disconnect).
   ``blip/src/app/tests.rs::switching_presets_keeps_the_layout_and_connections_of_each``
   -- a new empty preset has the connection ``ws://127.0.0.1:3000/ws/outpost``.
   ``kit/src/workbench/connections/tests.rs`` --
   ``a_click_on_a_row_connects_it_and_another_disconnects_it`` checks that a click
   on a row makes the connection active and a second click disconnects it;
   ``the_menu_of_a_row_offers_rename_only_while_disconnected`` that the context
   menu of a disconnected row has the items Connect, Rename, Edit address and
   Delete…, of an active row Disconnect in place of Connect, and that Rename is
   disabled only while the connection is active.
   ``blip/src/app/tests.rs::blip_starts_with_a_connection_to_an_outpost_with_its_defaults``
   -- the default presets, which blip starts with when none are kept, and the app
   without a storage have the one connection ``outpost`` to
   ``ws://127.0.0.1:3000/ws/outpost``.

.. test:: The connections chip
   :id: TEST_BLIP_CONN_CHIP
   :status: implemented
   :component: blip
   :verifies: REQ_CONN_CHIP

   ``blip/src/app/tests.rs`` -- ``the_message_rate_is_measured_per_second`` checks
   the rate over a second and ``thousands_are_grouped`` the grouping of its digits.
   ``the_chip_names_the_open_connection_or_counts_them_with_the_rate`` checks
   that the chip shows the name of the one open connection, "2 connections" when
   two are open, the rate as "1 234 msg/s" or "7 msg/s" while connections are
   open, no rate without a measured one, and none while no connection is open.
   ``the_connections_open_from_the_chip_and_stay_open_in_their_menus`` checks that
   a click on the chip shows the connections.
