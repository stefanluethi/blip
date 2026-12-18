XY
==

.. figure:: /screenshots/view-xy.png
   :target: ../../_images/view-xy.png
   :class: screenshot
   :alt: An XY view of the robot's figure eight, the trail fading out, with the marker at the cursor.

Traces plotted against other traces instead of against time, e.g. positions
as paths: the samples within the shown window, as a trail that fades towards
older points, with a marker where each trace is at the time cursor. Each y
trace is plotted against one x trace, and each of its samples is paired with
the value that x trace had at its time.

Checked traces named ``x`` and ``y`` with the same parent, like the fields of
a record ``robot/pose``, pair up: ``y`` is plotted against ``x``, and the line
is named after the parent, whichever of them is checked first, unless other
traces are plotted against ``y``. Other checked traces are plotted against the
first x trace; the first trace checked is the x trace if there is none.

Checking one-dimensional arrays instead plots each array at the cursor time
over the indices of its elements, e.g. a snapshot of ADC samples or a
spectrum. A two-dimensional array of two columns, ``[n×2]``, is plotted as
points instead, each row the x and the y of a point, e.g. the outline a target
measured; one of two rows, ``[2×n]``, takes its first row as the x and its
second as the y. A ``[2×2]`` array counts as two columns. The axes then fit
the points at the cursor, and a one-dimensional array checked with it stays
over its indices. The axes of the other traces are kept for when no
array is checked.

Hover a point for a tooltip with the name of its line and the short names,
values and units of its x and y traces; away from points there is none. For
arrays it shows the index ``[i]`` and a row per array, for an array of points
the name of the array with the index of the point, and its x and y. Values with a label show
it, with the number faint beside it, and below a rule the description of the y
trace, or of the array if one is shown, if the target sent it.

The view fits all data of its traces until it is dragged or zoomed. It draws
no rulers under the pointer. Its legend is in the title row.

Properties:

* **Axes** -- **Fit to** *Expected* or *Values*, shown while a shown trace
  declares its expected range: the x axis fits the range of the x traces and the y
  axis the ranges of the y traces, grown by values beyond them, as for the plot.
  A row per curve has an **X** and a **Y** choice: the x trace and the y trace
  it is plotted against (any number of traces can be on the x axis, e.g. the
  positions of two robots); **Equal axes** gives a unit the same length on both
  axes, e.g. for positions.
* **X axis**, **Y axis** -- **Min** and **Max**, empty to fit with the fitted
  end as the hint, and a **Label**, as for the plot.
* **Lines** -- **Points** as for plots, **Width** and **Fade**: how far the
  oldest part of the trail fades out.
* **Legend** -- **Placement**, as for plots.
* **Line styles** -- as for plots.
