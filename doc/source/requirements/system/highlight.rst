Highlights
==========

How blip marks what is chosen, hovered, pressed, in focus or a drop target.

.. req:: One look for what is chosen
   :id: REQ_APP_HL_CHOSEN
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The selected view was grey while every other chosen thing was
      blue, so the same meaning had two looks. Chosen things are fills now, as
      the controls (:need:`REQ_APP_SF_CLICK_FILLS`).

   Everything the user has chosen, the open tab, a toggled button and a chosen
   row, shall look the same: the ``selected`` fill, a step stronger than the
   fill of a hovered control, without an edge. The selected view shall have
   that fill on its title bar and an edge of 1 px in the faint text colour on
   its card. The open tab shall have no underline. Of the views, only the
   selected one shall have an edge: the other view cards shall be told from
   the canvas by their fill.

   That the open tab has no underline, and the look of the panels in both
   themes, are checked by eye in the screenshots.

.. req:: Hover, chosen, pressed, focus and drop target differ
   :id: REQ_APP_HL_STATES
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A state that cannot be told from another is no help at a
      glance, and a hue is not to carry the difference.

   A hovered control, a chosen one, a pressed one, the control in keyboard
   focus and a drop target shall each look different from the others, in the
   light and the dark theme. Hover shall be the ``hover`` fill, chosen the
   look of :need:`REQ_APP_HL_CHOSEN`, and pressed the ``pressed`` fill, each
   without an edge and deeper than the one before.
   The drop targets of :need:`REQ_LAY_DROP_SIDE`, :need:`REQ_LAY_DROP_CENTER`,
   :need:`REQ_LAY_DROP_TABS` and :need:`REQ_LAY_DROP_EDGE` shall keep their
   shapes, the line and the frame, drawn in the strong text colour, without a
   hatch. The menu band has no hover of its own: a hovered entry shall take the
   ``hover`` fill, one with its menu open the ``selected`` fill
   and a pressed one the ``pressed`` fill,
   without an edge. On every surface where they appear, hover, chosen and
   pressed shall stay distinct from each other and from the surface.

   The drop targets (line and frame in the strong text colour, no hatch) and
   the states side by side in the screenshots are checked by eye.

.. req:: Keyboard focus is a ring
   :id: REQ_APP_HL_FOCUS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: WCAG 2.2 success criterion 1.4.11 asks 3:1 for the indicator of
      focus against what is next to it.

   The control that has the keyboard focus shall show a ring of 2 px in the
   strong text colour, apart from the fills of hover, chosen and pressed. The
   ring shall have a contrast of at least 3:1 against the menu band, the canvas, the
   panels, the cards and the fills of hover, chosen and pressed, in the light and the
   dark theme.

.. req:: No hue in the chrome
   :id: REQ_APP_HL_NO_HUE
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The traces and the status colours carry the colour, so that
      colour in a view means data.

   Apart from the trace colours and the status colours (ok, warn, error and
   debug), nothing of the window shall be drawn in a hue, and no state shall be
   told by a tint of blue. This holds for the toggled buttons, the chosen
   rows, the open tab, the range and the handles of the timeline, the progress
   of a notice, the title of an active filter, the icon of the properties,
   links, selected text, the needle and the readback mark of an action and the
   hover frame of the view types.

   What the highlights paint is checked by eye in the screenshots.
