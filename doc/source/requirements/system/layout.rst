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
   :rationale: One kind of tab: it is renamed, moved, deleted and given a menu in one way, whatever it holds.

   A tab of a group shown as tabs shall hold a view or a group directly, with
   no group around a view, and shall show the name of what it holds: the name
   of the view, or of the group. A view in a tab shall keep its title row with
   its icon, legend and menu but without its name, which its tab shows; it
   shall be renamed on its tab. A
   click on a tab shall select it and a double click shall rename what it holds.
   A tab hovered shall show a ✕ that deletes it with what it holds, and its
   tooltip shall say how to rename and to move it. This shall hold for the tabs
   of every group shown as tabs, at any depth of the layout and the outermost
   one included. Every tab bar shall have a **+** after its last tab that adds
   a tab at the end of that group and opens it, and the new tab shall be empty
   and show the view types.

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
   Vertical and Horizontal. Arrange Tabs on a group shall make each of its views
   and groups a tab, which shows the name of what it holds
   (:need:`REQ_LAY_TABS`). While the name of a view or group is blank in its field, the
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
   deleted with undo (:need:`REQ_LAY_UNDO`) and moved by drag in one way. A
   Vertical or Horizontal group that lies in a group of the same direction,
   however it got there, shall merge into it: its children shall join the outer
   group in its place, and its name shall be lost. A group of the other
   direction, and a group shown as tabs, shall stay a group.

.. req:: Nested groups are kept
   :id: REQ_LAY_NEST_SAVED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A layout with groups inside groups shall be kept in the active preset and in
   a presets file, and shall come back with the same groups and their kinds,
   names, order and open tabs, and the same views, apart from a group that
   merges into its parent (:need:`REQ_LAY_NEST`). A presets file written
   before groups were allowed at every level shall load as it did, and so shall
   one written by blip 1.x, in which a view in a tab lies in a tab of its own
   named after it: it shall load as that view in a tab
   (:need:`REQ_LAY_TABS`).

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

.. req:: What is dragged
   :id: REQ_LAY_DRAG
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A view shall be dragged by its title row, and a tab by its tab, at any depth.
   A tab shall move with what it holds: a view, or a group with its views. A
   view or group that is the whole layout has nowhere to go and shall not be
   dragged. The dragged one shall not be dropped into itself or into what it
   holds; over it, the zones of the groups around it still take the drop. After a
   drop the dragged view or tab shall be selected, unless it is a group that
   merged into the group it was dropped in (:need:`REQ_LAY_NEST`), and an undo
   offered for a delete shall be gone (:need:`REQ_LAY_UNDO`).

.. req:: Drop on a view or a group
   :id: REQ_LAY_DROP_ZONES
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: One set of zones for every view and group, so that a drop needs no band of canvas around a group.

   While a view, or a tab with what it holds, is dragged over a view or a group
   of the layout, blip shall show where it would land, and dropping shall put it
   there. Every view and group shall have a zone at each side, the half of it at
   that side; a Vertical group has none above and below and a Horizontal group
   none left and right, as its children have them. Dropping at a side shall put
   the dragged one at that side: where the group of the view already arranges
   its children in the direction of that side (Vertical above and below,
   Horizontal left and right), next to the view in that group; in any other case
   the view and the dragged one shall form a new group in the direction of that
   side, in the place of the view. The middle of a view, or of a Vertical or
   Horizontal group, away from its sides, shall be a zone too: dropping there
   shall make a group shown as tabs, in its place, of it and the dragged one,
   which shall come after it and be open. The area of a group shown as tabs
   below its tab bar shall be a zone of that kind: dropping there shall add the
   dragged one as the last tab of the group and open it. At the ends of a
   Vertical or Horizontal group and between its views there shall be a thin zone
   that puts the dragged one into the group at that place. Where zones overlap,
   the one whose centre is nearest to the pointer shall win, and the outer one
   where they are as near. This shall hold at any depth, for a view or group
   that is the whole layout, and for the group the dragged one comes from; the
   group it leaves is then handled as :need:`REQ_LAY_PRUNE` says.

.. req:: Drop on a tab bar
   :id: REQ_LAY_DROP_TABBAR
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   While a view, or a tab with what it holds, is dragged over the tab bar of a
   group shown as tabs, blip shall show where it goes, and dropping shall add it
   as another tab of that group: between two tabs where dropped between them,
   and as the last tab where dropped after the last one. A view dropped shall be
   a tab of its own, showing its name. This shall hold for the tab bar of every
   group shown as tabs, at any depth and the outermost one included. Hovering a
   tab while dragging shall open it. Dropping onto an empty tab shall put the
   dragged one into it.

.. req:: What shows while dragging
   :id: REQ_LAY_DROP_PREVIEW
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   While a view or a tab is dragged, blip shall outline the zone where a drop
   would land (:need:`REQ_LAY_DROP_ZONES`, :need:`REQ_LAY_DROP_TABBAR`), in the
   drop colour of :need:`REQ_APP_HL_STATES`, and no other part of the layout:
   not the group the drop goes into, and no title that follows the pointer. The
   dragged view or tab shall be shown veiled until it is dropped. That the
   outline is the only mark is checked by eye in a screenshot of a drag.

.. req:: A split of one is replaced by its child
   :id: REQ_LAY_COLLAPSE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A split of one child shows nothing a split does and only costs a level.

   A Vertical or Horizontal group left with one child, by any action, shall be
   replaced by that child, at any depth, and so shall one of a preset when it is
   loaded. This shall hold after a tab is moved out of a tab row and after
   Arrange Vertical or Horizontal. A group shown as tabs shall stay, with one
   tab too, as the user made it.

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
   side (:need:`REQ_LAY_DROP_ZONES`); where nothing is selected, to the right of
   the whole layout. It shall never make a group shown as tabs on its own.

.. req:: Add an empty group from a menu
   :id: REQ_LAY_ADD_MENU
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE

   The menu of a view, and the menu of a tab at any level, shall have
   Add right and Add below, each listing the view types and then **Empty group**.
   A view type shall add a view of that type as if dropped at that side
   (:need:`REQ_LAY_DROP_ZONES`). Empty group shall add, at that side, a group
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
   :need:`REQ_LAY_UNDO`, which brings back the tab with the view. A tab deleted
   shall go with the view or group it holds. A group shown as tabs that has no
   tab left shall be removed. What was the whole layout and is removed shall
   leave the empty layout (:need:`REQ_LAY_BARE`). A tab added empty is not
   removed until it holds a view (:need:`REQ_LAY_EMPTY`). This shall hold at any
   depth, the outermost group included.

.. req:: Tab groups are cards
   :id: REQ_LAY_CARD
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A group of tabs is one card with its tab bar on top, so that a tab shows what it holds: a group of tabs that holds several things has a thin frame around them, but for the one that is the whole layout, as all of the canvas belongs to it.

   blip shall show every group shown as tabs whose open tab holds a view, at any
   depth, as one card: its tab bar on top, joined to the open view below. Every
   tab bar shall have the **+** after the last tab; no tab row shall span the width of
   the canvas. What a tab holds as a group shall lie a small gap below the tab bar.
   A group shown as tabs that is not the whole layout, and whose open tab
   holds a group or is empty, shall have a thin outline around its tab bar and
   all that its open tab holds, with what it holds a small gap inside the
   outline, at each level; the group shown as tabs that is the whole layout
   shall have no outline, and what its open tab holds shall take the full width of the canvas. A view in a
   tab shall keep its title row below the tab bar, without its name, and a view shall lie on the
   canvas at every depth, also when it is the only view of a tab, without an edge
   unless it is the selected view (:need:`REQ_APP_HL_CHOSEN`). The titles of
   tabs shall not be cut off. An empty tab shall show the view types
   (:need:`REQ_LAY_EMPTY`) on the canvas, as the empty layout does. The look
   shall be the same in the light and the dark theme.

   That a group of tabs is one card with its tab bar on top, and that a nested
   group has its frame, is checked by eye in the screenshot
   (design review).

.. req:: The empty part of a nested tab row
   :id: REQ_LAY_NEST_ROW
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :priority: low

   The empty part of the tab row of any group shown as tabs shall not be
   dragged as the group and shall have no menu. It shall take a drop as
   :need:`REQ_LAY_DROP_TABBAR` says.

.. req:: Resize the views of a split
   :id: REQ_LAY_SPLIT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The user sets the room each view gets, and finds it again.

   Dragging the line between the views of a Vertical or Horizontal group shall
   resize them. The sizes shall be kept in the active preset and in a presets
   file with the rest of the layout, and come back with it.
