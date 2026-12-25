Views
=====

What the views show and how blip displays values.

.. req:: Plot value traces
   :id: REQ_VIS_PLOT
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall display received ``Sample`` and ``Samples`` messages as
   time-series plots, grouped by their ``path``.

.. req:: Show log records
   :id: REQ_VIS_LOG
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall display received ``Log`` messages in a table showing timestamp,
   path, level and message. The date of the timestamp can be shown or hidden.

.. req:: Log records without a path
   :id: REQ_VIS_LOG_DEFAULT
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The path tells the sources of log records apart. A record
      without one still needs a place in the tree of the traces.

   blip shall show a log record that has no path at ``log/default``. blip
   shall keep any other path exactly as the target sends it, so ``log/imu``
   stays ``log/imu`` and ``motor`` stays ``motor``.

.. req:: Pick log paths by folder
   :id: REQ_VIS_LOG_PICK
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   When the user checks a folder of the tree of the traces, e.g. ``log``, a
   log table shall show the records of all log paths below it, also of paths
   that appear later.

.. req:: Filter the log table by path
   :id: REQ_VIS_LOG_PATH_FILTER
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: With the component gone, the path is how the user narrows a
      log table to some of its sources.

   The header of the path column of a log table shall offer a filter like the
   one of the level: a checkbox for each path of the shown records, written
   relative to the folder all of them share (``default``, ``imu`` and
   ``motor/left`` for ``log/default``, ``log/imu`` and ``log/motor/left``), and
   buttons to check all or none. The paths the user unchecked
   shall be saved with the layout, so that paths that appear later are shown.
   Clearing the filters of the table shall also clear the path filter. A layout
   saved with hidden components shall load without them and without a notice.

.. req:: Follow the newest log record
   :id: REQ_VIS_LOG_FOLLOW
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A log that jumps to the newest record while the user reads an
      older one cannot be read.

   While live, a log table shall show the newest record and keep it in view as
   records arrive, until the user scrolls up from it. Scrolling back to the
   bottom or the button in the footer shall follow it again. While not live, the
   table shall move to the newest record of the shown time range as the range
   moves only if its autoscroll is on. The table shall show only whole rows.

   The context menu with Copy message and Copy row is checked by hand.

.. req:: Log records and the time cursor
   :id: REQ_VIS_LOG_CURSOR
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   A click on a record of a log table shall put the time cursor at its time. The
   record at the time cursor shall be marked, and shall scroll into view when
   the cursor is put elsewhere, such as on a plot.

.. req:: Log message rows
   :id: REQ_VIS_LOG_ROWS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   A log table shall show each message on one line, cut at the end, with the
   whole text on hover, and offer Copy message and Copy row in the context menu
   of a record; Ctrl+C (⌘C) shall copy the row under the pointer. A log table without checked logs shall say "Check the logs to
   show in the tree on the left", and one whose checked logs have no record in
   the shown time range "No entries in this time range".

.. req:: Show states over time
   :id: REQ_VIS_STATES
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall display string, bool and integer traces over time as a row of
   coloured bands, one band for each run of equal values. A name of a row too
   long for the axis shall end in "…".

.. req:: Properties of the bands of States
   :id: REQ_VIS_STATES_PROPS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The properties of States shall offer the Height of a band as a fraction of
   its row, from 0.2 to 1, and Values, which labels each band wide enough, and
   high enough, with its value.

.. req:: Runs too narrow to tell apart in States
   :id: REQ_VIS_STATES_NARROW
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Thousands of runs a pixel wide cannot be read and slow the
      view; one grey band says that the value changes too often to tell.

   Where neighbouring runs of a trace in States are narrower than a few points
   on screen, States shall draw them as one grey band, without a label, instead
   of as the bands of the single runs.

.. req:: Show values in a table
   :id: REQ_VIS_TABLE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall display the values of traces of any type in a table, at the
   time of the time cursor, also as a row per record with a column per field.
   Hovering a value shall show it with all its digits, and the context menu of
   a row shall offer to copy the value or the whole row, with its cells
   separated by tabs; Ctrl+C (⌘C) shall copy the row under the pointer. The user shall be able to hide the traces without a value
   at the time of the cursor with the property Show empty traces.

.. req:: Plot traces against each other
   :id: REQ_VIS_XY
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall plot numeric traces against another numeric trace, pairing
   each sample with the sample of the other trace current at its time.

.. req:: Show arrays as heatmaps
   :id: REQ_VIS_HEATMAP
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall display array traces of one dimension as heatmaps over time
   and arrays of two dimensions as heatmaps at a point in time. An array with
   more elements, rows or columns than the graphics card takes as a picture
   shall show a hint that says so instead.

.. req:: Tooltips of the plot-like views
   :id: REQ_VIS_TOOLTIP
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: One look for what a hover shows lets the user read any view's
      tooltip the same way.

   The tooltips of Plot, States, Heatmap (bands, grid and the array line), XY
   and Distribution (bins and boxes) shall look alike: a framed popup at the
   pointer, never a frameless label. On top a header: the time, the bin range
   or the element index in weak text, or the dot and name of a trace. Below it
   rows with the dot and name of a trace, or a weak label, on the left and the
   value on the right, right aligned in a column as wide as its widest text,
   with its unit. A missing or empty value shall be faint. A rule may split
   groups of rows. XY and the array line of a Heatmap shall show the name of
   the trace with its x and y values, and the element index with its value.
   The time in a header shall have as many decimals as the zoom of the view
   needs to tell neighbouring pixels apart, and a Plot whose rows share the
   time of one sample shall show the time of that sample.

   That the tooltips of Plot and Heatmap look like the tooltip of a box of
   Distribution is checked by eye in the screenshots.

.. req:: Exact integers
   :id: REQ_VIS_INT
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall keep and show integer values exactly, over the whole range of
   the wire protocol from ``i64::MIN`` to ``u64::MAX``.

.. req:: Zoom the UI
   :id: REQ_VIS_ZOOM
   :status: implemented
   :component: blip

   blip shall let the user scale its whole UI, with Zoom in, Zoom out and
   Reset zoom, which names the current scale in per cent, in the View menu, and
   keep the scale across restarts.

.. req:: Views without anything to show
   :id: REQ_VIS_EMPTY
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: One wording tells the user what to do in every view.

   A view with no trace checked shall say "Check the traces to show in the tree
   on the left", an XY view with a single trace "Check a second trace to plot
   against the first", and a log table the hints of :need:`REQ_VIS_LOG_ROWS`.

.. req:: Traces of a table by tree, path or name
   :id: REQ_VIS_TABLE_ROWS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The properties of a table listing traces shall have the choice Traces: Tree,
   the default, with the traces as a tree of their paths whose branches can be
   collapsed and expanded with a button before their name, Paths, with a row for
   each trace named by its path, or Names, named by the last level of the path
   and as many more as it takes to tell equal names apart.

.. req:: Columns of a table of records
   :id: REQ_VIS_TABLE_COLUMNS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The properties of a table showing records shall have the section Columns, with
   a row for each field with a checkbox to show or hide its column and a handle to
   drag it to another place in the order of the columns. Fields not in the order
   chosen shall follow by name.

.. req:: Filter the log table by level
   :id: REQ_VIS_LOG_LEVEL_FILTER
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The header of the level column of a log table shall offer a checkbox for each
   level, in the colour of the level, and buttons to check all or none. A record
   of an unchecked level shall be hidden. The header shall show that a filter is on
   while a level is unchecked.

.. req:: Filter the log table by message
   :id: REQ_VIS_LOG_MESSAGE_FILTER
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The header of the message column of a log table shall offer a search field
   that shows the records whose message matches the regular expression typed,
   regardless of case unless the button Match case is on. While the text is not a
   valid regular expression, as while it is being typed, the table shall show the
   records whose message contains the text instead, with the same case rule.

.. req:: Count and clear the filters of a log table
   :id: REQ_VIS_LOG_FILTER_CLEAR
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The footer of a log table shall say how many records it shows as "N entries",
   or "N of M entries" while the filters hide some of the M. While a filter of the
   level, the path or the message is on, it shall offer a button Clear filters that
   switches them all off and keeps the autoscroll as it was.

.. req:: Filters of a log table saved with the view
   :id: REQ_VIS_LOG_FILTER_SAVED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A log table shall be saved in the layout with its filters: the unchecked
   levels, the search text, Match case and (:need:`REQ_VIS_LOG_PATH_FILTER`) the
   unchecked paths, and show the same records after loading.
