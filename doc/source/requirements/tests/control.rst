Control
=======

Tests of the requirements in :doc:`/requirements/system/control`.

.. test:: Action messages encode as plain CBOR
   :id: TEST_PROTO_ACTIONS
   :status: implemented
   :component: proto
   :verifies: REQ_CTRL_ANNOUNCE, REQ_CTRL_FEEDBACK

   ``proto/src/action.rs`` unit tests -- encode invocations and results as
   the documented CBOR maps, parameter kinds as strings or maps, and decode
   announcements whose optional fields are left out.

.. test:: Outpost announces, checks and carries out actions
   :id: TEST_OUTPOST_ACTIONS
   :status: implemented
   :component: outpost
   :verifies: REQ_CTRL_ANNOUNCE, REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_OUTPOST_PROTOCOL

   ``outpost/tests/test_actions.py`` -- takes the parameters of actions from
   their type hints and rejects unsupported ones, checks and converts
   arguments, rejects disabled actions and those that raise, sends the
   actions to connecting clients and changed ones to all, answers only the
   invoking client, logs to all, and runs a slow action without holding up
   others.

.. test:: blip invokes actions and shows their outcome
   :id: TEST_BLIP_ACTIONS
   :status: implemented
   :component: blip
   :verifies: REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_VIEW, REQ_CTRL_SAFE

   ``kit/src/store/actions.rs``, ``kit/src/widgets/view/actions.rs`` and
   ``kit/src/widgets/view/trace_selection.rs`` tests -- send invocations with new
   ids, show only the outcome of the latest invocation of an action of an
   outpost, time out unanswered ones, send at most every interval while
   dragging and the final value on release; send buttons and checkboxes right
   away and actions with several parameters with their Send button, ask before
   confirmed actions, disable actions while disconnected, while not recording
   (``actions_are_carried_out_only_while_recording`` in
   ``kit/src/widgets/view/actions/tests.rs``, with the hint "Start recording to
   carry out actions" while connected) or disabled, and
   start inputs from the readback or the default; send the actions to the
   outpost chosen for the view, by default each to the first announcing it
   with an open connection, show and follow the announced readback unless
   turned off, choose both in the properties, keep the inputs per outpost,
   show no actions in new views until checked, list the actions in the
   tree of the traces, also those shown but not announced, and check them
   there only for actions views.

.. test:: Typed numbers are sent with Enter and a run once
   :id: TEST_BLIP_ACTIONS_SEND
   :status: implemented
   :component: blip
   :verifies: REQ_CTRL_TYPED, REQ_CTRL_PENDING

   ``kit/src/widgets/view/actions/tests.rs`` --
   ``typed_numbers_are_sent_on_enter_only`` and
   ``typed_integers_are_sent_exactly_on_enter`` check that a number typed in a
   field is sent with Enter; ``typed_numbers_left_without_enter_stay_unsent_drafts``
   that integers and floats left by a click elsewhere send nothing, stay marked
   "Changed" with "Enter to send", are sent by Enter in the field, and that an
   Enter without a draft sends nothing; ``typed_integers_are_marked_until_entered``
   the mark; ``a_pending_run_cannot_be_sent_again`` that a double click on Run
   sends once, Run is disabled until the answer, and runs again after it.

.. test:: Actions that need confirmation are confirmed in two steps
   :id: TEST_BLIP_ACTIONS_CONFIRM
   :status: implemented
   :component: blip-kit
   :verifies: REQ_CTRL_CONFIRM

   ``kit/src/widgets/view/actions/tests.rs`` --
   ``confirmed_actions_are_selected_then_carried_out_in_their_row`` checks that
   the button selects the action, shows its description and sends nothing, and
   "Run reboot" sends it once; ``selected_actions_are_cancelled_or_lapse`` that
   Cancel, Escape and the lapse of 6 seconds cancel the selection without
   sending; ``selected_actions_lapse_once_disabled`` that an action the target
   disables is no longer selected; ``confirmed_forms_send_their_values_and_lapse_when_changed``
   that "Send move" sends the values of an action with parameters and a change of an
   input cancels the selection.

.. test:: Actions with several parameters are sent on change
   :id: TEST_BLIP_ACTIONS_SENDING
   :status: implemented
   :component: blip-kit
   :verifies: REQ_CTRL_SENDING

   ``kit/src/widgets/view/actions/tests.rs`` --
   ``actions_with_several_parameters_are_switched_to_be_sent_on_change`` checks
   that the section Sending offers Send button and On change once an action with
   several parameters is announced, and switches between them;
   ``several_parameters_chosen_to_be_sent_on_change_are_sent_at_most_every_interval``
   that On change shows no Send button, sends all inputs with each change and
   holds a change back until the interval of a tenth of a second has passed;
   ``several_parameters_are_sent_with_the_send_button`` the default.

.. test:: Slider or field for a bounded number
   :id: TEST_BLIP_ACTIONS_NUMBER
   :status: implemented
   :component: blip-kit
   :verifies: REQ_CTRL_NUMBER

   ``kit/src/widgets/view/actions/tests.rs`` --
   ``number_inputs_list_bounded_numbers_as_sliders_until_field_is_chosen`` checks
   that the section Number inputs lists the integer and the number with both
   bounds and not those with one bound or none, with Slider chosen for both, and
   that clicking Field chooses it for that number only;
   ``a_number_field_keeps_its_number_within_the_bounds`` that a number chosen as
   Field shows a field and no slider, and that a number typed above the maximum
   or below the minimum is kept at that bound, for an integer and a float.

.. test:: Checked actions that are not announced keep a row
   :id: TEST_BLIP_ACTIONS_MISSING
   :status: implemented
   :component: blip-kit
   :verifies: REQ_CTRL_MISSING

   ``kit/src/widgets/view/actions/tests.rs::chosen_actions_show_also_when_not_announced``
   -- an action checked but announced by no outpost shows its name and "Not announced
   by any outpost", and one the chosen outpost does not announce "Not announced by
   robby".
