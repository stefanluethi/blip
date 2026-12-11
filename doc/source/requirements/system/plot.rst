Plot and ranges
===============

How the plot-like views are read and steered: the axis ranges, double clicks
and drags, and the legends.

.. req:: Range of an axis
   :id: REQ_VIS_RANGE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Plot, XY, Heatmap and Distribution had each its own way to fix a
      range; one control is learnt once.

   Where the user sets the range of an axis, of the colour scale of a Heatmap
   or of the values a Distribution bins, the properties shall offer the same
   controls: a row Fit to with the choices Expected and Values, shown only
   while a shown trace declares an expected range (:need:`REQ_META_FIT_PLOT`),
   then the fields Min and Max. Each field shall be empty to fit, showing the
   end that fits as a faint hint, and shall set that end alone. Text that is no
   finite number shall stay in its field, outlined in the error colour with the
   accepted form on hover, and leave the end as it was. Ends set the wrong way
   round shall be outlined in the same way, with the reason on hover, and the
   view shall fit the values instead. Presets saved with a fixed range, or with
   none, shall load to the same picture.

   The outline in the error colour is checked by hand.

.. req:: Zoom and fit the axes of a plot
   :id: REQ_VIS_PLOT_AXES
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   In the views over time a double click shall fit the y axis and leave the
   shown time range and the time cursor as they were. A drag shall pan
   only after it has moved a few points and then only in the direction it has
   gone, so that a vertical drag pans no time. While the y axis of a Plot is
   zoomed, its Min and Max fields shall show the range in use as their hints
   and a row Zoomed shall offer a button to fit the axis. The y axis of a Heatmap showing an array at the
   cursor shall stay where the user zoomed it until a double click.

   The row Zoomed with its button, and the zoomed range shown as the hints,
   are checked by hand.

.. req:: Legends of the plot-like views
   :id: REQ_VIS_LEGEND
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A click on a legend that hides a trace hides what the user is
      looking for without a sign.

   A legend in a corner of a view shall only show the traces and not be
   clickable, so it cannot hide a trace. The legend in the title row of a view
   shall keep whole entries while they fit and show the unit the traces share
   once at its end. When the room is short it shall leave the unit out if the
   whole entries fit without it, else cut the name of the last entry that fits
   and leave out the entries after it for a "…". The value in the legend and
   the tooltip of a Plot shall be those of the same sample. Hovering a value of
   the legend or a statistic below the plot shall show it with all its digits.

   The unit left out for entries that fit, and the legend and tooltip of a
   Plot showing one sample, are checked by hand.

.. req:: Zoom the shown time range with the mouse wheel
   :id: REQ_VIS_PLOT_WHEEL
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The wheel is the quickest way to zoom, and it must not need a
      modifier key that the user has to look up.

   In Plot, States and Heatmap over time the mouse wheel shall zoom the shown
   time range around the pointer, without a modifier key; scrolling up shall
   show a shorter range. Zooming shall not pan the range. In a Plot, the wheel
   with Alt held shall zoom the y axis only. In XY the wheel shall zoom both
   axes. A view that is disabled shall not zoom.

.. req:: Properties of the lines of a Plot
   :id: REQ_VIS_PLOT_PROPS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The properties of a Plot shall offer: the Label of the y axis, which shows
   the unit the traces share while it is empty; the Interpolation of the lines,
   Linear for a straight line from sample to sample or Step to hold each value
   until the next sample, where a bool trace always steps; Points, which marks
   the samples Always, Never, or on Auto only where they are far enough apart
   to tell them apart; Nulls, which leaves a Gap in the line or lets it
   Connect over them; the Width of the lines; and the Placement of the legend,
   in the title row of the view, in one of the four corners of the plot, or
   Hidden.

   The Width of the lines is checked by hand.

.. req:: Line style of a trace
   :id: REQ_VIS_PLOT_LINE_STYLE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The properties of a Plot shall offer for each shown trace the line style
   Solid, Dashed, Dotted or None, saved with the layout. With None the Plot shall
   draw the samples of the trace as points only, whatever Points says. A line
   too long on screen for its pattern to be drawn quickly shall be drawn solid.

   The row of each trace in the properties is checked by hand.

.. req:: Stats of the traces of a Plot
   :id: REQ_VIS_PLOT_STATS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Reading a minimum, a mean or a frequency off the curve is slow
      and imprecise, as the measurements of an oscilloscope are not.

   The properties of a Plot shall let the user add a stat of a shown trace
   below the plot, and remove it again. The stats shall be Min, Max, Pk-Pk,
   Mean, RMS, Std dev, Frequency, Period and Duty, each shown as a chip with
   the colour of its trace, the name of the stat and trace, and the value over
   the shown time range, a dash while it has none. Mean, RMS and Std dev shall
   weigh each value by the time it holds until the next sample. Frequency,
   Period and Duty shall be those of the full cycles in the shown range, found
   where the trace crosses the level halfway between its lowest and highest
   value, with a hysteresis so that noise around it makes no cycles. The stats
   shall be saved with the layout; those of a trace that is not shown shall be
   kept but not shown.

   The buttons that add and remove a stat are checked by hand.

.. req:: A curve is drawn from time buckets
   :id: REQ_VIS_PLOT_M4
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A curve of millions of samples drawn from the samples that fall on
      each pixel column loses a spike between two of them; the extremes of a
      bucket of time keep it, where it is.

   The Plot shall draw the curve of a numeric trace from buckets of time, two for
   each pixel of its width: of each bucket the first, last, smallest and greatest
   sample, each at its own time (:need:`REQ_LIB_QUERY_SELECTORS`), so that a spike
   or a dip within the shown range is drawn, at its time. The curve shall go on to
   the edges of the plot, from the sample before the shown range and the one
   after it, and a null sample shall still leave a gap in it as before.

.. req:: A sparse curve is drawn as before
   :id: REQ_VIS_PLOT_SPARSE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The change to buckets of time shall not show where there is little
      to thin.

   Where each bucket holds four samples or fewer, the Plot shall draw each sample
   as it is, so that a plot with few samples looks as before the buckets.
