Surfaces
========

Tests of the requirements in :doc:`/requirements/system/surfaces`.

.. test:: The surfaces lie in order with the agreed values
   :id: TEST_BLIP_SF_SCALE
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_SF_SCALE

   ``kit/src/widgets/theme/tests.rs::the_surfaces_step_up_from_the_band_and_carry_the_edges_and_text``
   -- in both themes, the tokens named in the requirement have its values
   (``text_weak`` #484e55 and #b2b2c3 included), and the relative luminance
   rises from ``band`` over ``canvas`` and ``panel`` to ``card``. That the
   other tokens kept their values is not asserted.
   ``blip/tests/web.rs::the_page_takes_the_colours_of_the_theme`` -- the web
   page around the app takes the same values: in ``blip/index.html`` the
   browser's theme colour is ``band`` and the background ``canvas``, of the
   light and of the dark theme, and in the web manifest those of the light one.

.. test:: The fill step carries the edge
   :id: TEST_BLIP_SF_EDGES
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_EDGES

   ``kit/src/widgets/theme/tests.rs::the_surfaces_step_up_from_the_band_and_carry_the_edges_and_text``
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
   ``menu_entries_on_the_band_take_the_hover_fill_and_the_pressed_one`` (same
   file) -- in both themes, the only fill under the menu entry *File* on the
   band is ``hover`` while hovered and ``pressed`` while pressed.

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

   The layout and highlight tests that find the group frames, the edge of the
   selected view and the focus ring still pass: ``kit/src/workbench/layout/tests.rs`` --
   ``a_tab_group_is_a_frame_on_the_canvas_and_only_views_are_cards`` (frames in
   ``border_strong``),
   ``the_selected_view_has_the_chosen_fill_on_its_title_bar_and_the_edge_on_its_card``;
   ``kit/src/widgets/theme/tests.rs`` --
   ``the_keyboard_focus_is_a_ring_of_the_text_colour_that_stands_out``. The
   open tab and chosen buttons are no longer among the edges: they are checked
   for having none in :need:`TEST_BLIP_SF_CLICK_FILLS`. The frames of text and search fields are
   asserted in :need:`TEST_BLIP_SF_FIELD_FRAME`. The popup edges, the
   separators of menus and tooltips, the table rows, the plot grid and the
   thumb and ticks of the timeline are checked by eye in the screenshots in
   both themes.

.. test:: Text reaches AA on every surface
   :id: TEST_BLIP_SF_TEXT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_TEXT

   ``kit/src/widgets/theme/tests.rs::the_surfaces_step_up_from_the_band_and_carry_the_edges_and_text``
   -- in both themes, the contrast of ``text`` is at least 4.5:1 with
   ``band``, ``canvas``, ``panel``, ``card`` and ``popup``, and with the
   ``control``, ``hover`` and ``selected`` fills blended over each of them; so
   is the contrast of ``text_weak``, except for ``selected`` over ``band`` and
   over ``popup``, where text is drawn in ``text`` instead.

.. test:: The fills of controls are layers of the text colour
   :id: TEST_BLIP_SF_LAYERS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_LAYERS

   ``kit/src/widgets/theme/tests.rs::the_fills_of_controls_are_layers_of_the_text_colour``
   -- in both themes, the ``control``, ``hover``, ``selected`` and ``pressed``
   fills are the text colour at the opacities of the requirement, and blended
   over ``band``, ``canvas``, ``panel``, ``card`` and ``popup`` each has a
   contrast above 1:1 with the surface and the four rise in that order.
   No check of a lower bound on the hover step on light buttons, the button on
   the dark band or the disabled button: their contrast is accepted.

.. test:: What is clicked has no frame
   :id: TEST_BLIP_SF_CLICK_FILLS
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_SF_CLICK_FILLS

   ``kit/src/widgets/theme/tests.rs::what_is_clicked_is_a_fill_and_what_is_typed_into_is_framed``
   -- in both themes, a button, a combo box, a number field and a segmented
   choice (pointer on its chosen part) paint no rect with an edge under their
   centre at rest, under the pointer and pressed, the focus ring aside; the
   frame of a disabled button has another fill than that of one at rest.
   ``hover_chosen_and_pressed_differ_in_both_themes`` (same file) -- a toggled
   button paints the ``selected`` fill without an edge.
   ``kit/src/workbench/layout/tests.rs::the_remaining_open_tab_of_a_card_is_marked_open_in_the_frame_the_open_tab_leaves``
   -- the tab row shows exactly one rect in the ``selected`` fill without an
   edge, the open tab.
   ``blip/src/app/tests.rs::the_controls_of_the_band_and_record_are_fills_without_an_edge``
   -- in both themes, on the whole app, no rect as high as a control on the
   band has an edge, the chip paints one rect without an edge, and
   Record at rest paints rects without an edge.
   ``kit/src/workbench/layout/tests.rs::the_picker_on_the_canvas_is_a_card_with_the_chosen_fill_under_the_pointer``
   -- the view picker, in its list and its icon form, paints no edge
   (:need:`TEST_BLIP_SF_PICKER_HOVER`).
   That the controls stay recognisable on each surface, and the disabled state,
   are checked by eye in the screenshots in both themes (design review).

.. test:: Fields keep their frame
   :id: TEST_BLIP_SF_FIELD_FRAME
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_FIELD_FRAME

   ``kit/src/widgets/theme/tests.rs::what_is_clicked_is_a_fill_and_what_is_typed_into_is_framed``
   -- in both themes, a text field of ``theme::field`` and a wide one of
   ``theme::wide_field`` paint a frame filled ``canvas`` with a 1 px ``border``
   edge at rest, under the pointer and pressed, while a button and a combo box
   in the same theme paint no edge. The search field of the traces tree is a
   ``theme::field`` with other margins; it is not tested apart.

.. test:: Checkboxes are filled boxes
   :id: TEST_BLIP_SF_CHECKBOX
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_CHECKBOX

   ``kit/src/widgets/theme/tests.rs::checkboxes_are_filled_boxes_without_an_edge``
   -- in both themes, an empty checkbox paints a box with a fill and without
   an edge, a more opaque fill under the pointer, and a checked one paints the
   same box with its tick inside it. That the box shows on the panel, the card
   and in popups is checked by eye in the screenshots.

.. test:: An open menu of the band
   :id: TEST_BLIP_SF_BAND_OPEN
   :status: implemented
   :component: blip
   :verifies: REQ_APP_SF_BAND_OPEN

   ``blip/src/app/tests.rs::an_open_menu_on_the_band_takes_the_chosen_fill_without_an_edge``
   -- in both themes, on the whole app, the only rect under the menu entry
   *File* is filled ``selected`` without an edge while its menu is open.
   ``menu_entries_on_the_band_take_the_hover_fill_and_the_pressed_one`` (same
   file) -- the only fill under it is ``hover`` while hovered with the menu
   closed.

.. test:: The view picker under the pointer
   :id: TEST_BLIP_SF_PICKER_HOVER
   :status: implemented
   :component: blip-kit
   :verifies: REQ_APP_SF_PICKER_HOVER

   ``kit/src/workbench/layout/tests.rs::the_picker_on_the_canvas_is_a_card_with_the_chosen_fill_under_the_pointer``
   -- in both themes, with an empty tab, the rects painted on a button of the
   picker are ``card`` alone at rest and ``card`` with ``selected`` over it
   while the pointer is on it, none with an edge, in the list and the icon
   form.
