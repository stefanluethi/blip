Time
====

Tests of the requirements in :doc:`/requirements/system/time`.

.. test:: Time cursor is set and dragged
   :id: TEST_BLIP_CURSOR
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_CURSOR

   ``kit/src/widgets/time.rs``, ``kit/src/widgets/view/time_axis.rs`` and
   ``kit/src/store/sorted.rs`` tests --
   keep the cursor at the end of the range until set, stop live mode when it
   is set, and click and drag it in a plot without panning the plot.
   ``kit/src/widgets/time/tests.rs::releasing_the_cursor_keeps_the_window`` --
   releasing the cursor puts it back at the end and leaves the window where
   it is. ``blip/src/app/tests.rs::escape_releases_the_cursor_once_the_connections_are_closed``
   -- Escape releases the cursor only once the connections list is closed.
   ``kit/src/widgets/view/time_axis/tests.rs::a_double_click_leaves_the_time_as_it_was``
   -- a double click on a plot leaves the range and the cursor, set or not, as
   they were.

.. test:: Recording is switched, the time range paused and played
   :id: TEST_BLIP_PLAYBACK
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLAYBACK

   ``blip/src/app.rs``, ``kit/src/widgets/time.rs``,
   ``kit/src/widgets/view/time_axis.rs``, ``kit/src/store/sorted.rs`` and
   ``kit/src/store.rs`` tests --
   drop values and log records while not recording but keep units,
   actions and answers, start a recording only while connected, clearing the
   data but the latest units and actions, which are recorded again, stop
   recording when a recording file is opened, keep a paused range while data
   arrives, play on from it with the cursor without skipping ahead by the
   paused time, return to live mode at the newest data, pause when panning or
   setting the cursor but not when zooming, also with the mouse wheel over a
   plot, stay unchanged when zooming beyond the shortest or longest window, and
   switch with the buttons of the bottom panel; ``kit/src/store/session/tests.rs``
   and ``blip/src/app/tests.rs::record_asks_before_it_drops_an_unsaved_recording``
   -- starting a recording asks while the data is an unsaved recording.

.. test:: Live follows the data or shows the end
   :id: TEST_BLIP_LIVE
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_LIVE

   ``kit/src/widgets/time/tests.rs`` --
   ``live_releases_a_set_cursor_in_a_recording`` checks that Live is not
   available at the end of a recording without a cursor, becomes available when
   the cursor is set, releases it, and is available while recording;
   ``the_window_shows_how_far_it_is_behind_the_newest_data`` that the panel
   tells how far the range is behind while it does not follow;
   ``the_buttons_pause_and_go_live``.

.. test:: The live range runs on without data
   :id: TEST_BLIP_LIVE_RUNS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_LIVE_RUNS

   ``kit/src/widgets/time`` unit test
   ``the_live_window_runs_on_without_data_while_recording_and_connected`` --
   recording, live and connected, 0.5 s of frame time without new data move
   the end 0.5 s past the newest data and a repaint within 1/30 s is asked
   for; paused, scrolled back, not recording or not connected the end stays
   where it was (at the newest data, or where scrolled back) and no repaint is
   asked for; after new data the end is its timestamp and runs on from there;
   pausing stops the range where it ran to, which is 0 behind, and playing on
   from there is live again.

.. test:: The running live range costs no speed
   :id: TEST_BLIP_LIVE_RUNS_SPEED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_LIVE_RUNS

   By hand with ``kit/tests/baseline.rs`` (ignored, run on its own, not part of
   ``check.sh`` or the workflows), run on 2026-11-27 with
   ``cargo test --release -p blip-kit --test baseline -- --ignored --nocapture --test-threads=1``,
   three runs each, alternating, before and after the change on one machine
   under load (load average 2.5 to 9). Plot frame time without the change
   0.75 / 0.82 / 3.38 ms, with it 0.81 / 0.83 / 0.92 ms (medians 0.82 and
   0.83); ingest 1.05 / 1.32 / 1.63 million samples/s without, 1.39 / 1.60 /
   1.61 with. The plot test does not reach the new code. Everything is within
   10 %.

.. test:: Play is offered only where something can move
   :id: TEST_BLIP_PLAY
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLAY

   ``kit/src/widgets/time/tests.rs::play_shows_only_while_something_moves_and_needs_data``
   -- in an opened recording at its end nothing moves and Play is not
   available; while recording live moves on; moved back it plays from there;
   without data there is nothing to play. ``blip/src/app/tests.rs::space_plays_and_pauses``
   -- Space does what the button does.

.. test:: The window length is a field with presets
   :id: TEST_BLIP_WINDOW
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_WINDOW

   ``kit/src/widgets/time/tests.rs`` --
   ``the_window_field_keeps_and_marks_what_it_cannot_read`` checks that "5 Sec"
   sets 5 s, that "5 parsecs" stays in the field with the accepted forms on
   hover and the length unchanged, and that "30 d" is limited and marked with
   the limits on hover; ``the_window_presets_set_round_lengths``;
   ``durations_are_formatted_short_and_read_back`` that the units read in any
   case; ``leaving_the_window_field_unchanged_keeps_a_length_set_meanwhile``.

.. test:: The timeline tells about gaps, days and no data
   :id: TEST_BLIP_TIMELINE_READING
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE

   ``kit/src/widgets/time/timeline/tests.rs`` --
   ``pressing_on_the_ruler_within_the_window_keeps_it``;
   ``hovering_a_gap_tells_how_long_it_lasts`` ("No data for" and the length);
   ``the_first_label_of_a_new_day_has_the_date``;
   ``the_empty_timeline_says_how_to_get_data`` ("Press Record to collect
   data", and the hints for not connected and for recording). The date in the
   hover pill is checked by hand.

.. test:: The thumb points to where the range goes on beyond the timeline
   :id: TEST_BLIP_TIMELINE_BEYOND
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_TIMELINE_BEYOND

   ``kit/src/widgets/time/timeline`` unit test
   ``the_thumb_points_to_where_the_window_goes_on_beyond_the_zoomed_timeline``
   -- the logic that decides which sides of the thumb are pointed, on a
   timeline zoomed to 10 to 30 s: a range cut at the left, at the right and at
   both edges of the shown part marks those sides; a range wholly outside to
   the left or to the right marks the outer side only; a range inside the
   shown part, a range that ends a microsecond after the timeline (a live
   range, but for rounding), and a cut range while the timeline shows all
   data mark no side. ``blip/src/app/screenshots.rs`` ``screenshots_panels``
   -- the screenshot ``panel-time-zoomed`` of the timeline zoomed in on the
   newest 12 s of a live 20 s range, pointed at the left, in the light and the
   dark theme, checked by eye; grabbing and dragging the thumb is covered by
   the existing tests of the timeline.

.. test:: Record asks for attention while data is dropped
   :id: TEST_BLIP_RECORD_HINT
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_VIS_RECORD_HINT

   ``kit/src/store/session/tests.rs::a_session_waits_for_record_while_connected_without_samples``
   -- the session waits for Record while a source is connected, not recording
   and without samples, and not while recording or once samples are shown.
   ``kit/src/widgets/time/timeline/tests.rs::the_empty_timeline_says_how_to_get_data``
   -- the timeline says so. The emphasised Record button (inverted fill, label and dot
   in the background colour, no amber, also with data shown), its red look while
   recording, its plain disabled look while not connected and its hover texts are
   checked by hand.

.. test:: Live is inverted while following
   :id: TEST_BLIP_LIVE_LOOK
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_VIS_LIVE_LOOK

   ``kit/src/widgets/time/tests.rs::live_is_inverted_only_while_following_the_newest_data``
   -- while recording, Live is filled with the strong text colour while the range
   follows the newest data and not while it is paused, scrolled back or the
   cursor is set. ``blip/src/app/tests.rs::record_and_live_are_never_inverted_at_once``
   -- of the four states of connected and recording, Record is inverted only
   while connected and not recording, Live only while recording, never both.
   Live never needs the chosen look, as the two cannot be inverted at once.

.. test:: The wheel zooms and moves the timeline
   :id: TEST_BLIP_TIMELINE_ZOOM
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE_ZOOM

   ``kit/src/widgets/time/timeline/tests.rs`` --
   ``scrolling_zooms_the_timeline_and_not_the_window`` checks that the wheel
   zooms the timeline around the pointer and leaves the shown range, that
   scrolling sideways moves it and follows the newest data at its end, and that
   zooming out as far as all data shows all data again;
   ``scrolling_a_little_at_a_time_zooms_in_from_all_data``.
   ``kit/src/widgets/time/tests.rs::the_wheel_is_taken_for_the_timeline_only_while_it_is_hovered``
   -- the wheel and Shift with the wheel are the timeline's only while it is
   hovered, not with Ctrl. The button that shows all data is checked by hand.

.. test:: Dragging the thumb of the timeline
   :id: TEST_BLIP_TIMELINE_THUMB
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE_THUMB

   ``kit/src/widgets/time/timeline/tests.rs`` --
   ``dragging_the_thumb_moves_the_window`` checks that a drag of the thumb moves
   the range; ``dragging_the_start_of_the_thumb_lengthens_the_window_and_stays_live``
   that its left edge changes the start, keeps the end and stays live;
   ``dragging_the_end_of_the_thumb_pauses_the_window_there`` that its right edge
   moves the end and pauses.

.. test:: Pressing beside the thumb moves the range there
   :id: TEST_BLIP_TIMELINE_JUMP
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE_JUMP

   ``kit/src/widgets/time/timeline/tests.rs::pressing_the_track_beside_the_thumb_centres_the_window_there``
   -- a click on the track beside the thumb centres the shown range of 20
   seconds on the time pressed, and a drag from there moves it on by the
   distance dragged.

.. test:: Scrubbing along the ruler
   :id: TEST_BLIP_TIMELINE_SCRUB
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE_SCRUB

   ``kit/src/widgets/time/timeline/tests.rs::scrubbing_along_the_ruler_moves_the_cursor_within_the_data``
   -- while pressed on the ruler, the time cursor follows the pointer, stays at
   the first or newest data when the pointer goes beyond them, and the shown
   range contains it; data that arrives meanwhile leaves the scale as it was
   until the release, after which a press uses the new scale. The pill is
   checked by hand.

.. test:: Data bars of the timeline
   :id: TEST_BLIP_TIMELINE_BARS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE_BARS

   ``kit/src/widgets/time/timeline/tests.rs::the_filling_newest_bin_does_not_rescale_the_bars``
   -- the bars are scaled to the complete steps, so a burst in the newest step
   rescales none of them. The colours of the levels and the look of the bars
   are checked by hand.

.. test:: Log records on the timeline
   :id: TEST_BLIP_TIMELINE_LOGS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_TIMELINE_LOGS

   ``kit/src/widgets/time/timeline/tests.rs::clicking_the_bar_of_a_log_record_goes_to_it``
   -- a click on the bar of a record puts the cursor at its time and moves the
   range to show it. ``kit/src/widgets/time/timeline/tests.rs::hovering_the_bar_of_log_records_lists_them``
   -- hovering the bar of one record lists its time, level and message and
   "Click to go there"; with ten records in the step it lists the first eight,
   "and 2 more" and "Click to go to the most severe".
