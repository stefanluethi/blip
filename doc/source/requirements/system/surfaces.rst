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
   #e4e7ea, ``panel`` #f7f8f9, ``card`` #ffffff, ``control`` #ffffff, ``hover``
   #e7eaed, ``selected`` #c6cbd2, ``pressed`` #b5bbc4 and ``text_weak`` #4f555c;
   in the dark theme, ``band`` #050608, ``canvas`` #16171c, ``panel`` #202328,
   ``card`` #25282e, ``control`` and ``popup`` #2c2f36, ``hover`` #33363e,
   ``selected`` #3c4049, ``pressed`` #474b55, ``border`` #373a42,
   ``border_strong`` #444851 and ``text_weak`` #aaaabb. The other tokens shall
   keep their values.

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

.. req:: Menu band
   :id: REQ_APP_SF_BAND
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The top bar with the menus shall be filled ``band``, darker than the canvas,
   and shall have no line under it. Its menu entries shall show hover and
   pressed as :need:`REQ_APP_HL_STATES` says for the band.

.. req:: Bottom bar
   :id: REQ_APP_SF_BOTTOM
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The panes and the bottom bar frame the centre as one surface.

   The bottom bar with the timeline shall be filled ``panel``, as the side
   panes, not ``band``. There shall be no line between the bottom bar and a
   side pane or the centre. The track of the timeline shall stay filled ``canvas``, and its ruler and ticks
   shall stay as they are.

.. req:: Lines that go
   :id: REQ_APP_SF_NO_LINES
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   blip shall draw none of these lines: under the tab row of a group, around a
   view card that is not selected, and around a side pane. Nor shall it draw a
   frame around each plot, where the axes and the grid end it, or a line between
   the sections of the properties.

.. req:: Lines that stay
   :id: REQ_APP_SF_LINES_STAY
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   blip shall keep these lines: the frames of the tab groups, the outermost one
   included (:need:`REQ_LAY_CARD`); the frames of fields and buttons; the edges
   of popups; the edge of the selected view and of the open tab
   (:need:`REQ_APP_HL_CHOSEN`); the separators in menus and tooltips; the rows
   of tables; the grid of a plot; the thumb and the ticks of the ruler of the
   timeline; and the ring of the keyboard focus (:need:`REQ_APP_HL_FOCUS`).

.. req:: Text contrast on every surface
   :id: REQ_APP_SF_TEXT
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: WCAG 2.2 success criterion 1.4.3 asks 4.5:1 for text.

   The text colours ``text`` and ``text_weak`` shall have a contrast of at
   least 4.5:1 against ``band``, ``canvas``, ``panel``, ``card``, ``control`` and
   ``popup``, and against the ``selected`` and ``hover`` fills, in the light and
   the dark theme.
