Outpost library
===============

How a script serves blip with the library of the outpost: serving, flow control
towards blip and the actions of a script.

.. req:: Serving blip from a script
   :id: REQ_OUTPOST_SERVE
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_REVIEW

   The library shall let a script serve blip from a thread of its own, from the
   event loop of an asyncio program, or for the length of a ``with`` block, and
   stop serving, which finishes the recording. It shall report an error to the
   script that starts it when it cannot serve, for example as the port is in
   use.

.. req:: Running until the end
   :id: REQ_OUTPOST_EXIT
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_REVIEW

   The library shall let a script wait until it is interrupted with Ctrl+C or
   stopped from another thread, and then stop serving. When the program ends
   without the script stopping the outpost, the outpost shall finish the
   recording.

.. req:: Waiting for blip
   :id: REQ_OUTPOST_WAIT_CLIENT
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF

   The library shall let a script wait until a blip is connected, for a time it
   gives at most, and tell whether one is.

.. req:: Waiting for room at blip
   :id: REQ_OUTPOST_DRAIN
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   The library shall let a script that sends faster than blip takes the
   messages, such as one that sends data of the past, wait until every
   connected blip has room for more, so that nothing is dropped for it. The
   wait shall end right away while no blip is connected, and when the blip it
   waits for disconnects.

.. req:: Messages for a slow blip
   :id: REQ_OUTPOST_QUEUE
   :status: implemented
   :component: outpost
   :satisfies: STK_LIVE_OBSERVE

   The outpost shall keep a limited number of messages waiting for each blip,
   10 000 unless the script sets another limit. For a blip that does not keep
   up, it shall drop the messages beyond the limit, with one warning, without
   delaying the script or the other blips, but keep the metadata, the actions
   and the results of actions.

.. req:: Messages together in a frame
   :id: REQ_OUTPOST_FRAMES
   :status: implemented
   :component: outpost
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   The outpost shall send the messages that wait for a blip together in one
   WebSocket frame, as a CBOR sequence, so that a busy target costs no frame
   per message. A blip that wants one message per frame shall get it by adding
   ``?batch=0`` to the path of the address it connects to.

.. req:: Changing actions at runtime
   :id: REQ_OUTPOST_ACTIONS_CHANGE
   :status: implemented
   :component: outpost
   :satisfies: STK_CONTROL

   A script shall add, replace and remove actions of the outpost while it
   serves, from any thread, and enable or disable them, with a reason that
   blip shows with a disabled action. The outpost shall reject the invocation
   of a disabled action with that reason, and announce the actions again to
   all blips after each change.

.. req:: Actions of objects
   :id: REQ_OUTPOST_ACTIONS_REGISTER
   :status: implemented
   :component: outpost
   :satisfies: STK_CONTROL

   A script shall declare actions as methods of its objects, which become
   actions of the outpost when the script registers the object, announced
   together once. The description of an action shall be the first line of the
   docstring of its function, unless the script gives one.
