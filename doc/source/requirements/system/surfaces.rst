Surfaces
========

How blip tells its areas apart: by the fill of each area, not by lines. The
areas are the menu band, the side panes, the bottom bar with the timeline, the
centre canvas and the view cards. The tokens are those of the theme of
``blip-kit``.

.. req:: Surface scale
   :id: REQ_APP_SF_SCALE
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The areas are told apart by their fills, so the fills need an order that reads the same everywhere.

   In the light and the dark theme, the fills shall go from the lowest to the
   highest surface in this order: ``band`` (the menu band), ``canvas`` (the
   centre), ``panel`` (the chrome: side panes and bottom bar), ``card`` (the
   views). The values shall be, in the light theme, ``band`` #d4d8dd, ``canvas``
   #e4e7ea, ``panel`` #f7f8f9, ``card`` #ffffff and ``text_weak`` #484e55; in
   the dark theme, ``band`` #050608, ``canvas`` #16171c, ``panel`` #202328,
   ``card`` #25282e, ``popup`` #2c2f36, ``border`` #373a42, ``border_strong``
   #444851 and ``text_weak`` #b2b2c3. The fills of controls and their states
   are those of :need:`REQ_APP_SF_LAYERS`. The other tokens shall keep their
   values.

.. req:: Fills of controls are the text colour at a fixed opacity
   :id: REQ_APP_SF_LAYERS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: With opaque fills a white button on a white card or popup is 1.00:1 and shows only by its frame. A layer of the text colour shows on every surface. The contrast of the hover step on light buttons (about 1.10), of a button on the dark band (1.11) and of a disabled button on the band (1.05, carried by its faded label) is accepted and not raised to 1.12.

   The fills of a control at rest (``control``), under the pointer
   (``hover``), chosen (``selected``) and pressed (``pressed``) shall be the
   text colour laid over the surface the control is on, at a fixed opacity: in
   the light theme 6.5 %, 12 %, 20 % and 28 %, in the dark theme 7.5 %, 13 %,
   17.5 % and 23.5 %. So the same four fills shall show on the ``band``, the
   ``canvas``, a ``panel``, a ``card`` and a popup.

.. req:: What is clicked has no frame
   :id: REQ_APP_SF_CLICK_FILLS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The areas are told apart by fills; the controls in them follow the same rule, so the window reads as one style: a fill is for what you click, a line for where you type.

   Buttons, combo boxes, number (drag) fields, the connections chip on the
   band, the view picker in its list and its icon
   form, the track of a segmented choice and the Record button at rest shall
   have no frame: not at rest, not under the pointer, not pressed, and no edge
   when chosen. Each shall stay recognisable as a control by its fill
   (:need:`REQ_APP_SF_LAYERS`) on the band, the canvas, a panel, a card and in
   popups, in the light and the dark theme, and rest, hover, chosen, pressed
   and disabled shall stay distinct from one another.

   That the controls stay recognisable on each surface, and the disabled
   state, are checked by eye in the screenshots in both themes (design
   review).

.. req:: Areas are told apart by their fills
   :id: REQ_APP_SF_EDGES
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Where no line marks the edge between two areas, the step between their fills has to be enough to see it.

   Where two areas meet, the menu band and the centre, the menu band and the
   side panes, a side pane and the centre, the bottom bar and the centre, and a
   view card and the centre canvas, the edge shall be carried by the fills of
   the two alone: their contrast shall be at least 1.12:1, in the light and the
   dark theme. This shall hold with the side panes open and with them closed.

   That the areas are told apart without the lines, also with the side panes
   closed, is checked by eye in the screenshots in both themes (design
   review).

.. req:: Lines that go
   :id: REQ_APP_SF_NO_LINES
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   blip shall draw none of these lines: under the tab row of a group, around a
   view card that is not selected, and around a side pane. Nor shall it draw a
   frame around each plot, where the axes and the grid end it, or a line between
   the sections of the properties.

   The screenshots of the documentation, rendered again in both themes, are
   checked by eye in the design review.

.. req:: Text contrast on every surface
   :id: REQ_APP_SF_TEXT
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: WCAG 2.2 success criterion 1.4.3 asks 4.5:1 for text.

   The text colours ``text`` and ``text_weak`` shall have a contrast of at
   least 4.5:1 against ``band``, ``canvas``, ``panel``, ``card`` and ``popup``,
   and against the ``control``, ``hover`` and ``selected`` fills laid over
   canvas, panel and card, in the light and the dark theme. On the ``control``
   and ``hover`` fills over ``band`` and ``popup`` so does ``text_weak``; on a
   chosen entry of the band or of a popup, text is drawn in ``text``.
