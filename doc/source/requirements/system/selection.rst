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

   The sentence case of the titles and the cut of long names are checked by
   hand.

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
   holds none (a trace declared by metadata counts as held, so the sentence is not
   shown when only metadata has arrived), "Nothing is checked for the selected view" when the scope is
   Checked and nothing is checked (only then), "Nothing checked has arrived yet"
   when the scope is Checked, there is no search text, records of a table are
   checked but the table has not arrived (a checked trace that is neither received
   nor declared has a row of its own, :need:`REQ_SEL_STALE`), "Nothing matches the search" when the search
   hides all, and "The selected view can show none of these" when the scope
   is Showable and the view can show nothing of what there is.

.. req:: Traces the target declared in the tree
   :id: REQ_SEL_DECLARED
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A target that declares the unit, range or labels of a trace says
      that the trace exists; the user should be able to check it into a view
      before its first sample, as an announced action can be used on connect.

   A trace that a target declared with trace metadata (:need:`REQ_PROTO_METADATA`)
   shall appear in the tree as soon as blip has the metadata, before its first
   sample, in the folder of its path like any trace, and shall go on being shown
   once samples arrive. A trace without metadata shall still appear with its first
   sample. Metadata that has only a path shall remove a declared trace that has no
   samples from the tree. After Clear the traces that have metadata shall be in the
   tree, declared again. The same shall hold for the traces of an opened recording
   whose metadata has no samples. The rules of what is declared are those of
   :need:`REQ_LIB_STORE_DECLARED`; the tree adds nothing to the protocol, the
   outpost or sonde.

.. req:: Row of a declared trace
   :id: REQ_SEL_DECLARED_ROW
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Greyed out means that the view cannot show a row, and a declared
      trace can be checked; the type icon, which the user reads for what blip
      knows of a trace, is where the mark belongs.

   The row of a declared trace shall be a normal, checkable trace row, not greyed
   out, with a faint dashed circle in place of the type icon after its name,
   and "No samples yet" in its hover in place of the type, after the path and
   before the description. On the first sample the row shall get its type icon,
   and a caret for an array, in its place. While the session does not record and
   keeps only the latest value of a trace, the trace shall keep "No samples yet".
   The name rows of the table view shall show the same mark in their type column.

   The screenshots of the tree with a declared row and of a table with one are
   looked at by hand.

.. req:: Declared traces in the views
   :id: REQ_SEL_DECLARED_PICK
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   A declared trace shall be checkable in each view of numbers (plot, states,
   table, XY, histogram and distribution), which shall show it empty until data
   arrives; the check shall stay when it does. A check on a folder that picks the
   traces below it shall include its declared traces. A Heatmap, which needs an
   array whose kind a declared trace does not tell, shall grey a declared row out
   until the first sample shows an array. A declared trace checked in a plot that
   turns out to be an array shall stay checked as the whole array, as a trace
   that was an array from the start does.

.. req:: A checked trace that is neither received nor declared
   :id: REQ_SEL_STALE
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A preset with a trace that no target sends, or a typo, would
      otherwise stay checked without a row to uncheck it by; announced actions
      that no outpost announces are shown in the tree for the same reason.

   A trace that a view checks but that blip neither received nor has declared
   shall be added to the tree for that view, in the folder of its path. Its type
   column shall show a warning sign in the warning colour of the theme, and its hover
   shall say "Not received or declared". It shall be uncheckable there, and a row
   unchecked under the scope Checked shall stay as :need:`REQ_SEL_STAY` says. A
   checked path that is a received record, or an element of a declared array, is
   not stale. When
   the trace is declared or received later, the row shall turn into the row of a
   declared or of a received trace in place.

.. req:: Traces of many levels
   :id: REQ_SEL_DEEP
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: A wrong path of a target must not end blip, and with it what it
      recorded.

   A path, or a field name, of any number of levels shall show in the tree and be
   checkable. The tree may show the levels from the 128th on as one.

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
