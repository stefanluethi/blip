Time
====

The time cursor, recording and playback.

.. req:: Time cursor
   :id: REQ_VIS_CURSOR
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall show one time cursor in all views over time, which the user can
   set and drag, and which stays at the end of the shown time range until set.
   The user shall be able to release it again, with Escape or with Live, and
   it shall then follow the end of the range as before.

.. req:: Record, pause and play
   :id: REQ_VIS_PLAYBACK
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE, STK_REVIEW

   blip shall keep the received values and log records only while recording,
   which the user switches on and off without closing the connections. A
   recording shall start only while a connection is open, and starting it
   shall clear the data received before, after asking while that is an unsaved
   recording (:need:`REQ_FILE_UNSAVED`). blip shall let the user pause the
   shown time range and play it from there at the pace of the timestamps
   while recording goes on.

.. req:: Go live
   :id: REQ_VIS_LIVE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: An opened recording has no newest data to follow, but the user
      still wants to get back to its end and to let go of the cursor.

   The button Live shall follow the newest data while recording, and in an
   opened recording, or while not recording, show the end of the data
   ("Follow the end of the recording"). It shall be available whenever it
   changes something, also while the time cursor is set, and shall release the
   cursor. While recording and not live the time panel shall say how far the
   shown range is behind the newest data, such as "Paused, 12 s behind".

.. req:: Live range runs on without data
   :id: REQ_VIS_LIVE_RUNS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: When the target goes quiet the plots shall not freeze as if
      the connection were lost: the empty gap shows how long nothing came.

   While blip is recording, the shown time range follows live (Live on, not
   paused, not scrolled back) and at least one connection is open, the end of
   the shown range shall run on from the timestamp of the newest data at the
   pace of the wall clock, also when no data arrives, so that the plots keep
   scrolling and an empty gap grows at their right. When new data arrives, the
   end shall be the timestamp of the newest data again. In that state blip
   shall repaint at least 30 times a second. While paused, scrolled back, not
   recording or with no connection open, the end shall stay at the newest data
   and blip shall repaint only on input and when data arrives. Pausing while
   the end has run on past the newest data shall stop at the end that is shown,
   0 behind until data catches up, and Play or Live from there shall follow the
   newest data again, with the gap up to the present. Panning back from there
   shall pause and move the range by as much, however small the step, and panning
   forward shall go through the gap and follow live again at its end.

   The speed is measured by hand with ``kit/tests/baseline.rs`` (ignored), on
   one machine before and after.

.. req:: Play and pause
   :id: REQ_VIS_PLAY
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The button of the time panel shall show Pause while the shown range moves on,
   following the newest data while recording or playing from where it was paused,
   and Play otherwise. It shall be disabled without data, and in a recording at
   its end, where its hover shall say to move the range back to play from
   there.

.. req:: Length of the shown time range
   :id: REQ_VIS_WINDOW
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The length of the shown time range shall be one field, with a menu of round
   lengths from 10 ms to 1 h at its caret. The field shall read numbers with
   µs or us, ms, s or sec, m or min, h or hr and d, in any case, and apply
   the length when the user leaves the field. Text it cannot read shall stay
   in the field, outlined in the error colour, with the accepted forms on
   hover and the length unchanged. A length beyond the shortest or the longest
   shall be limited and marked in the same way, with the limits on hover.
   Leaving the field unchanged shall not undo a length set meanwhile.

.. req:: Reading the timeline
   :id: REQ_VIS_TIMELINE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   Pressing on the ruler of the timeline inside the shown range shall set the
   time cursor and keep the range. A gap without data shall say "No data for"
   and its length on hover. The pill of the hover and the first label of a
   ruler that starts a new day shall have the date. The timeline without data
   shall say what to do: "Connect to an outpost or open a recording" while not
   connected, "Press Record to collect data" while connected, "Waiting for
   data" while recording.

   The date in the hover pill is checked by hand.

.. req:: Window beyond the zoomed timeline
   :id: REQ_VIS_TIMELINE_BEYOND
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Zoomed in, the timeline shows a part of the data, and a thumb
      cut at its edge looks as if the shown range ends there.

   Where the shown time range goes on beyond the part of the data the timeline
   shows, the thumb shall end in a point on that side, on the left, the right
   or both. A range wholly outside the shown part shall be the small thumb at
   that edge, pointing outward. Without such a side, also while the timeline
   shows all data, the thumb shall have no point. The point shall be drawn in
   the fill and border of the thumb, in the light and the dark theme, with no
   hover text and no action, and grabbing the thumb and its edges shall work
   as before.

   The screenshot ``panel-time-zoomed`` is checked by eye.

.. req:: Record asks for attention
   :id: REQ_VIS_RECORD_HINT
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE, STK_CONFIDENCE
   :rationale: Samples arrive but are dropped until Record is pressed, which a
      new user does not know. Amber means a problem on every status dot, and a
      small dot does not draw the eye, so the whole button is emphasised.

   While a connection is open and blip is not recording, with or without data
   shown, the Record button shall be emphasised: filled with the strong text
   colour, with its label and its dot in the background colour and the dot in
   the colour of the label, never amber. Its hover shall say that the incoming
   data is dropped until Record is pressed when no data is shown, and that a
   click clears the data and records when data is shown. While recording, the
   button shall have a red label and dot, a red tint and a red border, and its
   hover shall say that a click stops. While no connection is open and blip is
   not recording, the button shall be plain and disabled.

   The emphasised Record button (inverted fill, no amber, also with data
   shown), its red look while recording, its plain disabled look while not
   connected and its hover texts are checked by hand.

.. req:: Live is inverted while following
   :id: REQ_VIS_LIVE_LOOK
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Live is lit as Record is, in the strong text colour and not in a
      hue, and two buttons lit at once would draw the eye twice.

   While the shown time range follows the newest data, the Live button shall be
   inverted as the Record button is (:need:`REQ_VIS_RECORD_HINT`): filled with
   the strong text colour, with its label in the background colour. Otherwise
   it shall be plain. Live and Record shall never be inverted at once.

.. req:: Zoom the timeline
   :id: REQ_VIS_TIMELINE_ZOOM
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   While the pointer is over the timeline, the mouse wheel shall zoom the part
   of the data it shows around the pointer, without changing the shown time
   range; scrolling up shall show a shorter part, and zooming out as far as all
   data shall show all of it again. Shift with the wheel, or a horizontal
   wheel, shall move the zoomed timeline along the data, and following the
   newest data once it reaches its end. While zoomed, a button at the end of the
   ruler shall show all data again ("Show all data on the timeline").

   The button that shows all data is checked by hand.

.. req:: Move and resize the range on the timeline
   :id: REQ_VIS_TIMELINE_THUMB
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The timeline shall show the shown time range as a thumb on its track.
   Dragging the thumb shall move the range. Dragging its left edge shall
   change the start and so the length of the range and keep its end, a live
   range staying live. Dragging its right edge shall move the end, within the
   data and the gap a live range has run on into, and pause the range there;
   holding it still shall change nothing.

.. req:: Jump on the timeline
   :id: REQ_VIS_TIMELINE_JUMP
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   Pressing the track of the timeline beside the thumb shall move the shown
   time range there, centred on the time pressed, and keep its length. Dragging
   on from there shall go on moving it.

.. req:: Scrub along the ruler
   :id: REQ_VIS_TIMELINE_SCRUB
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   While the user holds the pointer pressed on the ruler of the timeline and
   moves it along, the time cursor shall follow the pointer, within the time of
   the data, with the shown time range moving to keep it in view. The timeline
   shall keep its scale until the pointer is released, and the pill shall show
   the time of the cursor meanwhile.

   The pill is checked by hand.

.. req:: Data bars on the timeline
   :id: REQ_VIS_TIMELINE_BARS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The bars show at a glance when data arrived and how much, and
      the newest bar, which is still filling, must not make the others jump.

   The track of the timeline shall show what arrived, as a bar for each round
   step of time: the number of values per time in grey, and below it the log
   records in the colour of their levels, the most severe at the bottom, with
   warnings and errors stronger than the rest. The bars shall be scaled to the
   highest of the complete steps, so that the newest step, which is still
   filling, grows up to the others instead of rescaling them.

   The colours of the levels and the look of the bars are checked by hand.

.. req:: Log records on the timeline
   :id: REQ_VIS_TIMELINE_LOGS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   Hovering the bar of log records of a step of the timeline shall list the
   first of them with their time, level and message, say how many more there
   are, and say that a click goes to the most severe, or goes there if it is the
   only one. A click on the bar shall put the time cursor at the most severe
   record of the step, the first of them, and move the shown time range to show
   it if it is not shown.
