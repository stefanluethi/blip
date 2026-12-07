Surfaces
========

Tests of the requirements in :doc:`/requirements/system/surfaces`.

.. test:: The surfaces lie in order with the agreed values
   :id: TEST_BLIP_SF_SCALE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_SCALE

   ``kit/src/widgets/theme/tests.rs::the_surfaces_step_up_from_the_band_and_carry_the_edges_states_and_text``
   -- in both themes, the tokens named in the requirement have its values, and
   the relative luminance rises from ``band`` over ``canvas`` and ``panel`` to
   ``card``. That the other tokens kept their values is not asserted.

.. test:: The fill step carries the edge
   :id: TEST_BLIP_SF_EDGES
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_EDGES

   ``kit/src/widgets/theme/tests.rs::the_surfaces_step_up_from_the_band_and_carry_the_edges_states_and_text``
   -- in both themes, a contrast of at least 1.12:1 for ``band`` with
   ``canvas``, ``band`` with ``panel``, ``panel`` with ``canvas`` and ``card``
   with ``canvas``. That the areas are
   told apart without the lines, also with the side panes closed, is checked
   by eye in the screenshots in both themes (design review).

.. test:: The menu band
   :id: TEST_BLIP_SF_BAND
   :status: implemented
   :component: blip
   :verifies: REQ_APP_SF_BAND

   ``blip/src/app/tests.rs::the_bars_and_panes_are_told_apart_by_their_fills_without_lines``
   -- with ``egui_kittest`` on the whole app, in both themes: a rect filled
   ``band`` spans the app at its top, and no line segment runs along more than
   half of its lower edge.
   ``menu_entries_on_the_band_take_the_chosen_fill_on_hover_and_the_pressed_one``
   (same file) -- in both themes, the menu entry *File* on the band is painted
   in ``selected`` while hovered and in ``pressed`` while pressed.

.. test:: The bottom bar is one surface with the panes
   :id: TEST_BLIP_SF_BOTTOM
   :status: implemented
   :component: blip
   :verifies: REQ_APP_SF_BOTTOM

   ``blip/src/app/tests.rs::the_bars_and_panes_are_told_apart_by_their_fills_without_lines``
   -- with ``egui_kittest`` on the whole app, in both themes, with the side
   panes open and closed: a rect in the panel fill of the theme (``panel``)
   spans the app at its bottom, the two side panes (none when closed) are
   filled the same between the band and the bottom bar, a rect filled
   ``canvas``, the track of the timeline, lies in the bottom bar, and no line
   segment runs along more than half of the top edge of the bottom bar or of an
   edge of a side pane.

.. test:: The lines that go are not painted
   :id: TEST_BLIP_SF_NO_LINES
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_SF_NO_LINES

   ``kit/src/workbench/layout/tests.rs::a_tab_group_is_a_frame_on_the_canvas_and_only_views_are_cards``
   -- in both themes, no rect is painted as the last pixel row of a tab row,
   and no rect with an edge lies on the card of a view that is not selected.
   ``blip/src/app/tests.rs::the_bars_and_panes_are_told_apart_by_their_fills_without_lines``
   -- in both themes, no line segment runs along the edges of the side panes.
   ``kit/src/widgets/view/plotting/tests.rs::a_plot_has_no_frame_or_fill_of_its_own``
   -- the plot of the views (``base_plot``) paints no rect with a fill or an
   edge inside its own rect.
   ``kit/src/widgets/view/tests.rs::no_line_parts_the_sections_of_the_properties``
   -- the properties of a plot view paint no line segment. These two run in
   egui's default visuals only. The screenshots of the
   documentation, rendered again in both themes, are checked by eye in the
   design review.

.. test:: The lines that stay are painted
   :id: TEST_BLIP_SF_LINES_STAY
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_SF_LINES_STAY

   The layout and highlight tests that find the group frames, the edges of the
   selected view, the open tab and chosen buttons, and the focus ring still
   pass: ``kit/src/workbench/layout/tests.rs`` --
   ``a_tab_group_is_a_frame_on_the_canvas_and_only_views_are_cards`` (frames in
   ``border_strong``),
   ``the_selected_view_has_the_chosen_fill_on_its_title_bar_and_the_edge_on_its_card``
   and ``the_remaining_open_tab_of_a_card_is_marked_open_in_the_frame_the_open_tab_leaves``;
   ``kit/src/widgets/theme/tests.rs`` --
   ``hover_chosen_and_pressed_differ_in_both_themes`` and
   ``the_keyboard_focus_is_a_ring_of_the_text_colour_that_stands_out``. The
   frames of fields and buttons, the popup edges, the separators of menus and
   tooltips, the table rows, the plot grid and the thumb and ticks of the
   timeline are checked by eye in the screenshots in both themes.

.. test:: Text reaches AA on every surface
   :id: TEST_BLIP_SF_TEXT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_TEXT

   ``kit/src/widgets/theme/tests.rs::the_surfaces_step_up_from_the_band_and_carry_the_edges_states_and_text``
   -- in both themes, the contrast of ``text`` and of ``text_weak`` is at least 4.5:1 with ``band``,
   ``canvas``, ``panel``, ``card``, ``control``, ``popup``, ``hover`` and
   ``selected``.
