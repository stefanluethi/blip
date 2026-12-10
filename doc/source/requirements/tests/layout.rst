Layout
======

Tests of the requirements in :doc:`/requirements/system/layout`.

.. test:: A delete of the layout is undone
   :id: TEST_BLIP_LAYOUT_UNDO
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_LAY_UNDO

   ``kit/src/workbench/layout/tests.rs`` --
   ``a_deleted_view_comes_back_by_undo_with_its_links``,
   ``a_deleted_tab_comes_back_by_undo_and_opens`` and
   ``clearing_the_layout_can_be_undone`` check that a view, a tab and the whole
   layout come back; ``undo_brings_back_the_layout_before_the_last_delete``;
   ``undoing_a_delete_keeps_the_changes_of_the_other_views``;
   ``changing_the_layout_after_a_delete_forgets_the_undo``;
   ``each_delete_has_its_own_undo_number``;
   ``clearing_an_empty_layout_keeps_the_undo_of_the_last_delete``.
   ``blip/src/app/tests.rs`` --
   ``delete_deletes_the_selected_view_until_undone_from_its_toast`` checks the
   notice "Deleted <name>" with Undo and that its button undoes;
   ``only_the_last_delete_offers_to_be_undone`` that the notice of an earlier
   delete goes. ``kit/src/workbench/toasts/tests.rs`` --
   ``the_action_of_a_toast_is_given_back_once_clicked`` and
   ``a_toast_is_dismissed_by_the_value_of_its_action``.

.. test:: Tabs are selected, renamed and deleted
   :id: TEST_BLIP_TABS
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_LAY_TABS

   ``kit/src/workbench/layout/tests.rs`` --
   ``double_clicking_a_tab_renames_it_and_a_click_only_selects_it``,
   ``the_cross_on_a_hovered_tab_deletes_it``,
   ``a_tab_tells_how_to_rename_and_move_it``, all three on the tabs of a group
   shown as tabs that is the whole layout, with no group of tabs above it.

.. test:: Properties of groups and views
   :id: TEST_BLIP_LAYOUT_PROPS
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_LAY_PROPS

   ``kit/src/workbench/layout/properties/tests.rs`` --
   ``groups_are_arranged_by_a_choice_of_three`` checks the choice of Horizontal
   and Tabs; ``a_blank_name_shows_the_name_kept_and_comes_back_on_leaving_the_field``;
   ``a_long_name_is_cut_off_before_the_kind``;
   ``arranging_views_as_tabs_puts_each_in_a_tab_named_after_it`` checks that Tabs
   clicked in Arrange of a Vertical group of three views gives three tabs named
   after their views, each holding just its view, in the same order, and that
   Vertical and then Tabs again keeps those three tabs as they are.

.. test:: Tabs of nested groups
   :id: TEST_BLIP_TABS_NESTED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_TABS

   ``kit/src/workbench/layout/tests.rs`` --
   ``the_plus_adds_an_empty_tab_at_the_end_of_its_group`` checks on the tree at
   depth 2 and 3 that the new tab is empty, vertical, named "Tab n", last, open
   and selected; ``the_plus_of_a_nested_tab_bar_adds_a_tab_and_opens_it`` that the
   **+** of a nested tab bar and the **+** of the outermost group each add a tab;
   ``nested_tabs_are_opened_selected_and_renamed_by_clicks`` that a click on a
   nested tab opens it and keeps the selection, a second selects it and a double
   click renames it, at depth 3 and 4; ``the_cross_on_a_hovered_nested_tab_deletes_it``
   (with Undo); ``a_nested_tab_tells_how_to_rename_and_move_it``;
   ``the_plus_of_a_nested_tab_bar_opens_a_tab_that_shows_the_view_types`` that
   after a click on the **+** of a nested tab bar the Heatmap icon of the view
   types lies in the card of the new tab and a click on it adds a view. The tests
   above run on ``nested()``, whose tabs are all groups:
   ``no_action_leaves_a_view_as_a_tab`` (the row "the fixture") checks that no tab
   of it, at any depth, is a view.

.. test:: Groups at every level
   :id: TEST_BLIP_NEST
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_NEST, REQ_LAY_PROPS

   ``kit/src/workbench/layout/tests.rs`` unit tests on a layout three groups deep
   (``nested()``) and ``kit/src/workbench/layout/properties/tests.rs``: groups of
   each kind hold views and groups at depth 2 to 4 and keep their children when
   their kind is changed; a nested tab is renamed and moved by the tree and by
   dragging with ``egui_kittest``; deleting a nested tab removes its views and the
   links to them, and Undo brings back the tab, its views, the links and the
   selection; the properties panel changes Arrange and the name of a group at
   depth 2 and 3.

.. test:: Nested groups survive saving and loading
   :id: TEST_BLIP_NEST_SAVED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_NEST_SAVED

   ``kit/src/workbench/layout/tests.rs`` unit tests: ``nested()``, with open tabs
   other than the first and an empty tab, is saved to JSON and loaded again, and
   the names, order, kinds and open tabs are the same and saving it again gives
   the same JSON; a presets file with nested groups from before this change loads
   with its kinds, names, shares, open tab and empty group;
   ``a_layout_with_views_as_tabs_loads_with_each_in_a_tab_named_after_it`` checks
   that a saved layout with a view as a top tab and two views as the tabs of a
   group at depth 2 loads with each of them in a tab named after it that holds
   just it, the open tab at both levels still open; that saving it writes no view
   as a tab; and that loading and saving that again gives the same JSON. The
   version of the presets file and the layouts of today that it reads are checked
   by :need:`TEST_BLIP_PRESETS_V3`.

.. test:: Drops at the side and the middle of a view
   :id: TEST_BLIP_DROP_VIEW
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_DROP_SIDE, REQ_LAY_DROP_CENTER

   ``kit/src/workbench/layout/tests.rs`` unit tests of the layout tree on
   ``nested()`` and ``default_layout()``, the tree part: dropping at a side of a
   view at depth 3 to 5 goes next to it along its group, makes a new group across
   it, or turns a group of just the two, also for a view in a tab, where it goes
   next to it in the tab or forms a group in it
   (``side_drops_at_depth_3_and_4_go_next_to_the_view_or_group_with_it``);
   ``a_middle_drop_makes_a_tab_group_in_the_place_of_the_view`` checks at depth
   2, 3 and 4, and on a view alone in a nested tab, that the middle drop puts a
   group shown as tabs, "Group n", in the place of the view, of two tabs named
   after the view and the dragged one that hold one each, the dragged one last,
   open and selected;
   ``a_middle_drop_on_the_only_other_child_turns_the_group_into_tabs`` that a
   group of just the two turns into those two tabs, and a group of tabs dropped
   stays a tab as it is; a group is not dropped into itself at any depth. The
   pointer part:
   ``kit/src/workbench/layout/drag/tests.rs`` --
   ``the_middle_of_a_view_is_inset_by_a_quarter_and_at_least_40_px``,
   ``a_card_takes_the_middle_as_a_whole_and_the_rest_by_side`` and
   ``the_marker_is_the_half_at_a_side_and_the_whole_view_in_the_middle`` check the
   middle zone, the drop it gives and the marked area; ``kit/src/workbench/layout/tests.rs``
   -- ``dragging_a_view_to_the_middle_of_another_stacks_them_as_tabs`` drags with
   ``egui_kittest`` to the middle of a view and checks the group of two tabs of
   one view each.
   ``drops_on_a_view_that_is_the_whole_layout_group_it_with_the_dropped_one``: on a
   layout that is one view, a drop at its left and at its bottom side gives a
   Horizontal and a Vertical group of the two, in the order of the side, and a
   middle drop a group shown as tabs of two tabs of a view each, the dropped one
   open, and that group is the whole layout; and a tab that holds one view, dragged by
   its tab button and dropped at the top side of a view, lands as that view, its
   name dropped, in a Vertical group with it, and a tab with more children lands
   as a group, not as a tab (a drop on a tab row keeps it a tab:
   :need:`TEST_BLIP_DROP_TABS`). A layout after such a drop comes back from saving
   and loading as it was.

.. test:: Drops on a tab row
   :id: TEST_BLIP_DROP_TABS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_DROP_TABS, REQ_LAY_NEST_ROW

   ``kit/src/workbench/layout/tests.rs`` unit tests of the layout tree on
   ``nested()``, the tree part: ``dropping_on_a_tab_row_adds_a_tab_at_every_depth``
   checks that dropping before or after a tab (the left and the right half of
   its header) adds a dragged view as a new tab named after it that holds just
   it, and a dragged group as it is, at that place and nothing else changed in
   that row, for the tabs of the outermost group (depth 1), at depth 3 and 4; and that dropping
   into a group shown as tabs, as on the empty part of its row, adds a dragged
   view in a new last tab named after it, at depth 0 and 3 (at depth 3 also that
   the tab is open and the view selected), and a dragged group as the last tab;
   ``dropping_onto_an_empty_tab_puts_it_in`` that dropping onto an empty tab puts
   the dragged one into it. The pointer
   part: ``kit/src/workbench/layout/drag/tests.rs`` --
   ``the_empty_part_of_a_tab_row_takes_the_dragged_one_as_last_tab`` checks the target
   of the empty part of a row, its marked area and line, and that a tab button comes
   first; ``kit/src/workbench/layout/tests.rs`` with ``egui_kittest`` --
   ``dropping_on_the_empty_part_of_a_nested_tab_row_adds_the_last_tab`` (a
   dragged view goes in a new last tab named after it, opened),
   ``hovering_a_nested_tab_while_dragging_opens_it_and_an_empty_tab_takes_the_drop``
   and ``the_empty_part_of_a_tab_row_drags_nothing_and_has_no_menu`` (on the row of
   a nested group and of the outermost one, nothing moves and a right click shows
   no Rename or Delete);
   ``dragging_a_view_or_a_tab_onto_a_tab_row_adds_it_as_a_tab_there``: a view
   dropped on the right half of a tab of the outermost group and on the left half
   of a nested tab gets a new tab named after it, holding just it, at that place,
   and a tab dropped on the empty part of the outermost row and on the right half
   of a nested tab goes in as it is, at that place.

.. test:: Add right and Add below
   :id: TEST_BLIP_ADD_MENU
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_ADD_MENU

   ``kit/src/workbench/layout/tests.rs`` --
   ``the_menus_list_the_view_types_then_empty_group_at_every_level`` (with
   ``egui_kittest``) checks that the menus of a view and of a nested tab list the
   view types and then Empty group, that Empty group adds the group there, and
   that the menu of a tab of the outermost group has Add right and Add below with
   Empty group;
   ``empty_group_from_the_menu_adds_a_tab_group_with_one_empty_tab`` checks on the
   tree that Empty group at a side of a view, in a column, a row and a group of
   tabs, adds a group of tabs "Group n" with one empty tab "Tab n", selected and
   open, and beside a view that is the whole layout makes a Horizontal group of
   the view and the new group the whole layout;
   ``add_right_and_below_on_a_tab_go_at_the_side_of_its_whole_group`` checks that
   a view type or Empty group beside a tab goes beside the content of the tab,
   inside it, keeping the tab, at depth 2 and 3 and for a tab of the outermost
   group: the tab keeps its name and place, and holds its content, moved one level
   down where the side is across it, and the new view.

.. test:: Empty tabs show the view types
   :id: TEST_BLIP_EMPTY_GROUP
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_EMPTY, REQ_LAY_PICKER_SMALL

   ``kit/src/workbench/layout/picker/tests.rs``
   ``the_view_types_shrink_to_icons_then_to_a_menu`` checks the form of the
   picker for 8 types at ten sizes (list, icons, menu) at both sides of each
   limit. ``kit/src/workbench/layout/tests.rs`` with ``egui_kittest``:
   ``a_view_type_clicked_in_an_empty_tab_is_added_to_it`` (the list);
   ``a_small_empty_tab_shows_the_view_types_as_icons`` (no type name shown, the
   name on hover of the icon, a click adds the view and selects it);
   ``a_tiny_empty_tab_shows_the_view_types_in_a_menu`` (no icon of a type shown,
   the button "Add a view" opens a menu and a type chosen adds the view);
   ``an_empty_nested_tab_shows_the_view_types_and_takes_a_view`` (an empty tab at
   depth 3 and a new one at depth 2: the icons lie inside the rect of the tab
   and inside the card of its group, below the tab row, and a click adds a
   view); ``an_empty_nested_tab_stays_until_filled_or_deleted`` on the tree: a tab
   added empty by the **+** or by Empty group stays empty through a delete and a
   move elsewhere, is renamed and deleted, and comes back empty by Undo; a view
   added to it and deleted again removes the tab (:need:`TEST_BLIP_PRUNE`).

.. test:: Empty groups are removed
   :id: TEST_BLIP_PRUNE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_PRUNE

   ``kit/src/workbench/layout/tests.rs`` unit tests on ``nested()``: a Vertical or
   Horizontal group left empty by a delete or a move is removed with the groups
   above it that it leaves empty, the tab among them, and Undo of the delete
   brings them back
   (``a_group_left_empty_by_a_delete_is_removed_with_the_groups_above_it_it_empties``,
   ``a_group_left_empty_by_a_move_is_removed``);
   ``a_tab_left_empty_by_a_delete_or_a_move_is_removed``: a tab left empty by a
   delete is removed, Undo brings it back with its view, selected, and the tab
   open, and one left empty by a move is removed while the empty tab beside it,
   which the move did not empty, stays (a tab added empty:
   :need:`TEST_BLIP_EMPTY_GROUP`);
   ``deleting_the_last_view_of_the_layout_leaves_the_empty_layout``: deleting the
   two views of the only tab of the group of tabs that is the whole layout leaves
   the empty layout, and Undo brings back the group, the tab and the view deleted
   last; deleting a view that is the whole layout leaves the empty layout, and
   Undo brings it back; ``a_nested_tab_group_without_tabs_is_removed``: a group
   shown as tabs at depth 3 whose last tab is deleted is removed and Undo of the
   delete brings it back, one at depth 2 whose last tab is moved out is removed,
   the outermost group whose only tab is deleted is removed, leaving the empty
   layout, and Undo brings it back, and its only tab dropped at its edge leaves the
   group removed and the tab, with its content, the whole layout.
   ``removing_a_group_removes_its_views`` and ``clearing_the_layout_can_be_undone``
   check the empty layout after the only tab is removed and after Clear layout.

.. test:: Nested tab groups are framed
   :id: TEST_BLIP_NEST_SHOT
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_LAY_CARD

   ``blip/src/app/screenshots.rs::screenshots_layouts`` renders
   ``layout-nested-tabs``, a plot beside a tab group of two tabs of a view each,
   from the demo recording in the light and the dark theme, for the layout guide
   and to check by eye (design review) that the tabs sit in the title row of the
   frame around the open tab, the view in it shows its title bar, the **+**
   follows the last tab and that no tab row spans the canvas; it asserts nothing.
   The shots that showed the top tab line are redone, with the outermost group as
   a frame, and are rendered again in both themes without the line under the
   tab row and without edges on the view cards but the selected one. The shots show it: in ``layout-nested-tabs`` the group "Pages" is a frame
   with its tabs *Overview* and *Sensors* in its title row, and the nested group
   a frame inside it, the views cards on the canvas; ``window`` and ``window-sensors`` show the demo layout's
   outermost group the same way, with no full-width tab line; the
   ``view-distribution-sideways`` shots have no tab row at all, the two views
   lie side by side on the canvas.
   ``kit/src/workbench/layout/tests.rs``
   ``nested_tabs_lie_in_the_title_row_of_one_card`` with ``egui_kittest``: the tab
   labels of the groups at depth 2 and 3 and of the outermost group lie in the top
   ``TAB_BAR_HEIGHT`` of the rect of their group, and the open view or group
   starts ``DROP_BAND`` below it with the width of the group.
   ``a_tabbed_card_starts_as_high_as_the_card_of_a_view_beside_it``: the rect of a
   tab group has the top of the view beside it, lies at least ``DROP_BAND`` under the
   tab row of the outermost group, and its tab row starts at that top.
   ``a_tab_group_in_the_open_tab_of_a_tabbed_card_lies_inside_its_padding``:
   the rect and the tab row of a tab group in the open tab of another lie inside
   the rect of the outer one, at least ``DROP_BAND`` under its row.
   ``the_remaining_open_tab_of_a_card_is_marked_open_in_the_frame_the_open_tab_leaves``:
   the first frame after the open tab of a group is dragged out shows the tab
   that opens in its place in the look of what is chosen, as the only one.
   ``a_view_alone_in_a_nested_tab_shows_its_title_bar`` with ``egui_kittest``: the
   title of a view that is the only one of a tab at depth 3 and at depth 4 lies
   in the top ``TITLE_BAR_HEIGHT`` of its card. The layouts of
   ``blip/src/app/screenshots.rs`` hold no view as a tab; ``screenshots_layouts``
   and ``screenshots_panels`` render them.

.. test:: A tab is always a group
   :id: TEST_BLIP_TAB_GROUP
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_TAB_GROUP

   ``kit/src/workbench/layout/tests.rs`` -- ``no_action_leaves_a_view_as_a_tab``
   on ``nested()``, a row per action: after each of a drop at a side, at the
   middle (of a view in a group, alone in a nested tab, and the only other view
   of its group), before and after a tab header (nested and at the top level),
   on a tab row (nested and at the top level), the **+**, Add right and Add below
   with a view type and with Empty group (beside a view and a nested tab), a view
   type added to an empty tab and to an empty group shown as tabs, a view added
   from the menu bar into a selected group shown as tabs, Arrange Tabs, a delete
   of a view and of a tab, Undo of each delete, a load of the layout through
   JSON and a load of a saved layout with views as tabs, it walks every group
   shown as tabs and checks that none of its tabs is a view, also after View › Add
   view into the selected group of tabs that is the whole layout.

.. test:: The layout needs no group of tabs
   :id: TEST_BLIP_BARE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_BARE

   ``kit/src/workbench/layout/tests.rs`` unit tests: ``the_default_layout_is_empty`` (no tile, saved as
   nothing, nothing selected); ``a_view_from_the_menu_bar_goes_by_the_selection_and_makes_no_tabs``
   (the first view added is the whole layout, :need:`TEST_BLIP_ADD_VIEW`);
   ``groups_of_tabs_are_made_only_by_the_user``: on a row of a plot and a column of
   two views, a delete, a delete of the whole layout, a move, Clear layout and an
   add, and adds by View › Add view and Add below leave no group shown as tabs, and
   a drop at the middle, Arrange Tabs and Empty group make one each. With
   ``egui_kittest``: ``a_view_type_clicked_in_the_empty_layout_is_the_whole_layout``
   -- the empty layout shows the view types and no **+** of a tab row, and a click
   on Plot makes the view "Plot 1" the whole layout, its title in the title bar of
   its card, with no **+** of a tab row.

.. test:: The outermost place is saved and loaded
   :id: TEST_BLIP_BARE_SAVED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_BARE_SAVED, REQ_LIB_LAYOUT_SAVED

   ``kit/src/workbench/presets/tests.rs`` --
   ``a_layout_is_kept_in_a_preset_as_it_is``: a layout that is empty, one view, a
   Vertical group, a Horizontal group (with shares) and a group shown as tabs
   (with its open tab) is made with ``from_saved``, stored with ``to_saved`` in the
   active preset, kept in a storage and loaded from it, and ``to_saved`` of the
   layout made from the kept preset gives the JSON of the saved form it was made
   from: nothing for the empty layout, the view alone with no group around it, and
   the groups with their kinds, names, shares, open tab and views.
   ``kit/src/workbench/layout/file.rs`` -- ``layout_survives_save_and_load`` and
   ``layouts_survive_json``: a Vertical group as the whole layout, with nested
   groups, and a group shown as tabs of every built-in view type, survive CBOR and
   JSON.

.. test:: Drops at the edge of a group
   :id: TEST_BLIP_DROP_EDGE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_DROP_EDGE

   Tree part, ``kit/src/workbench/layout/tests.rs`` --
   ``a_drop_at_the_edge_of_a_group_of_tabs_puts_it_beside_the_group``: at each of
   the four sides of the outermost group of tabs and of the groups of tabs at
   depth 2 and 3 of ``nested()``, a view and a tab from elsewhere and a view from
   the group itself land in the group that holds the target group, of the kind of
   that side (Horizontal for left and right, Vertical for top and bottom),
   directly before or after it by the side; so the tab lands in a
   split as the view it holds, or as a group where it holds more, not as a tab. A view dropped at the edge of its own group removes the
   tab it was the last view of, and the group if that was its last tab, nested,
   and at the outermost place, where the view is then the whole layout; and a
   view or tab dropped on the band of a group inside another group at its edge
   lands beside the inner group, in the outer one. Pointer
   part, ``kit/src/workbench/layout/drag/tests.rs`` --
   ``the_padding_of_a_group_of_tabs_takes_the_drop_beside_the_whole_group``: with
   a group of tabs nested at the right and bottom of an outer one, a card inside
   the padding of the other, points in the padding along the left, right and
   bottom edge and between the tab row and the content give, for both groups,
   that group with that side, on the sides they share and at the top; the marked
   area is the half of the group at that side, for the top the upper half with
   the tab row. Just inside the inner band the view takes the drop at its side,
   on the tab row the tab button and the empty part of the row do. A view and a
   tab of the inner group dropped on its band give that group; a group that holds
   the inner one gets no target on the inner band and the outer group on the
   outer band. With ``egui_kittest``,
   ``dragging_to_the_edge_of_a_group_of_tabs_puts_the_view_beside_it``: a view
   dragged to the top band of another group, nested, lands above it in a
   Vertical group. In a group of tabs that is the open tab of another, itself in
   the open tab of the outermost group, a view dragged into the right band of the
   outermost group lands right of it, one band further in right of the middle
   group, two bands further in right of the innermost group, its own, where a tab
   of one view lands as its view too; three bands further in, on the card of the
   view, that tab lands as its view right of the view. Dragged just below the tab
   row of each of the three
   groups, the view lands above that group. Each time it lands next to the target
   in the group that holds it, of the kind of that side.

.. test:: A split of one is replaced by its child
   :id: TEST_BLIP_COLLAPSE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_COLLAPSE

   ``kit/src/workbench/layout/tests.rs`` -- ``a_split_left_with_one_child_is_replaced_by_it``: after a tab of one view is
   moved out of a tab row, and after Arrange Vertical or Horizontal on a group of
   tabs of one tab, no split of one is left, and it loads and saves as it was; on
   ``nested()``, the row at depth 3 left with one view by a delete is replaced by
   it, at its place and with its selection kept, Undo brings the row back, and a
   move of that view out replaces the row by its other child; a tab of one view
   and a group of tabs of one tab stay. On a layout whose outermost place is a
   Horizontal group of a view and a group of tabs, a delete of the view makes the
   group of tabs the whole layout, Undo brings the split back, and a move of the
   view into the tab replaces the split by the group of tabs, the moved view
   selected. A Vertical group of one view loaded as the whole layout loads as that
   view, and one in a tab loads with its view in the tab.
   ``a_drop_at_the_edge_of_a_group_of_tabs_puts_it_beside_the_group``
   (:need:`TEST_BLIP_DROP_EDGE`): a view dropped at the edge of the group of tabs
   that was the whole layout and held only it is the whole layout after.

.. test:: Add view from the View menu
   :id: TEST_BLIP_ADD_VIEW
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_LAY_ADD_VIEW

   ``blip/src/app/tests.rs`` --
   ``add_view_in_the_view_menu_lists_the_view_types_and_adds_the_one_chosen`` with
   ``egui_kittest``: View › Add view lists every view type, and XY chosen adds an
   XY view, which is selected. ``kit/src/workbench/layout/tests.rs`` --
   ``a_view_from_the_menu_bar_goes_by_the_selection_and_makes_no_tabs``: into the
   empty layout the view is the whole layout; with a tab selected it is the last
   child of the tab, with a group of tabs selected it is in a new last tab named
   after it; with a view selected in a Vertical tab it forms a Horizontal group
   with it, view first, and in a Horizontal group it goes right after it; with
   nothing selected the whole layout, a view, a Vertical group or a group of tabs,
   and the new view form a Horizontal group in that order; in none of these does
   the number of groups shown as tabs change, and the new view is selected each
   time.

.. test:: A tab group is a frame, only views are cards
   :id: TEST_BLIP_GROUP_WELL
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_CARD

   ``kit/src/workbench/layout/tests.rs`` --
   ``a_tab_group_is_a_frame_on_the_canvas_and_only_views_are_cards`` with
   ``egui_kittest``, in the light and the dark theme, on ``nested()`` with the
   empty tab of "Group 3" opened: for the outermost group, "Group 1" in its open
   tab and "Group 3" in a row in it, the group is edged in ``border_strong``
   over a ``canvas`` fill of the same rect, its tab row is filled ``card`` with
   no rect painted as its last pixel row, where the line was, and no ``card`` fill lies behind the
   part below the row, so the padding band and the empty tab with its picker
   show the canvas. The views "XY 1", "Table 1" and "Plot 1", at depth 2, 3 and
   4, none of them selected, are filled ``card`` and no rect with an edge lies
   on their cards.

.. test:: The centre pane has the same gap on all sides
   :id: TEST_BLIP_CENTRE_MARGIN
   :status: implemented
   :component: blip
   :verifies: REQ_LAY_MARGIN

   ``blip/src/app/tests.rs`` -- ``the_centre_pane_has_the_same_gap_on_all_sides``
   with ``egui_kittest`` on the whole app, for a layout of a plot alone and for
   one that is a group of tabs: the cards and frames of the layout (the rects
   filled ``card`` or edged in ``border_strong`` inside the centre pane, its
   ``canvas`` fill) span a rect that lies ``GAP`` from each of the four edges of
   the pane, the top included. The layouts of ``blip/src/app/screenshots.rs``
   take the same margin, ``CENTRE_MARGIN`` in ``blip/src/app.rs``.

.. test:: The views of a split are resized by their splitter
   :id: TEST_BLIP_SPLIT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LAY_SPLIT

   ``kit/src/workbench/presets/tests.rs::a_layout_is_kept_in_a_preset_as_it_is``
   -- the shares of a Vertical and a Horizontal group are kept in a preset and
   come back unchanged.
   ``kit/src/workbench/layout/tests.rs::dragging_the_line_between_two_views_resizes_them_and_is_saved``
   -- in a Vertical group of a plot and a log view with equal shares, dragging the
   line between them 100 points down makes the plot 100 points taller and the log
   view 100 points shorter, the saved shares take the ratio of their heights, and
   the layout loaded from its saved JSON has the same shares. A Horizontal group
   is not dragged.
