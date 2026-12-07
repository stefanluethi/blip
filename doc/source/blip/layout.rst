Layout and properties
=====================

The views are arranged in the center as a tree of groups: a group holds views
and groups, stacked vertically or side by side, or shown as tabs, to any
depth. A tab is a group; a view is never a tab itself. Every group of tabs is a
frame with its tabs in a strip on top, the outermost too; only the views are cards. There is no group of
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
   :alt: A tab with a group of tabs inside, drawn as a frame with its tabs in a strip on top; the open tab shows its view as a card with a title bar.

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

Click a view to select it: only its card has an edge, a darker one, and its title bar the
grey of everything chosen, as the open tab and a toggled button. The traces panel then chooses what the view shows
and the properties panel shows its settings. Switching tabs keeps the selected
view; clicking a tab selects it, and the properties panel shows the
settings of its group.

Arranging
---------

Drag a view by its title, or a tab by its tab, onto another view, a tab row or
the edge of a group of tabs. A highlight shows where it goes:

* On a **side** of a view, the dragged one goes to that side. Where the side is
  along the direction of the group of that view (above or below in a vertical
  group, left or right in a horizontal one), the dragged one moves next to it.
  Otherwise both form a new group, stacked along that side; a group of just
  the two turns instead.
* On the **middle** of a view, the view inset by a quarter on each side, both
  form a new group of tabs named *Group n*, with a tab for each, named after
  its view. A vertical or horizontal group of just the two turns into tabs
  instead. A view that is alone in a tab nests again, inside its tab.
* On a **tab row**, a tab or the empty part of it, at any level, a dragged
  tab goes there, before or after the tab it is dropped on, or at the end. A
  dragged view gets a new tab named after it, which opens with the view
  selected.
  Dropping onto an empty tab moves into it. Hovering a tab while dragging
  opens it.
* On the **edge** of a group of tabs, the padding between its frame and its
  content, on all four sides (the top one below the tab row), the whole group
  is split and the dragged one goes beside it, whole. This holds at every
  level, for the outermost group too, and for the group the dragged view comes
  from. The padding lies outside the content, so it never covers a view. The
  highlight covers the half of the group the dragged one takes. A dragged tab
  dropped anywhere but on a tab row lands as a group, without a tab. A tab
  that holds a single view lands as that bare view, without its name.

Moving the last view out of a vertical or horizontal group or of a group of
tabs, at any level, removes the group. A group left with one child is replaced
by that child. A tab left empty by moving its view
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
  puts each view of the group in a tab named after it.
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
:doc:`/blip/presets`.

Next steps
----------

* :doc:`/blip/presets` -- switch, export and import presets.
* :doc:`/reference/files` -- the presets file, to keep, compare or generate.
