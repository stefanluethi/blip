Outpost library
===============

Tests of the requirements in :doc:`/requirements/system/outpost-library`.

.. test:: The outpost serves from a script
   :id: TEST_OUTPOST_SERVE
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_SERVE, REQ_OUTPOST_WAIT_CLIENT

   ``outpost/tests/test_outpost.py::test_a_started_outpost_serves_from_its_own_thread``
   -- serves from a thread of its own, refuses to start twice, waits for a blip
   (and not after stopping), and passes on what another thread sends;
   ``test_a_port_in_use_is_reported_by_start`` -- the second outpost on a port
   raises an ``OSError``;
   ``test_stop_finishes_the_recording_of_a_started_outpost`` -- the recording
   holds what was sent right before stopping;
   ``test_units_and_actions_reach_blips_connecting_later`` -- serves with
   ``async with``.

.. test:: The outpost waits until the end
   :id: TEST_OUTPOST_EXIT
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_EXIT

   ``outpost/tests/test_outpost.py::test_wait_returns_and_stops_the_outpost_when_another_thread_stops_it``
   -- ``wait`` returns and the outpost no longer serves;
   ``test_wait_on_ctrl_c_and_the_end_of_a_script_finish_the_recording`` -- a
   script that waits is interrupted with SIGINT, ``wait`` returns and stops the
   outpost and the script ends with status 0, and a script that ends without
   ``stop`` ends with status 0; in both the recording is a finished file with
   the messages sent.

.. test:: The outpost waits for room at blip
   :id: TEST_OUTPOST_DRAIN
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_DRAIN

   ``outpost/tests/test_outpost.py::test_drain_waits_for_room_from_another_thread``
   -- returns right away without a blip and refuses to block the event loop;
   ``outpost/tests/test_fast.py::test_drain_waits_until_the_queue_is_half_empty``,
   ``test_drain_ends_when_the_client_is_gone`` and
   ``test_drain_returns_without_clients`` -- waits until the queue of a blip
   is at most half full, and ends when the blip is gone or none is connected.

.. test:: The outpost drops messages for a slow blip
   :id: TEST_OUTPOST_QUEUE
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_QUEUE

   ``outpost/tests/test_server.py::test_messages_for_a_client_that_does_not_keep_up_are_dropped``
   -- a blip that does not read gets the messages up to the limit and after
   it reads again, in order, with one warning for the drop;
   ``test_a_client_that_does_not_read_does_not_block_the_others`` -- another
   blip gets all messages meanwhile.

.. test:: The outpost sends messages together
   :id: TEST_OUTPOST_FRAMES
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_FRAMES

   ``outpost/tests/test_server.py::test_messages_go_together_unless_a_client_asks_for_one_per_frame``
   -- messages queued at once arrive joined as a sequence for a blip, and one
   per frame for a blip that connected with ``?batch=0``.

.. test:: Scripts change actions at runtime
   :id: TEST_OUTPOST_ACTIONS_CHANGE
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_ACTIONS_CHANGE

   ``outpost/tests/test_actions.py::test_changes_notify`` -- adding, disabling
   and removing notify once each, a change that changes nothing does not;
   ``test_disabled_actions_are_rejected`` and ``test_disabled_actions_say_why``
   -- a disabled action is rejected with its reason, which the announcement
   carries and enabling forgets; ``test_a_new_reason_notifies``;
   ``test_changed_actions_are_announced_to_all_clients``;
   ``outpost/tests/test_outpost.py::test_actions_may_change_from_another_thread``
   -- a change from another thread reaches a blip.

.. test:: Scripts declare actions on objects
   :id: TEST_OUTPOST_ACTIONS_REGISTER
   :status: implemented
   :component: outpost
   :verifies: REQ_OUTPOST_ACTIONS_REGISTER

   ``outpost/tests/test_actions.py::test_functions_become_actions_and_methods_those_of_registered_objects``
   -- a function is an action at once, with the first line of its docstring as
   description, a method one of each registered object;
   ``test_registering_announces_the_actions_once``.
