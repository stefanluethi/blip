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
   ``heatmaps_saved_with_a_fixed_or_no_range_load_to_the_same_scale`` that the
   line at the cursor keeps its points, width and styles as before.

.. test:: Equal axes of XY
   :id: TEST_BLIP_XY_EQUAL
   :status: draft
   :component: blip-kit
   :verifies: REQ_VIS_XY_EQUAL

   ``TODO`` -- checks that an XY view with Equal axes on shows a unit with the
   same length on both axes of a plot that is not square, and with it off (the
   default) fits each axis to its own range.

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
   :status: draft
   :component: blip-kit
   :verifies: REQ_VIS_XY_LINES

   ``kit/src/widgets/view/plot/tests.rs::patterns_of_long_lines_on_screen_become_solid``
   checks the line of each style, none for None, and
   ``line_styles_of_traces_no_longer_shown_are_forgotten`` that the styles are
   kept per trace. ``TODO`` -- checks that XY marks the points of a curve with
   Always, not with Never, and with Auto only while they are far enough apart,
   that a curve in the style None has its points marked with Never too, and that
   the style chosen in the section Line styles is drawn for that curve only.

.. test:: Arrays in an XY view
   :id: TEST_BLIP_XY_ARRAYS
   :status: draft
   :component: blip-kit
   :verifies: REQ_VIS_XY_ARRAYS

   ``kit/src/widgets/view/xy/tests.rs`` --
   ``a_single_array_is_plotted_over_its_indices`` checks that a single array
   needs no second trace; ``hovering_arrays_shows_the_element_under_the_pointer``
   the tooltip with the index and value of the element;
   ``showing_an_array_keeps_the_axes_of_the_traces`` that the other traces keep
   their axes meanwhile. ``TODO`` -- checks that the property Fade is disabled
   while an array is shown and enabled again after.

.. test:: Thinning of XY curves
   :id: TEST_BLIP_XY_THIN
   :status: implemented
   :component: blip-kit
   :verifies: REQ_VIS_XY_THIN

   ``kit/src/widgets/view/xy/tests.rs::thinning_out_keeps_the_last_point`` --
   thinning ten points to at most four leaves at most four, the last of them
   the newest. The limit of 20 000 points is the constant it is called with.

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
   :status: draft
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_SCALE

   ``kit/src/widgets/view/heatmap/tests.rs::colors_follow_the_scale`` checks the
   colour at each end and in the middle of the scale, past the ends, and for a
   null. ``TODO`` -- checks that the colour bar beside a heatmap shows the lowest,
   the middle and the highest value of the scale in use.

.. test:: Values in the cells of a Heatmap grid
   :id: TEST_BLIP_HEATMAP_CELLS
   :status: draft
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_CELLS

   ``TODO`` -- checks that a grid in a card where the cells are 40 points wide
   writes the value in each cell, and one where they are narrower writes none.

.. test:: Zoom and pan of a Heatmap grid
   :id: TEST_BLIP_HEATMAP_ZOOM
   :status: draft
   :component: blip-kit
   :verifies: REQ_VIS_HEATMAP_ZOOM

   ``TODO`` -- checks that the wheel over a grid zooms both its axes without
   Ctrl, that a drag pans it, and that a double click fits it to its card again.
