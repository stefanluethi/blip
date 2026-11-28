Layout and properties
=====================

The views are arranged in **tabs** in the center. A tab is a group: it holds
views and groups, stacked vertically or side by side, or shown as tabs again,
to any depth. A view is never a tab itself; it always sits in a tab. The tabs at the
top lie on the canvas; a group of tabs further in is a card with its tabs in the title
row. blip starts with an empty layout that shows the view types (see
:doc:`/blip/views/index`); click one to add a view of that type in a new tab. The layout belongs to the
active preset, see :doc:`/blip/presets`. **View › Clear layout** returns to
the empty layout and keeps the connections; **Presets › New preset** starts
another preset with an empty layout.

Adding views and tabs
---------------------

.. figure:: /screenshots/layout-nested-tabs.png
   :target: ../_images/layout-nested-tabs.png
   :class: screenshot
   :alt: A tab with a group of tabs inside, drawn as a card with its tabs in the title row; the open tab shows its view with a title bar.

Every tab bar, at the top and in a group of tabs, has a **+** after its tabs;
click it to add an empty tab. Hover a tab for how to rename and move it. An
empty tab shows the view types (see :doc:`/blip/views/index`); click one to add
a view of that type. In a small empty tab the view types shrink to icon buttons,
and in a smaller one to a menu button.

To add a view next to another, click **⋯** at the right of the title of that
view, or right-click the title, and choose **Add right** or **Add below** and the view type. The new view goes
there as if it was dragged to that side, see below. After the view types the
menu has **Empty group**, which adds a group of tabs with one empty tab. The
menu of a group of tabs inside another has the same entries.

**View › Add view** adds a view after the selected view, or into the open tab
if the selected view is in another tab.

Selecting
---------

Click a view to select it. The traces panel then chooses what the view shows
and the properties panel shows its settings. Switching tabs keeps the selected
view; clicking a tab selects it, and the properties panel shows the
settings of its group.

Arranging
---------

Drag a view by its title, or a tab by its tab, onto another view or a tab
row. A highlight shows where it goes:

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

Moving the last view out of a vertical or horizontal group, or of a group of
tabs inside another, removes the group. A tab left empty by moving its view
out or by deleting it goes as well, and Undo brings it back with the view. A
tab made by **+** or **Empty group** stays until a view has been in it. The
last tab at the top stays.

Renaming and deleting
---------------------

Click the title of a view, or double-click a tab, to rename it, press
:kbd:`F2` with the view selected, or edit the **Name** in the properties.
:kbd:`Enter` keeps the new name, :kbd:`Escape` drops it.

The same menu, from **⋯** or a right click on the title of a view, or a right
click on a tab, has **Rename** and **Delete**. A tab has a **✕** on hover that deletes it, and :kbd:`Delete`
deletes the selected view. Deleting a tab deletes the views in it. Deleting the
last view of a tab removes the tab, except the last tab at the top, which stays
to add other views to it.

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
