Plot and ranges
===============

Tests of the requirements in :doc:`/requirements/system/plot`.

.. test:: Ends of an axis are set alone and marked when wrong
   :id: TEST_BLIP_RANGE
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_RANGE

   ``kit/src/widgets/view/tests.rs`` -- ``an_end_is_a_finite_number_or_nothing``
   checks that a field sets an end only with a finite number and is empty to
   fit; ``text_that_is_no_end_stays_and_keeps_the_end`` that text that is no
   number stays in the field and leaves the end as it was;
   ``ends_out_of_order_blame_the_ends_set`` that ends set the wrong way round
   are blamed with the reason ("Min must be below Max, 4").
   ``kit/src/widgets/view/tests.rs::ends_over_fit_the_ends_that_are_not_set``
   and ``kit/src/widgets/view/plot/tests.rs::a_typed_end_overrides_the_fit_and_clearing_it_returns``
   -- Plot fits the end not set and shows the ends in use.
   ``kit/src/widgets/view/xy/tests.rs::an_axis_is_set_only_by_ends_in_order`` --
   an XY axis takes the ends set only in order, else it fits.
   ``kit/src/widgets/view/heatmap/tests.rs::each_end_of_the_colour_scale_is_set_alone_and_wrong_ends_are_left_out``
   and ``kit/src/widgets/view/distribution/tests.rs::each_end_of_the_range_is_set_alone_and_wrong_ends_are_left_out``
   -- the same for the colour scale and for the values binned.
   ``kit/src/widgets/view/heatmap/tests.rs::heatmaps_saved_with_a_fixed_or_no_range_load_to_the_same_scale``,
   ``kit/src/widgets/view/distribution/tests.rs::distributions_saved_with_a_fixed_or_no_range_load_to_the_same_bins`` and
   ``kit/src/widgets/view/xy/tests.rs::xy_plots_saved_before_the_new_properties_load_to_the_same_picture`` --
   presets saved with a fixed range, or none, load to the same picture. The
   outline in the error colour is checked by hand.

.. test:: Double click and drag on a plot, zoomed axis
   :id: TEST_BLIP_PLOT_AXES
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLOT_AXES

   ``kit/src/widgets/view/time_axis/tests.rs`` --
   ``a_double_click_leaves_the_time_as_it_was`` checks that a double click
   leaves a live range live and a cursor and range that were set as they were;
   ``a_vertical_drag_pans_no_time`` that a drag that goes vertically pans no
   time. ``kit/src/widgets/view/plot/tests.rs`` --
   ``a_vertical_drag_pans_the_y_axis_and_a_double_click_fits_it_again`` checks
   that a horizontal drag pans the time and a vertical one the y axis, and that
   a double click fits the y axis and leaves the time and the cursor. The row
   Zoomed with its button, and the zoomed range shown as the hints, are checked
   by hand.
   ``kit/src/widgets/view/heatmap/tests.rs::the_y_axis_at_the_cursor_stays_where_zoomed_until_a_double_click``
   -- the y axis of the array at the cursor stays where zoomed until a double
   click.

.. test:: Legends cannot hide traces and fit their room
   :id: TEST_BLIP_LEGEND
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_LEGEND

   ``kit/src/widgets/view/plotting/tests.rs::title_legend_entries_are_left_out_only_when_they_do_not_fit``
   -- whole entries are kept while they fit, the last one is cut where its name
   keeps enough room, else entries are left out for "…".
   ``kit/src/widgets/view/xy/tests.rs::the_legend_goes_to_a_corner_without_a_title_row``
   and ``kit/src/widgets/view/distribution/tests.rs::the_legend_names_the_traces_in_the_title_row_or_in_a_corner``
   -- the legend in a corner is painted only, so a click cannot hide a trace.
   ``kit/src/widgets/view/distribution/tests.rs::the_title_legend_cuts_the_names_and_keeps_the_unit``
   -- the names are cut before the unit at the end.
   ``kit/src/widgets/view/stats/tests.rs::the_hover_of_a_stat_has_all_its_digits``
   -- the hover of a statistic has all its digits. The unit left out for entries
   that fit, and the legend and tooltip of a Plot showing one sample, are
   checked by hand.

.. test:: The mouse wheel zooms the plot-like views
   :id: TEST_BLIP_PLOT_WHEEL
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLOT_WHEEL

   ``kit/src/widgets/view/time_axis/tests.rs::scrolling_a_time_plot_zooms_the_window``
   -- scrolling up around the pointer shows a shorter time range, scrolling down
   a longer one. ``kit/src/widgets/view/plot/tests.rs::the_wheel_with_alt_zooms_the_y_axis_only``
   -- with Alt the y axis zooms and the time range stays.
   ``kit/src/widgets/view/tests.rs::the_wheel_zooms_a_plot_along_both_axes_without_panning_it``
   -- a plot as XY and Heatmap show it zooms along both axes around the pointer
   without panning; ``kit/src/widgets/view/tests.rs::the_wheel_does_not_zoom_a_disabled_plot``
   -- a disabled plot does not zoom. States shares the time axis of Plot and is
   not tested on its own.

.. test:: Properties of the lines of a Plot
   :id: TEST_BLIP_PLOT_PROPS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLOT_PROPS

   ``kit/src/widgets/view/plot/tests.rs`` -- ``steps_hold_each_value`` checks
   that a curve of steps holds each value until the next sample;
   ``a_bool_trace_steps_also_under_linear`` that a bool trace steps under Linear
   and Step and a float one only under Step;
   ``points_are_marked_as_auto_always_and_never_say`` that Always marks the
   points, Never does not, and Auto marks them only at 8 points apart or more;
   ``nulls_leave_a_gap_or_are_connected_over`` that a null in a trace breaks the
   painted line in two under Gap and leaves one under Connect;
   ``the_y_axis_shows_the_shared_unit_unless_labelled`` that the y axis is
   labelled with the unit of the trace while Label is empty and with the typed
   label else; ``the_legend_goes_to_the_title_row_a_corner_or_nowhere`` that
   each placement gives its corner of the plot, Title the top right only in a
   view without a title row and Hidden none, and that only Title shows the trace
   in the title row. The Width of the lines is checked by hand.

.. test:: Line style of a trace
   :id: TEST_BLIP_PLOT_LINE_STYLE
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLOT_LINE_STYLE

   ``kit/src/widgets/view/plot/tests.rs`` --
   ``line_styles_of_traces_no_longer_shown_are_forgotten`` checks that the style
   of a trace is kept per trace and solid for one without;
   ``patterns_of_long_lines_on_screen_become_solid`` that dashed and dotted
   lines are drawn with their pattern, solid when too long on screen, and that
   None draws no line. ``kit/src/widgets/view/tests.rs::per_path_writes_the_bytes_of_the_old_newtypes``
   -- the styles are saved by path and load back. The row of each trace in the
   properties is checked by hand.

.. test:: Stats of the traces of a Plot
   :id: TEST_BLIP_PLOT_STATS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_PLOT_STATS

   ``kit/src/widgets/view/stats/tests.rs`` --
   ``levels_are_weighted_by_the_time_each_value_holds`` checks Min, Max, Mean and
   RMS weighted by the time each value holds; ``frequency_and_duty_come_from_the_edges``,
   ``a_cycle_needs_three_edges`` and ``noise_around_the_mid_level_makes_no_edges``
   that Frequency, Period and Duty come from full cycles around the mid level
   with a hysteresis; ``the_next_stat_starts_anew_for_another_trace`` the stat
   that a new row starts with; ``stats_are_written_in_their_units`` how they are
   written. ``kit/src/widgets/view/plot/tests.rs::stats_of_shown_traces_are_shown_below_the_plot``
   -- the chips below the plot, a dash for a stat without a value, and the stats
   of a trace not shown kept but not shown;
   ``kit/src/widgets/view/plot/tests.rs::stats_are_saved_with_the_plot`` -- they
   are saved with the layout. The buttons that add and remove a stat are
   checked by hand.

.. test:: The curve is drawn from buckets of time
   :id: TEST_BLIP_PLOT_M4
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_PLOT_M4, REQ_VIS_PLOT_SPARSE

   ``kit/src/widgets/view/plot/tests.rs::the_curve_is_drawn_from_buckets_of_time_and_sparse_ones_as_they_are``,
   two rows on a store of the test that records its queries: a million samples in
   the shown second, and about three per bucket. The curve of a plot 400 points
   wide asks for 800 buckets of the shown range whose first aggregates are the
   first, min, max and last, for the sample at or before 1 ns before the range and
   the one at or after 1 ns after it, and for the raw samples of the range (at
   most 3 200) in the sparse row only. In both rows the points go in the order of
   their times, a spike of one sample is drawn at its time and value, the first
   and last points are the samples just before and after the range, and no line
   joins two points across a stretch of nulls. In the sparse row the points are
   those of the old drawing, bit for bit: the samples of the range and one beyond
   each end, nulls as NaN. ``kit/tests/store.rs::a_plot_reads_another_store_and_asks_for_what_it_shows``
   -- a plot asks another store for buckets of the shown range, 2 to 800 of them,
   and never for all samples.
   ``kit/src/store/query/answer/tests.rs::a_curve_keeps_a_spike_among_samples_of_one_time``
   -- the samples 0, 100 and 0 at one time give the points 0, 100 and 0 at that time.
