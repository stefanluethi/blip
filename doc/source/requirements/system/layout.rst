Layout
======

Views, tabs and groups of the layout, and their properties.

.. req:: Undo a delete of the layout
   :id: REQ_LAY_UNDO
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: A view is set up with care, and a click or a key deletes it.

   Deleting a view, a tab or a group, and View › Clear layout, shall tell what
   was deleted in a notice such as "Deleted Plot 1" with an Undo button, and
   enable View › Undo delete. Undoing shall bring back what was deleted, with
   the links of views to each other, and select it, and shall keep the changes
   made to the other views since. A delete shall be undone only until the layout
   changes in another way, and only the last delete shall offer to be undone.

.. req:: Tabs of the layout
   :id: REQ_LAY_TABS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A click on a tab shall select it and a double click shall rename it. A tab
   hovered shall show a ✕ that deletes it with its views, and its tooltip shall
   say how to rename and to move it. This shall hold for the tabs of every group
   shown as tabs, at any depth of the layout and the outermost one included. Every tab bar shall have a **+** after its
   last tab that adds a tab at the end of that group and opens it, and the new
   tab shall be empty and show the view types.

.. req:: A tab is a group
   :id: REQ_LAY_TAB_GROUP
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: One kind of tab: it is renamed, moved, deleted and given a menu in one way, whatever it holds.

   Every tab of a group shown as tabs shall be a group that holds views and
   groups, whatever its place in the layout. A view shall never be a
   tab itself: no drop, add, Arrange, delete, Undo or load of a layout shall
   leave a view as a tab.

.. req:: The layout needs no group of tabs
   :id: REQ_LAY_BARE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A single plot should not need a tab around it, and what a user did not ask for should not be there.

   The layout shall hold nothing, a view, or a group of any kind, as any other
   place in it does; it shall not need a group shown as tabs around its content.
   An empty layout shall show the view types as an empty tab does
   (:need:`REQ_LAY_EMPTY`), and the first view added to it shall be the whole
   layout, with no tab row. A group shown as tabs shall exist only where the
   user made one: by a drop at the middle of a view, Arrange Tabs, a menu, or a
   loaded preset. blip shall not add, keep or add again one on its own, at any
   level, after a delete, a move, Clear layout or an add.

.. req:: Properties of groups and views
   :id: REQ_LAY_PROPS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The properties of a group shall offer Arrange as a choice of Tabs,
   Vertical and Horizontal. Arrange Tabs on a group of views shall wrap each view
   in a tab named after it. While the name of a view or group is blank in its field, the
   field shall show the name kept as a hint and the name shall come back when
   the field loses the focus. A long name shall be cut off before the kind of
   the view, which shall not be a button.

.. req:: Groups at every level
   :id: REQ_LAY_NEST
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A layout is not always a row of tabs of views: one tab may need a plot over a group of tabs of logs and tables.

   blip shall let a group shown as tabs, Vertical or Horizontal hold views and
   groups of any kind at any depth. A group at any depth shall have the
   properties of :need:`REQ_LAY_PROPS`. A tab at any depth shall be renamed,
   deleted with undo (:need:`REQ_LAY_UNDO`) and moved by drag in one way.

.. req:: Nested groups are kept
   :id: REQ_LAY_NEST_SAVED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A layout with groups inside groups shall be kept in the active preset and in
   a presets file, and shall come back with the same groups and their kinds,
   names, order and open tabs, and the same views. A presets file written
   before groups were allowed at every level shall load as it did. One with a
   view as a tab shall load with each such view wrapped in a tab named after the
   view, and the next save shall write that form.

.. req:: The outermost place is kept as it is
   :id: REQ_LAY_BARE_SAVED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Whatever the layout holds at its outermost place, a preset shall bring it back.

   A layout that is empty, a view alone, a Vertical or Horizontal group, or a
   group shown as tabs shall be kept in the active preset and in a presets file
   and come back as it was, with the same views and groups, and the empty
   layout shall come back empty, not as a tab.

.. req:: Drop at the side of a view
   :id: REQ_LAY_DROP_SIDE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   While a view, or a group shown as a tab, is dragged over a view, blip shall
   highlight the half of that view at the side nearest to the pointer, outside
   the middle of the view (:need:`REQ_LAY_DROP_CENTER`), and dropping shall put
   the dragged one at that side. Where the group of the view already arranges
   its children in the direction of that side (Vertical above and below,
   Horizontal left and right), the dragged one shall go next to the view. In
   any other case, the view and the dragged one shall form a new group in the
   direction of that side, in the place of the view, and a group of just the two
   shall turn instead. A tab dragged by its tab button that holds one view
   shall land at the side as that view, its name dropped; one that holds more
   shall land as a group (:need:`REQ_LAY_COLLAPSE`), not as a tab. This shall hold for a view at any depth, also
   for one that is the whole layout.

.. req:: Drop at the middle of a view
   :id: REQ_LAY_DROP_CENTER
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   While a view, or a group shown as a tab, is dragged over the middle of a view,
   blip shall highlight that view as a whole, and dropping shall make a new group
   shown as tabs, in the place of the view, of two tabs that hold one view each:
   the view, and the dragged one after it and open. Where the view and the
   dragged one are the only two of a Vertical or Horizontal group, that group
   shall turn into one shown as tabs of those two tabs instead. The middle shall be the view inset by a
   quarter of its width and of its height, and at least 40 by 40 pixels. This
   shall hold for a view at any depth, also for one that is the whole layout.

.. req:: Drop on a tab row
   :id: REQ_LAY_DROP_TABS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   While a view, or a group shown as a tab, is dragged over the row of the tabs
   of a group shown as tabs, blip shall show where it goes, and dropping shall
   add it as another tab of that group: before or after a tab where dropped on
   that tab, and as the last tab where dropped on the empty part of the row. A
   view dropped shall get a new tab named after it, with the view in it.
   This shall hold for the tab row of every group shown as tabs, at any depth
   and the outermost one included, and for a group dragged by its tab button
   as for a view. Hovering a tab while dragging shall open it, and dropping onto an
   empty tab shall put the dragged one into it.

.. req:: Drop at the edge of a group
   :id: REQ_LAY_DROP_EDGE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Without it, a whole group of tabs cannot be split by a drop, and a view cannot be taken out of its group by one drag.

   Every group shown as tabs shall keep a padding between the edge of its frame
   and its content, on all four sides, the top one between the tab row and the
   content. That padding is the band. While a view, or a group shown as a tab,
   is dragged over the band of a group, blip shall highlight the half of the group at the side
   of that band, in the way it marks the half of a view
   (:need:`REQ_LAY_DROP_SIDE`), and dropping shall split the whole group: the
   dragged one lands beside the group, at that side, by the rules of
   :need:`REQ_LAY_DROP_SIDE` with the group as the view. A drop on the tab row itself shall
   add a tab (:need:`REQ_LAY_DROP_TABS`). A drop on the top band shall put the
   dragged one above the whole group, and its highlight shall cover the top
   half of the group, tab row included. This shall hold for a group at any depth, the
   outermost one included, and also for the group the dragged view comes from:
   the view shall then sit beside that group, and the tab it left shall be
   removed if it holds nothing else, and the group if it holds no tab
   (:need:`REQ_LAY_PRUNE`).

.. req:: A split of one is replaced by its child
   :id: REQ_LAY_COLLAPSE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A split of one child shows nothing a split does and only costs a level.

   A Vertical or Horizontal group left with one child, by any action, shall be
   replaced by that child, at any depth, and so shall one of a preset when it is
   loaded. This shall hold after a tab is moved out of a tab row and after
   Arrange Vertical or Horizontal. A group that is a tab shall stay, as a tab is a group
   (:need:`REQ_LAY_TAB_GROUP`).

.. req:: Add a view from the View menu
   :id: REQ_LAY_ADD_VIEW
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The menu adds a view without a drag, and a tab is not made for it.

   View › Add view shall list the view types, and a view type chosen shall add a
   view of it and select it. In an empty layout the new view shall be the whole
   layout (:need:`REQ_LAY_BARE`). Otherwise it shall go into the selected group
   or tab; where a view is selected, to the right of it, as a drop at its right
   side (:need:`REQ_LAY_DROP_SIDE`); where nothing is selected, to the right of
   the whole layout. It shall never make a group shown as tabs on its own.

.. req:: Add an empty group from a menu
   :id: REQ_LAY_ADD_MENU
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The menu of a view, and the menu of a tab at any level, shall have
   Add right and Add below, each listing the view types and then **Empty group**.
   A view type shall add a view of that type as if dropped at that side
   (:need:`REQ_LAY_DROP_SIDE`). Empty group shall add, at that side, a group
   shown as tabs with one tab, named "Tab" and a number, that is empty and shows
   the view types. For a tab, the new view or group shall land beside the content
   of the tab, inside the tab, at every level, the outermost group included.

.. req:: Empty groups show the view types
   :id: REQ_LAY_EMPTY
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A tab with no view, at any depth, shall show the view types, and a click on a
   type shall add a view of that type into the tab. A tab added empty, by the
   **+** or by Empty group, shall stay until a view is added to it or it is
   deleted. It shall be renamed and deleted as any tab.

.. req:: View types in a small group
   :id: REQ_LAY_PICKER_SMALL
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A group at the third level is often too small for the list of the types.

   Where an empty tab is too small for the list of the view types, blip shall
   show them as a row of icon buttons, each with its type name on hover, and
   where not even that fits, as one menu button listing them. Every view type
   shall be reachable in an empty tab of any size.

.. req:: Empty groups are removed
   :id: REQ_LAY_PRUNE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE, STK_CONFIDENCE

   A tab, or a Vertical or Horizontal group, that loses its last view or group,
   by a delete or by a move, shall be removed, and a delete shall be undone by
   :need:`REQ_LAY_UNDO`, which brings back the tab with the view. A group shown
   as tabs that has no tab left shall be removed. What was the whole layout and
   is removed shall leave the empty layout (:need:`REQ_LAY_BARE`). A tab added empty is not removed until
   it holds a view (:need:`REQ_LAY_EMPTY`). This shall hold at any depth, the outermost group included.

.. req:: Tab groups are frames
   :id: REQ_LAY_CARD
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A group of tabs holds cards, it is not one; as a card too, groups inside groups pile up cards that are hard to tell apart.

   blip shall show every group shown as tabs, at any depth and the outermost one
   too, as a frame and not as a card. Its tabs shall lie in a title row that is a
   card strip with no line under it, joined to the open view or group
   below, with the **+** after the last tab; no tab row shall span the width of
   the canvas. The body of the frame shall be the canvas, and the frame shall be
   edged in ``border_strong``. The titles of tabs shall not be cut off. The
   content of the frame shall keep the padding of :need:`REQ_LAY_DROP_EDGE` from
   its edge, which shows as canvas. Only views shall be cards, and a view shall
   lie on the canvas at every depth, with its title bar, also when it is the
   only view of a tab, and without an edge unless it is the selected view
   (:need:`REQ_APP_HL_CHOSEN`). An empty tab shall show the view types
   (:need:`REQ_LAY_EMPTY`) on the canvas, as the empty layout does. The look
   shall be the same in the light and the dark theme.

.. req:: Equal margin of the centre pane
   :id: REQ_LAY_MARGIN
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A narrower gap at the top than at the other sides looks like a mistake.

   The centre pane shall keep the same gap between its edge and the cards or
   frames of the layout on all four sides, the top included.

.. req:: The empty part of a nested tab row
   :id: REQ_LAY_NEST_ROW
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :priority: low

   The empty part of the tab row of any group shown as tabs shall not be
   dragged as the group and shall have no menu. It shall take a drop as
   :need:`REQ_LAY_DROP_TABS` says.

.. req:: Resize the views of a split
   :id: REQ_LAY_SPLIT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The user sets the room each view gets, and finds it again.

   Dragging the line between the views of a Vertical or Horizontal group shall
   resize them. The sizes shall be kept in the active preset and in a presets
   file with the rest of the layout, and come back with it.
