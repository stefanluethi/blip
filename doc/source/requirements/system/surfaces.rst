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

   Buttons, combo boxes, number (drag) fields, the connections chip, the theme
   and panel buttons of the band, the view picker in its list and its icon
   form, the track of a segmented choice and the Record button at rest shall
   have no frame: not at rest, not under the pointer, not pressed, and no edge
   when chosen. Each shall stay recognisable as a control by its fill
   (:need:`REQ_APP_SF_LAYERS`) on the band, the canvas, a panel, a card and in
   popups, in the light and the dark theme, and rest, hover, chosen, pressed
   and disabled shall stay distinct from one another.

.. req:: What is typed into keeps its frame
   :id: REQ_APP_SF_FIELD_FRAME
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Fields are the one control that keeps a line: it tells a field from a button, which in the light theme differ by 1.04:1 in fill.

   Text fields and search fields shall keep their frame and their sunk fill on
   every surface they appear on, and a frame drawn for a button or a combo box
   shall not leak to them: a field shall be told from a button by its frame.

.. req:: Checkboxes are filled boxes
   :id: REQ_APP_SF_CHECKBOX
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   An empty checkbox shall be a grey filled box without an edge, a little
   stronger under the pointer, and a checked one shall show its tick on that
   box. It shall show on the panel, the card and in popups, in the light and
   the dark theme.

.. req:: An open menu of the band
   :id: REQ_APP_SF_BAND_OPEN
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   On the menu band, a menu entry whose menu is open shall be filled
   ``selected`` and have no edge, while a hovered entry is filled ``hover``,
   as on every other surface: the band has no hover of its own.

.. req:: The view picker under the pointer
   :id: REQ_APP_SF_PICKER_HOVER
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The view picker that is shown on the canvas, in its list and its icon form,
   shall be filled ``card`` at rest and ``selected`` under the pointer, without
   an edge, so the button under the pointer differs from the others and from
   the canvas.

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
   included (:need:`REQ_LAY_CARD`); the frames of text and search fields
   (:need:`REQ_APP_SF_FIELD_FRAME`); the edges of popups; the edge of the
   selected view (:need:`REQ_APP_HL_CHOSEN`); the separators in menus and tooltips; the rows
   of tables; the grid of a plot; the thumb and the ticks of the ruler of the
   timeline; and the ring of the keyboard focus (:need:`REQ_APP_HL_FOCUS`).
   The frames of buttons and of the other controls of
   :need:`REQ_APP_SF_CLICK_FILLS` and the edge of the open tab are not among
   them.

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
