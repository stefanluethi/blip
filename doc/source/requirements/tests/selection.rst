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
   sentences is shown, the expected one.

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
