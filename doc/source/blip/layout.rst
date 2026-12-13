Layout and properties
=====================

The views are arranged in the center as a tree of groups: a group holds views
and groups, stacked vertically or side by side, or shown as tabs, to any
depth. A tab holds a view or a group directly and shows its name: the name of
the view, or of the group. A view in a tab shows its name on the tab only, and with its tabs in a strip on
top it is one card. A group of tabs that is not the whole layout, and whose open tab holds a group or is empty,
has a thin frame around its strip and all that its open tab holds. There is no group of
tabs you did not make: the layout is nothing, a view, a group of views or a
group of tabs, like any place in it. blip starts with an empty layout that
shows the view types (see :doc:`/blip/views/index`); click one to add a view of
that type. The first view fills the center with no tab row. The layout belongs to the
active preset, see :doc:`/blip/presets`. **View › Clear layout** returns to
the empty layout and keeps the connections; **Presets › New preset** starts
another preset with an empty layout.

Adding views and tabs
---------------------

.. figure:: /screenshots/layout-nested-tabs.png
   :target: ../_images/layout-nested-tabs.png
   :class: screenshot
   :alt: A tab with a group of tabs inside, drawn as one card with its tabs in a strip on top; the open tab shows its view with a title bar.

Every tab bar has a **+** after its tabs; click it to add an empty tab. Hover a tab for how to rename and move it. An
empty tab shows the view types (see :doc:`/blip/views/index`); click one to add
a view of that type. In a small empty tab the view types shrink to icon buttons,
and in a smaller one to a menu button.

To add a view next to another, click **⋯** at the right of the title of that
view, or right-click the title, and choose **Add right** or **Add below** and the view type. The new view goes
there as if it was dragged to that side, see below. After the view types the
menu has **Empty group**, which adds a group of tabs with one empty tab. The
menu of a tab has the same entries, at every level, also for the outermost
group of tabs.

**View › Add view** adds a view into the selected group or tab, to the right of
the selected view, or, with nothing selected, to the right of the whole layout.
It never makes a tab on its own.

Selecting
---------

Click a view to select it: only its card has an edge, a darker one (for a view in a tab, the edge goes around the whole card of the tabs), and its title bar the
grey of everything chosen, as the open tab and a toggled button. The traces panel then chooses what the view shows
and the properties panel shows its settings. Switching tabs keeps the selected
view; clicking a tab selects it, and the properties panel shows the
settings of its group.

Arranging
---------

Drag a view by its title, or a tab by its tab, onto another view, a tab row or
the edge of a group. A highlight, an outline with a light fill, shows where
it goes, and the view or tab you drag is dimmed where it was.

.. figure:: /screenshots/layout-drop.png
   :target: ../_images/layout-drop.png
   :class: screenshot
   :alt: A view dragged over the right half of another view; that half is outlined and filled lightly, and the dragged view is dimmed.

* On a **side** of a view, the dragged one goes to that side. Where the side is
  along the direction of the group of that view (above or below in a vertical
  group, left or right in a horizontal one), the dragged one moves next to it.
  Otherwise both form a new group, stacked along that side. A view that is the
  only one in a tab keeps its name on the tab.
* On the **middle** of a view, both form a new group of tabs named *Group n*,
  with a tab for each, named after its view.
* On a **tab row**, a tab or the empty part of it, at any level, the dragged
  one becomes a tab there, before or after the tab it is dropped on, or at the
  end. Hovering a tab while dragging opens it.
  Dropping onto an empty tab fills it.
* On the **edge** of a group, the zone along its side, the whole group is
  split and the dragged one goes beside it, whole. This holds at every
  level, also for the group the dragged one comes from.

Where zones overlap, the one whose center is nearest to the pointer wins. Only
a view or a tab can be dragged, and not the one that is the whole layout. It is
never dropped into itself or into what it holds, and after the drop it is
selected, unless it is a group that merged into the one it was dropped in. A
drop ends the Undo of a delete.

A group inside a group that stacks the same way, a row in a row, merges into
it and loses its name. Moving the last view out of a group, at any level,
removes the group, and a group left with one child is replaced by that child.
A group of tabs is the exception: it stays with one tab, so that **Empty
group** can add it. A tab left empty by moving its view
out or by deleting it goes as well, and Undo brings it back with the view. A
tab made by **+** or **Empty group** stays until a view has been in it. Moving
the last view out of the layout leaves the empty layout.

Renaming and deleting
---------------------

Click the title of a view, or double-click a tab, to rename it, press
:kbd:`F2` with the view selected, or edit the **Name** in the properties.
:kbd:`Enter` keeps the new name, :kbd:`Escape` drops it.

The same menu, from **⋯** or a right click on the title of a view, or a right
click on a tab, has **Rename** and **Delete**. A tab has a **✕** on hover that deletes it, and :kbd:`Delete`
deletes the selected view. Deleting a tab deletes the views in it. Deleting the
last view of a tab removes the tab, and deleting the last view of the layout
leaves the empty layout.

Deleting a view, tab or group, and **View › Clear layout**, can be undone: a
notice, *Deleted <name>*, has an **Undo** button, and **View › Undo delete**
does the same, until the layout changes in another way. Undoing keeps the
changes made to other views in the meantime, e.g. their traces.

Properties
----------

The **Properties** panel shows the settings of the selected view or group in
sections that can be collapsed. Changes apply at once and are kept with the
preset.

* A **group** has its **Name** and **Arrange**: whether it shows its children
  as *Tabs*, *Vertical* or *Horizontal*, as a choice of three buttons. *Tabs*
  puts each child of the group in a tab named after it.
* A **view** has its **Name**, the sections of its type, and the **Number
  format** of its traces, see :doc:`/blip/views/index`.

A name left blank shows the name kept as its hint. The chip with the kind of
the view is no button; a long name is cut before it.

Log views keep their search and filters in the view itself.

Keeping layouts
---------------

The layout, with all settings of the views, is part of the active preset:
blip keeps it across restarts, and **Presets › Export presets** saves it to a
JSON file with the connections, e.g. a preset per project or per target. See
:doc:`/blip/presets`. Presets saved by blip 1.x still load. A tab that held one
view under another name shows the view's name now.

Next steps
----------

* :doc:`/blip/presets` -- switch, export and import presets.
* :doc:`/reference/files` -- the presets file, to keep, compare or generate.
