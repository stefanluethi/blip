Traces tree
===========

Tests of the requirements in :doc:`/requirements/system/selection`.

.. test:: The tree marks wildcards and picks one trace with radio buttons
   :id: TEST_BLIP_TREE_MARKS
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_MARKS

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``wildcard_folders_are_marked_and_tell_their_state`` checks the faint "+"
   of a folder that picks what is below it and its hover;
   ``branches_and_wildcards_below_others_are_known``;
   ``one_trace_views_pick_with_radio_buttons``. The sentence case of the titles
   and the cut of long names are checked by hand.

.. test:: The scope narrows the tree and the X clears it
   :id: TEST_BLIP_TREE_FILTER
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_FILTER

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``the_scope_narrows_the_tree_and_the_x_clears_it`` checks that the scope
   button lies in the field and reads All, unchosen, without an X; that its menu
   items "What Motor speed can show" and "Checked for Motor speed" show only the
   numbers of a plot and only the checked trace, with the button in the chosen look
   and an X in the field; that a search in Checked for an unchecked trace leaves
   "Nothing matches the search"; that the X clears the text and sets the scope back
   to All and then goes; and that text alone brings the X back.

.. test:: The count of the hidden checked traces is in the field
   :id: TEST_BLIP_TREE_HIDDEN
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_HIDDEN

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``the_field_counts_the_checked_ones_the_search_hides`` checks, for a plot with
   one and two checked traces hidden and an actions view with one action hidden, that
   "+1 checked" or "+2 checked" lies inside the field, "+2" in a narrow one, that its
   hover names the hidden paths with "trace" or "action", and that the count goes
   when the search is cleared.

.. test:: The tree is opened and closed in bulk
   :id: TEST_BLIP_TREE_BULK
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_BULK

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``alt_click_and_the_folders_menu_open_and_close_all_below`` checks that
   Collapse all in the ⋯ of ``folders_menu`` (which blip puts in the title row of the
   panel) closes all folders, and that an Alt+click on a caret opens all below it
   while a plain click opens one level.

.. test:: An unchecked row stays under Checked
   :id: TEST_BLIP_TREE_STAY
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_STAY

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``a_row_unchecked_under_checked_stays_until_the_pointer_leaves`` checks that
   with the scope on Checked a clicked row is unchecked and stays, unchecked, and is
   gone once the pointer has moved onto the search field, or the search text, the
   scope or the selected view has changed.

.. test:: The empty tree says why in five sentences
   :id: TEST_BLIP_TREE_EMPTY
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_EMPTY

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``the_empty_tree_says_why_in_five_sentences`` checks, one case per sentence
   (the one for checked paths that have not arrived among them)
   and a case of a search in Checked and in Showable, that exactly one of the five
   sentences is shown, the expected one, and a case of a store that holds only the
   metadata of a trace, which shows none of them. The sentence for checked paths
   that have not arrived is checked with a record checked in a table of records,
   as a checked trace has a row of its own (:need:`REQ_SEL_STALE`).

.. test:: Declared traces are in the tree
   :id: TEST_BLIP_TREE_DECLARED
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_SEL_DECLARED

   ``kit/src/widgets/view/trace_selection`` unit test
   ``declared_traces_are_rows_from_their_metadata_on`` checks on a store that gets
   ``TraceMetadata`` before any sample that the tree has a row for the path in its
   folder, and none for a path without metadata; that the row is still there once
   a sample arrives, and that a path without metadata gets its row with its first
   sample; that metadata with only a path removes the row of a declared trace with
   no samples; that after Clear the trace with metadata is a declared row again
   and the one without is gone; and that the trace of a recording whose metadata
   has no samples, read through ``read_file`` into a session, is a declared row.

.. test:: The row of a declared trace is marked
   :id: TEST_BLIP_TREE_DECLARED_ROW
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_DECLARED_ROW

   ``kit/src/widgets/view/trace_selection`` unit test
   ``the_row_of_a_declared_trace_has_a_dashed_circle_until_its_first_sample``
   checks that the row of a declared trace has a checkbox that is enabled and
   checks it, shows the dashed circle and no type icon, and that its hover is the
   path, "No samples yet" and the description, in that order. After the first
   sample of a number and of an array the rows have their type icons, the array
   its caret, and the hover of the number has its type. A trace that got a value
   while the session did not record keeps the dashed circle, and its hover says
   "No samples yet". ``kit/src/widgets/view/table`` unit test
   ``the_name_of_a_declared_trace_says_it_has_no_samples_yet`` checks that the
   name row of a declared trace in a table shows the dashed circle and no type
   icon. The screenshots ``panel-traces-declared`` of the tree with a declared row
   and ``view-table-declared`` of a table with one are looked at by hand.

.. test:: Declared traces can be checked into the views
   :id: TEST_BLIP_TREE_DECLARED_PICK
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_DECLARED_PICK

   ``kit/src/widgets/view/trace_selection`` unit test
   ``declared_traces_can_be_checked_into_the_views_of_numbers`` checks that a
   declared trace can be checked for a plot, states, table, XY and distribution
   (the histogram is a distribution), and that the check is kept and the row is an
   ordinary one once a sample arrives; that a folder checked for a plot picks its
   declared trace and one declared later; that a declared trace checked in a plot
   that then gets a sample of an array stays checked as the whole array; and that
   the row is disabled for a Heatmap until the first sample is an array.
   ``kit/src/widgets/view/heatmap`` unit test
   ``a_heatmap_of_a_declared_trace_says_it_has_not_been_received`` checks that a
   heatmap of a declared trace without samples shows the hint that it has not
   been received.
   ``kit/src/widgets/view/plot`` unit test
   ``a_plot_of_declared_traces_is_empty_with_its_legend_and_range`` checks that a
   plot draws the trace once samples arrive; the other views are not checked for
   drawing it.

.. test:: A checked trace that is not received or declared is in the tree
   :id: TEST_BLIP_TREE_STALE
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_STALE

   ``kit/src/widgets/view/trace_selection`` unit test
   ``a_checked_trace_neither_received_nor_declared_has_a_row_to_uncheck`` checks
   that a path checked in a plot that the store neither holds nor declares has a
   row in its folder with the warning sign and the hover "Not received or
   declared"; that a click unchecks it and, under the scope Checked, the row stays,
   unchecked, until the pointer moves onto the search field; and that when metadata
   for the path arrives the row has the dashed circle, and when a sample arrives
   the type icon, in the same folder; and that a path checked in a plot that is
   declared by its own metadata and then gets a record, and an element of a
   declared array before and after the array arrives, have no warning sign. The
   warning colour is looked at in the screenshot ``panel-traces-declared``.

.. test:: Without a view the tree is a plain list
   :id: TEST_BLIP_TREE_NO_VIEW
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_NO_VIEW

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``without_a_view_the_folders_still_open_and_close`` checks that with no view
   selected, and the scope left on Checked, the rows have no checkboxes and all are
   shown, the scope button is disabled and reads All, and a folder still closes.
   ``blip/src/app/tests.rs`` -- ``the_scope_stays_with_another_view_and_is_not_saved``
   checks that the panel without a view shows no sentence "Select a view".

.. test:: The scope is not saved
   :id: TEST_BLIP_TREE_SCOPE_LIFE
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_SCOPE_LIFE

   ``blip/src/app/tests.rs`` --
   ``the_scope_stays_with_another_view_and_is_not_saved`` checks that a saved state
   with the old fields ``compatible_only`` and ``checked_only`` loads with the scope
   All, that the scope stays Checked as a plot and a log view are selected, and that
   ``reset_traces_panel``, which a connection that starts afresh calls, sets it to
   All; ``opening_a_recording_stops_recording_and_starts_afresh`` that it is All
   after a recording file is opened. The path of a connection that opens is not
   tested on its own.

.. test:: The tree is used from the keyboard
   :id: TEST_BLIP_TREE_KEYS
   :status: implemented
   :component: blip
   :verifies: REQ_SEL_KEYS

   ``kit/src/widgets/view/trace_selection/tests.rs`` --
   ``ctrl_f_focuses_the_search`` checks that Ctrl+F focuses the text of the
   search and not the scope button;
   ``the_arrow_keys_move_the_focus_and_open_and_close_folders`` that the arrows
   open and close a folder and Space checks the row in focus.
