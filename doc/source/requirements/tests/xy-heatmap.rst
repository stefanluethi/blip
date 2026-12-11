XY and Heatmap
==============

Tests of the requirements in :doc:`/requirements/system/xy-heatmap`.

.. test:: XY axes, curves and legend
   :id: TEST_BLIP_XY_PROPS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_XY_PROPS

   ``kit/src/widgets/view/xy/tests.rs`` --
   ``a_curve_takes_the_x_trace_chosen_or_swaps_with_the_trace_chosen`` and
   ``a_y_trace_chosen_swaps_with_the_y_trace_of_the_curve`` check the choices of
   the X and the Y trace of a curve in the section Axes;
   ``an_axis_is_set_only_by_ends_in_order``;
   ``the_legend_goes_to_a_corner_without_a_title_row`` that the legend is in the
   title row or in a corner as chosen; ``xy_plots_saved_before_the_new_properties_load_to_the_same_picture``
   that older XY plots load to the same picture. The sections X axis and Y axis
   with their Label and the absence of hover rulers are checked by hand.

.. test:: Heatmap at the cursor and its grid
   :id: TEST_BLIP_HEATMAP_PROPS
   :status: implemented
   :component: blip
   :verifies: REQ_VIS_HEATMAP_PROPS

   ``kit/src/widgets/view/heatmap/tests.rs`` --
   ``the_y_axis_at_the_cursor_stays_where_zoomed_until_a_double_click``;
   ``a_grid_fills_its_frame_with_square_cells_only_while_they_fill_half_of_it``
   (4 × 4 cells stretch in a wide frame, stay square in a frame that they fill
   two thirds of, and a small array in a tall card fills it);
   ``the_wheel_zooms_a_grid_a_drag_pans_it_and_a_double_click_fits_it`` that a
   grid shown first fits its frame with square cells;
   ``heatmaps_saved_with_a_fixed_or_no_range_load_to_the_same_scale`` that the
   line at the cursor keeps its points, width and styles as before.

.. test:: Equal axes of XY
   :id: TEST_BLIP_XY_EQUAL
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_XY_EQUAL

   ``kit/src/widgets/view/xy/tests.rs`` --
   ``equal_axes_give_a_unit_the_same_length_on_both`` checks that Equal axes is
   off by default, that with it on the line from (0, 0) to (9, 9) is as wide as
   high on the screen of a plot that is not square, and that with it off the
   line spans the same part of the width and of the height of the plot, each
   axis fitted to its own range.

.. test:: Trail of an XY curve
   :id: TEST_BLIP_XY_TRAIL
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_XY_TRAIL

   ``kit/src/widgets/view/xy/tests.rs`` --
   ``the_trail_fades_towards_the_oldest_step`` checks that the newest step of a
   trail is opaque and the older ones fade out by the Fade set;
   ``trail_steps_join_and_end_where_the_pattern_repeats``,
   ``a_gap_starts_the_pattern_and_a_pending_step_again`` and
   ``a_point_joined_to_one_step_is_not_drawn_again_as_a_dot`` that the steps of a
   trail join without a gap, also with a dashed or dotted line;
   ``layouts_without_the_new_properties_fade_as_before`` that a saved XY plot
   without Fade loads with the default of 85 %.

.. test:: Points and line styles of XY
   :id: TEST_BLIP_XY_LINES
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_XY_LINES

   ``kit/src/widgets/view/plot/tests.rs::patterns_of_long_lines_on_screen_become_solid``
   checks the line of each style, none for None, and
   ``line_styles_of_traces_no_longer_shown_are_forgotten`` that the styles are
   kept per trace. ``kit/src/widgets/view/xy/tests.rs`` --
   ``points_are_marked_as_chosen_and_always_without_a_line`` that XY marks every
   point of a curve with Always, none with Never, with Auto 10 points in a plot
   about 350 points wide but not 100, and every point of a curve in the style
   None, which has no line, with Never; ``a_line_style_is_drawn_for_its_curve_only``
   that a curve whose y trace has the style Dashed, as the section Line styles
   sets it, is drawn in dashes while the other curve stays a solid line.

.. test:: Arrays in an XY view
   :id: TEST_BLIP_XY_ARRAYS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_XY_ARRAYS

   ``kit/src/widgets/view/xy/tests.rs`` --
   ``a_single_array_is_plotted_over_its_indices`` checks that a single array
   needs no second trace; ``hovering_arrays_shows_the_element_under_the_pointer``
   the tooltip with the index and value of the element;
   ``showing_an_array_keeps_the_axes_of_the_traces`` that the other traces keep
   their axes meanwhile; ``fade_is_disabled_while_arrays_are_shown`` that the
   field Fade in the properties is disabled while an array is among the shown
   traces and enabled again once it is not.

.. test:: Thinning of XY curves
   :id: TEST_BLIP_XY_THIN
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_XY_THIN

   ``kit/src/store/query/engine/tests.rs::a_join_pairs_y_with_x_current_then_and_keeps_every_nth_with_the_newest``
   -- a join thinned to at most a limit of points keeps every n-th pair, the
   last of them the newest. The limit of 20 000 points is the constant it is called with.

.. test:: Show of a one-dimensional array in a Heatmap
   :id: TEST_BLIP_HEATMAP_MODE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_MODE

   ``kit/src/widgets/view/heatmap/tests.rs`` --
   ``hovering_a_heatmap_shows_the_framed_tooltip`` shows a one-dimensional
   array Over time, with the time as header of the tooltip of a band, and At
   cursor, with the element index as header, and a two-dimensional one as a
   grid; ``the_y_axis_at_the_cursor_stays_where_zoomed_until_a_double_click``
   shows the line at the cursor.

.. test:: Colour map and colour bar of a Heatmap
   :id: TEST_BLIP_HEATMAP_SCALE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_SCALE

   ``kit/src/widgets/view/heatmap/tests.rs::colors_follow_the_scale`` checks the
   colour at each end and in the middle of the scale, past the ends, and for a
   null; ``the_colour_bar_is_labelled_with_the_lowest_middle_and_highest_value``
   that the colour bar beside a grid is labelled 0, 11 and 22 from the bottom up
   for a scale fitted to the values 0 to 22, and -10, 10 and 30 for a scale set
   from -10 to 30.

.. test:: Values in the cells of a Heatmap grid
   :id: TEST_BLIP_HEATMAP_CELLS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_CELLS

   ``kit/src/widgets/view/heatmap/tests.rs`` --
   ``grid_cells_at_least_40_points_wide_show_their_values`` checks that a 3 × 3
   grid in a card of 400 × 300 points, whose cells are at least 40 points wide,
   writes the value of each cell once, in the colour that reads on its colour
   on the map, and that in a card of 200 × 200, whose cells are narrower, it
   writes none.

.. test:: Zoom and pan of a Heatmap grid
   :id: TEST_BLIP_HEATMAP_ZOOM
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_ZOOM

   ``kit/src/widgets/view/heatmap/tests.rs`` --
   ``the_wheel_zooms_a_grid_a_drag_pans_it_and_a_double_click_fits_it`` checks
   that the wheel without Ctrl over a grid makes it more than 10 % wider and
   higher, that a drag of (30, 20) points moves it by as much without changing
   its size, and that a double click paints it where a grid fitted to its
   frame is.
