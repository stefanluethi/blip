XY and Heatmap
==============

The properties of the XY plot and of the Heatmap of an array at the cursor.

.. req:: XY axes, curves and legend
   :id: REQ_VIS_XY_PROPS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The properties of an XY view shall have the sections X axis and Y axis, each
   with the range of :need:`REQ_VIS_RANGE` and a Label, which names the traces
   and the unit on the axis while empty; Lines with their Width; and Legend with
   its Placement, in the title row or in a corner. The section Axes shall have
   a row for each curve with the choice of its X and its Y trace; choosing a
   trace already used on the other side shall swap the two. XY shall show no
   hover rulers. XY plots saved before shall load to the same picture.

   The sections X axis and Y axis with their Label and the absence of hover
   rulers are checked by hand.

.. req:: Heatmap of an array at the cursor
   :id: REQ_VIS_HEATMAP_PROPS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   A Heatmap showing arrays at the cursor as a line shall have the section Y
   axis with the range of :need:`REQ_VIS_RANGE`, and the properties Points
   (when the elements are marked), Width and the line styles of the traces.
   Its y zoom shall stay until a double click. A Heatmap showing a
   two-dimensional array as a grid shall fill its card, with square cells only
   while they fill more than half of it.

.. req:: Equal axes of XY
   :id: REQ_VIS_XY_EQUAL
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   An XY view shall have the property Equal axes, in the section Axes. While it
   is on, a unit shall have the same length on both axes. It is off by default.

.. req:: Trail of an XY curve
   :id: REQ_VIS_XY_TRAIL
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   XY shall draw each curve as a trail whose line fades out towards its oldest
   points. The property Fade in the section Lines
   shall set how far the oldest part fades out, from 0 % for not at all to 100 %,
   85 % unless set otherwise. XY plots saved before Fade existed shall fade as
   before.

.. req:: Points and line styles of XY
   :id: REQ_VIS_XY_LINES
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The property Points of an XY view shall choose when the points of the curves
   are marked: Auto, when they are far enough apart to tell them apart, Always or
   Never. The section Line styles shall have a row for each curve with the choice
   of Solid, Dashed, Dotted or None; a curve without a line shall always have its
   points marked.

.. req:: Arrays in an XY view
   :id: REQ_VIS_XY_ARRAYS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   An XY view showing an array trace of numbers shall plot the elements of the array
   at the time cursor over their index, one line for each array, and a single array
   shall need no second trace. Hovering shall show the element under the pointer
   with its index and value, and the index axis shall label only the indices the
   longest array has. A two-dimensional array of two columns shall plot each row
   as the x and y of a point, one of two rows (and not two columns) its first row
   as the x and its second as the y of the points, with a one-dimensional array
   shown along over its index. Hovering shall show the point nearest the pointer
   with its index, its x and its y, and the axes shall fit the points at the
   cursor. The curves of the other traces shall come back
   with the axes they had once no array is shown. The property Fade shall be
   disabled while arrays are shown, as they have no trail.

.. req:: Thinning of XY curves
   :id: REQ_VIS_XY_THIN
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Drawing every point of a long recording makes the view slow without
      a better picture.

   XY shall draw at most 20 000 points of a curve. Of more points in the shown
   window it shall draw every second, third, ... one as needed, and always the
   newest.

.. req:: Show of a one-dimensional array in a Heatmap
   :id: REQ_VIS_HEATMAP_MODE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The properties of a Heatmap showing an array of one dimension shall have the
   section Array with the choice Show: Over time, the default, with a row of
   colours for each element over the shown time range, or At cursor, with the
   elements at the time cursor as a line over their index. A Heatmap showing an
   array of two dimensions shall have no such choice and always be a grid at the
   time cursor. An axis of indices, of the elements, the rows or the columns,
   shall label only the indices the array has, also where the axis reaches past
   the array.

.. req:: Colour map and colour bar of a Heatmap
   :id: REQ_VIS_HEATMAP_SCALE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A Heatmap shown as bands or as a grid shall colour a value on the viridis colour
   map, from the low end of its colour scale (:need:`REQ_VIS_RANGE`) in dark violet
   to the high end in yellow, and show nothing for a null. A colour bar beside it
   shall show the map from the low values at the bottom to the high ones at the
   top, labelled with the lowest, the middle and the highest value.

.. req:: Zoom and pan of a Heatmap grid
   :id: REQ_VIS_HEATMAP_ZOOM
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The mouse wheel over a Heatmap grid shall zoom it along both axes without Ctrl,
   and a drag shall pan it. A double click shall fit the grid to its card again.
