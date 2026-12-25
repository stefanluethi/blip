Traces, actions and logs
========================

The **Traces, actions and logs** panel at the top left lists everything the targets
announced or sent, as a tree, and chooses what the **selected view** shows.
Select a view by clicking it.

.. figure:: /screenshots/panel-traces.png
   :target: ../_images/panel-traces.png
   :class: screenshot
   :width: 300px
   :alt: The traces tree while a plot is selected: imu.acc is checked, strings and actions are disabled.

   Choosing the traces of a plot.

The tree
--------

* The tree branches at each ``/`` of a path. Each trace shows the icon of its
  type right after its name, and on hover its path, its type, e.g. ``float``,
  ``int[8×8]`` or ``string``, and the description the target sent, if any; each announced action shows a lightning, and
  the logs of a path a list.
* A trace the target declared with metadata shows in the tree before its first
  sample, with a faint dashed circle in place of its type icon; hover says *No
  samples yet*. It can be checked into the views of numbers, a plot shows its
  legend and range with no line, and a heatmap greys it out. With its first
  sample it becomes a normal row. **Clear** keeps it.
* The fields of a record are separate traces joined to its path with ``.``,
  e.g. ``imu.acc``, listed below the record as ``.acc``.
* Arrays list their elements, e.g. ``imu.acc[0]``, if they have at most 16;
  larger arrays cannot be plotted element by element yet. Heatmaps show
  arrays of one or two dimensions as a whole, and an XY view plots a
  one-dimensional array over the indices of its elements.
* What the selected view cannot show is disabled, with the reason on hover:
  e.g. strings in a plot, floats in a states view, traces in an actions view,
  actions in any other view or logs in any but a log view. With no view
  selected, the tree is a plain list to browse: it has no checkboxes and says
  nothing, and folders still open.
* **Alt+click** on a caret opens or closes the whole subtree. The arrow keys
  move between the rows, :kbd:`Left` and :kbd:`Right` close and open a folder
  and :kbd:`Space` checks the row. Long names are cut with *…*; hover for the
  full path.
* The **⋯** menu in the title row of the panel has **Expand all** and
  **Collapse all**.

.. figure:: /screenshots/panel-traces-declared.png
   :target: ../_images/panel-traces-declared.png
   :class: screenshot
   :width: 300px
   :alt: The traces tree with declared traces, shown with a dashed circle.

   Declared traces have a dashed circle until their first sample.

Checking traces
---------------

* The checkboxes choose the traces a view shows, the actions of an actions
  view or the logs of a log view. A new log view shows all logs. The checked
  logs of paths without records yet, e.g. of an opened layout, are listed too,
  so they can be unchecked.
* A checked trace that was neither received nor declared, e.g. in an opened
  layout, has a warning icon; hover says *Not received or declared*. Uncheck it
  there.
* In a plot or an XY view, the box of a checked trace takes the colour of its
  line, so the tree also tells the lines apart.
* **Checking a branch also checks what is added below it later**, e.g. a trace
  that arrives after it was checked. Unchecking anything below it ends that.
  A folder with this mark has a faint **+** after its name, and its
  hover says *Also shows traces added here later*; the hover of an unchecked
  folder says *Check to also show traces added later*.
* A view that shows one trace, the heatmap, has **radio buttons** instead of
  checkboxes: choosing a trace replaces the one before. In an XY view, the
  hover of a whole array says that it replaces the other traces of the view.
* A table in the **Records** layout checks records as a whole instead of their
  fields, see :doc:`/blip/views/table`.

Searching and filtering
-----------------------

* The search field above the tree shows only the traces, actions and logs whose path
  contains each of its words, ignoring case. While searching, or with the
  scope on **Checked**, checking a branch checks only the traces it shows, and
  adds nothing that arrives later.
* The **scope** button at the left end of the field is **All**, **Showable**
  or **Checked**. Its menu names the selected view: *All*, *What <view> can
  show* and *Checked for <view>*. **Showable** shows only what the selected
  view can show, e.g. the numbers for a plot, the actions for an actions view
  or the logs for a log view; **Checked** shows only what is checked for it.
  The button looks chosen while the scope narrows the tree, which is the sign
  that a filter is on. It is disabled and reads *All* while no view is
  selected.
* The **X** at the right end of the field clears the search and sets the
  scope back to **All**. It shows only while there is something to clear.
* When the search or the scope hides checked traces, the field counts them as
  *+N checked*; hover it for their paths. It says trace, action or log as the
  view needs.
* A row you uncheck under **Checked** stays in the tree until the pointer
  leaves it, or the search, the scope or the view changes, so you can check it
  again.
* With nothing to show, the panel says why in one sentence, e.g. *Nothing is
  checked for the selected view* or *Nothing checked matches the search*.
* :kbd:`Ctrl+F` shows the panel and puts the focus in the search field.

.. figure:: /screenshots/panel-traces-scope.png
   :target: ../_images/panel-traces-scope.png
   :class: screenshot
   :width: 300px
   :alt: The search "gyro" with the scope Showable: the field shows +3 checked.

   The scope **Showable** and a search; three checked traces are hidden.

When a recording file is opened, and when a connection opens while no other is
open, the panel starts anew: the search is cleared, the scope is **All**, the tree is scrolled to
the top and its branches are open. The scope is not saved, so it is **All** again when blip starts, and it
stays when you select another view.

Actions a view shows that no outpost announces any more stay in the tree,
greyed out, so they can be unchecked.

Next steps
----------

* :doc:`/blip/views/index` -- what each type of view shows and its settings.
* :doc:`/blip/layout` -- add and arrange views.
