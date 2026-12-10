Highlights
==========

Tests of the requirements in :doc:`/requirements/system/highlight`.

.. test:: Chosen things share one look
   :id: TEST_BLIP_HL_CHOSEN
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_HL_CHOSEN

   ``kit/src/widgets/theme/tests.rs::hover_chosen_and_pressed_differ_in_both_themes``
   -- a chosen selectable button, a toggled icon button and a toggled egui
   button are painted in the ``selected`` fill without an edge, at rest and
   under the pointer, in both themes.
   ``the_fills_of_controls_are_layers_of_the_text_colour`` (same file) -- the
   ``selected`` fill, laid over ``band``, ``canvas``, ``panel``, ``card`` and
   ``popup``, lies further than ``hover`` from each, in both themes.
   ``kit/src/workbench/layout/tests.rs::the_selected_view_has_the_chosen_fill_on_its_title_bar_and_the_edge_on_its_card``
   -- the title bar of the selected view is filled ``selected`` and its card has
   the ``text_faint`` edge (the only edge of a chosen thing).
   ``a_tab_group_is_a_frame_on_the_canvas_and_only_views_are_cards`` (same file)
   -- in both themes, the cards of three views that are not selected are painted
   without an edge.
   ``the_remaining_open_tab_of_a_card_is_marked_open_in_the_frame_the_open_tab_leaves``
   (same file) -- the tab row shows exactly one tab in the ``selected`` fill
   without an edge, also in the frame the open tab is dragged out. The chosen rows of the
   lists take the same ``theme::selectable`` button. That the open tab has no
   underline, and the look of the panels in the light and the dark theme, are
   checked by eye in the screenshots.

.. test:: The five states look different
   :id: TEST_BLIP_HL_STATES
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_HL_STATES

   ``kit/src/widgets/theme/tests.rs::hover_chosen_and_pressed_differ_in_both_themes``
   -- in both themes, an icon button is painted without fill or edge at rest,
   in ``hover`` without an edge while hovered and in ``pressed`` without an edge
   while pressed; a chosen one in ``selected`` without an edge.
   ``the_fills_of_controls_are_layers_of_the_text_colour`` (same file) -- in
   both themes, the ``control``, ``hover``, ``selected`` and ``pressed`` fills,
   blended over ``band``, ``canvas``, ``panel``, ``card`` and ``popup``, have a
   contrast above 1:1 with the surface and lie each a step further from it, in
   that order.
   ``blip/src/app/tests.rs::menu_entries_on_the_band_take_the_hover_fill_and_the_pressed_one``
   -- in both themes, on the whole app, the only fill under the menu entry
   *File* on the band is ``hover`` while hovered and ``pressed`` while pressed.
   ``an_open_menu_on_the_band_takes_the_chosen_fill_without_an_edge`` (same
   file) -- an open menu on the band is painted in ``selected`` without an edge
   (:need:`TEST_BLIP_SF_BAND_OPEN`).
   ``kit/src/widgets/theme/tests.rs::controls_keep_their_size_in_every_state``
   -- in both themes, a button, an icon button, a chosen and an unchosen
   selectable button, a toggle button, a toggled icon button and a combo box
   keep their rect at rest, hovered, pressed and after the click (chosen or
   open), and paint nothing larger than it but the focus ring.
   The drop targets (line and frame in the strong text colour of
   ``theme::drop_stroke``, no hatch) are checked by eye; the states side by side
   in the screenshots ``states-canvas``, ``states-panel`` and ``states-card``
   (each control at rest, hovered, pressed, selected, focused and disabled, in
   both themes), rendered by ``blip/src/app/screenshots.rs::screenshots_states``.

.. test:: Focus ring and its contrast
   :id: TEST_BLIP_HL_FOCUS
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_HL_FOCUS

   ``kit/src/widgets/theme/tests.rs::the_keyboard_focus_is_a_ring_of_the_text_colour_that_stands_out``
   -- a button shows no ring until Tab gives it the focus, then a ring of 2 px in
   ``text`` drawn outside it, 1 px away.
   ``the_surfaces_step_up_from_the_band_and_carry_the_edges_and_text`` (same
   file) -- the contrast of ``text`` with ``band``, ``canvas``, ``panel``,
   ``card`` and ``popup``, and with the ``hover``, ``selected`` and ``pressed``
   fills blended over each of them, is at least 3:1, computed from the tokens
   of the light and the dark theme.

.. test:: No hue in the chrome
   :id: TEST_BLIP_HL_NO_HUE
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_APP_HL_NO_HUE

   ``kit/src/widgets/theme/tests.rs::the_chrome_is_grey_and_takes_no_accent`` --
   in both themes, every colour of the installed egui visuals but the warning
   and error colours, and the grey tokens of the chrome (``band``, ``canvas`` to
   ``text_faint``, ``control``, ``hover``, ``selected`` and ``pressed``) differ
   by at most 0x18 between their channels, the translucent ones taken without
   their opacity, and none is ``accent`` or ``accent_text``; and no source file
   of ``kit/src`` but ``theme.rs`` and the tests names an accent token (and the
   same of ``blip/src`` in ``blip/src/app/tests.rs::blip_names_no_accent``), so
   the timeline, the notices, the filter title, the properties icon, the actions
   and the view type picker draw with these greys (or the trace and status
   colours). What they paint is checked by eye in the screenshots.
