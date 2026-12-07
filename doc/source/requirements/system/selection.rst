Traces tree
===========

The tree on the left, "Traces, actions and logs", in which the user chooses
what the selected view shows.

.. req:: Reading the traces tree
   :id: REQ_SEL_MARKS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The tree shall mark a folder that picks the traces below it, also those that
   appear later (a wildcard), with a faint "+" and say on hover whether it is
   picking. A view that shows one trace, such as a Heatmap, shall offer radio
   buttons in place of checkboxes, and in an XY view the hover of a whole array
   shall say that it replaces the other traces. Long names shall end in "…".
   The titles of the panels and of their sections shall be written in sentence
   case, and the left panel shall be called "Traces, actions and logs".

.. req:: Narrowing the traces tree
   :id: REQ_SEL_FILTER
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The funnel and the check-square read as filters in general and
      stood apart from the search; one choice set into the search says in words
      what is searched.

   Inside the left end of the search field the tree shall have one scope button
   with the choices All, Showable and Checked, in place of the filter buttons.
   Showable shall show only what the selected view can show, Checked only what is
   checked for it. Its menu shall name the selected view, e.g. "What Motor speed
   can show". At All the button shall be quiet; at Showable or Checked it shall
   take the chosen look, which is the sign that a filter is on. The search shall
   look in the scope. One X in the field shall clear the text and set the scope
   back to All. The X shall show only while there is something to clear: text in
   the search, or a scope that narrows.

.. req:: Count of the checked traces the search hides
   :id: REQ_SEL_HIDDEN
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   When the search hides checked traces, the field shall show how many, as
   "+N checked", and no line of its own. On hover it shall name the hidden paths and
   say trace, action or log as fits the selected view.

.. req:: Opening and closing the traces tree in bulk
   :id: REQ_SEL_BULK
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE

   A horizontal menu ⋯ in the title row of the panel shall offer Expand all and
   Collapse all, and an Alt+click on the caret of a folder shall open or close
   everything below it.

.. req:: A row unchecked under Checked stays
   :id: REQ_SEL_STAY
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A row that vanishes under the pointer cannot be checked again,
      and moves the rows below it.

   With the scope on Checked, a row the user unchecks shall stay in its place,
   unchecked, until the pointer leaves the tree or the search text, the scope or
   the selected view changes.

.. req:: Empty traces tree
   :id: REQ_SEL_EMPTY
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The panel holds little text; the scope sits beside the field, so
      the sentences do not repeat it.

   When the tree has no rows, it shall say why in one of five sentences, and
   none of them names the scope: "No traces, actions or logs received" when the store
   holds none, "Nothing is checked for the selected view" when the scope is
   Checked and nothing is checked (only then), "Nothing checked has arrived yet"
   when the scope is Checked, there is no search text, traces are checked but
   none of them has arrived, "Nothing matches the search" when the search
   hides all, and "The selected view can show none of these" when the scope
   is Showable and the view can show nothing of what there is.

.. req:: The traces tree without a selected view
   :id: REQ_SEL_NO_VIEW
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Without a view there is nothing to choose, so the panel is a
      list to browse and says nothing about it.

   While no view is selected the tree shall be a plain list to browse: it shall
   show no checkboxes and no sentence about the selection, and its folders shall
   still open and close. The scope button shall be disabled and read All.

.. req:: Lifetime of the scope
   :id: REQ_SEL_SCOPE_LIFE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   The scope shall stay when another view is selected. It shall not be saved: like
   the search, it shall be All after a restart, when a recording file is opened and
   when a connection opens. blip shall start from
   the state saved by an earlier version without reading its two toggles.

.. req:: Traces tree from the keyboard
   :id: REQ_SEL_KEYS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE, STK_CONFIDENCE

   Ctrl+F shall put the focus on the text of the search of the tree, not on the
   scope button, opening the panel if it is collapsed. The arrow keys shall move the focus in the tree and open and
   close folders, and Space shall check the row in focus.
