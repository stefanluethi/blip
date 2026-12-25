Control
=======

Actions that targets announce and blip invokes.

.. req:: Announce actions
   :id: REQ_CTRL_ANNOUNCE
   :status: implemented
   :component: proto, outpost
   :satisfies: STK_CONTROL

   The target shall announce the actions it can carry out with their
   parameters (bool, integer, float, choice or string, with bounds, unit and
   default), an optional readback trace, whether they need confirmation and
   whether they are enabled. Each announcement shall replace the previous one,
   and blip clients connecting later shall get the latest.

.. req:: Invoke actions
   :id: REQ_CTRL_ACTION
   :status: implemented
   :component: blip, outpost
   :satisfies: STK_CONTROL

   blip shall send invocations of announced actions with their arguments to
   the connected target. The outpost shall check the arguments against the
   parameters and carry out the invocations of an action one after another in
   the order they arrived.

.. req:: Action feedback
   :id: REQ_CTRL_FEEDBACK
   :status: implemented
   :component: blip, outpost
   :satisfies: STK_CONTROL

   The target shall answer each invocation to the client that sent it with
   whether it carried it out or the reason it rejected it. blip shall show
   whether the latest invocation of an action is pending, accepted, rejected
   with the reason, or unanswered after a timeout. The outpost shall not
   send log records about invocations.

.. req:: Actions view
   :id: REQ_CTRL_VIEW
   :status: implemented
   :component: blip
   :satisfies: STK_CONTROL

   blip shall offer a view of actions placed with the layout, showing buttons,
   checkboxes, choices, sliders, number and text fields by the kinds of their
   parameters, and the value of their readback traces. Sliders shall send
   while dragged at a limited rate, actions with several parameters shall by
   default be sent with a separate Send button, marked with a paper plane
   (:need:`REQ_CTRL_SENDING`). The user shall choose the actions a view
   shows in the tree of the traces, where actions are marked as such, per
   view the connection the actions are sent to, and per action whether it has
   the readback trace announced.

.. req:: Actions only on request
   :id: REQ_CTRL_SAFE
   :status: implemented
   :component: blip
   :satisfies: STK_CONTROL

   blip shall send an action only when the user operates its input, never on
   its own at startup or on reconnecting, ask before sending actions that
   need confirmation (:need:`REQ_CTRL_CONFIRM`), and disable actions while not
   connected, while not recording, so that the recording shows what the actions
   did, or while the target cannot carry them out. While connected but not
   recording, the view shall say "Start recording to carry out actions".

.. req:: Typed numbers are sent with Enter
   :id: REQ_CTRL_TYPED
   :status: implemented
   :component: blip
   :satisfies: STK_CONTROL
   :rationale: A number half typed, or left by a click elsewhere, must not
      reach the target (:need:`REQ_CTRL_SAFE`).

   A number typed in a field of an action, also the one beside a slider, shall be
   sent only with Enter. Leaving the field in another way, such as a click
   elsewhere, shall keep the number as a draft, marked as unsent, until Enter in
   the field sends it or the number is changed back.

.. req:: One run at a time
   :id: REQ_CTRL_PENDING
   :status: implemented
   :component: blip
   :satisfies: STK_CONTROL

   The button Run of an action shall be disabled until the target has answered
   the invocation before, with "Waiting for the target to answer" on hover, so
   that a double click runs it once.

.. req:: Confirm an action in two steps
   :id: REQ_CTRL_CONFIRM
   :status: implemented
   :component: blip-kit
   :satisfies: STK_CONTROL
   :rationale: An action such as a reboot must not be sent by a click made by
      mistake (:need:`REQ_CTRL_SAFE`).

   The button of an action that needs confirmation shall select it instead of
   sending it, and show its description. The button shall then turn into Cancel,
   with beside it a button "Run <name>", or "Send <name>" for an action with
   parameters, that sends it. The selection shall lapse after 6 seconds, and
   Cancel, the key Escape, a change of an input of the action or the target
   disabling the action shall cancel it.

.. req:: Send an action with several parameters on change
   :id: REQ_CTRL_SENDING
   :status: implemented
   :component: blip-kit
   :satisfies: STK_CONTROL

   For each action with several parameters that needs no confirmation, the
   properties of an actions view shall have the choice Sending in the section of
   that name: Send button, the default, or On change. With On change the action
   shall be sent with all its inputs each time one of them changes, at most ten
   times a second, and have no Send button.

.. req:: Slider or field for a bounded number
   :id: REQ_CTRL_NUMBER
   :status: implemented
   :component: blip-kit
   :satisfies: STK_CONTROL

   For each number of an action that has both a minimum and a maximum, the
   properties of an actions view shall have the choice Slider or Field in the
   section Number inputs, Slider being the default. A Field shall be typed in or
   dragged, within the bounds.

.. req:: Checked actions that are not announced
   :id: REQ_CTRL_MISSING
   :status: implemented
   :component: blip-kit
   :satisfies: STK_CONTROL

   An actions view shall keep the row of an action the user checked that the
   outpost it sends to does not announce, with its name and "Not announced by"
   that outpost, or "Not announced by any outpost" while none is chosen, and no
   input, until it is announced again.
