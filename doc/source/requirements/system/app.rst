Application
===========

How the window of blip behaves: keys, notices and labels, and the options of
the native application.

.. req:: Keyboard shortcuts
   :id: REQ_APP_SHORTCUTS
   :status: implemented
   :component: blip
   :satisfies: STK_CONFIDENCE
   :rationale: Recording, playing and going live are done while the hand is on
      the target or the mouse is on a plot.

   blip shall offer these keys, and list them under Help › Keyboard shortcuts: R
   to record or stop, Space to play or pause, L to go live, Escape to release
   the time cursor, Ctrl+F to search the traces, F2 to rename and Delete to
   delete the selected view of the tab shown, Ctrl+O to open a recording and
   Ctrl+S to save it. Escape shall release the time cursor only after it has
   cancelled a field, closed a menu, a dialog or the list of connections. No
   key shall act while a text field has the focus or a dialog is open, and
   Space and Delete shall wait while a menu is open. R shall ask as the Record
   button does (:need:`REQ_FILE_UNSAVED`).

   The keys L and Ctrl+O and the list under Help are checked by hand.

.. req:: Notices
   :id: REQ_APP_NOTICES
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE, STK_LIVE_OBSERVE

   blip shall tell what happened in notices of three levels: neutral ones that
   confirm, such as "Saved a.blip", warnings and errors. Neutral notices and
   warnings shall disappear on their own, errors shall stay until the user
   closes them, also when more notices come than are shown at once, unless all
   of them are errors, and a notice shall be able to offer a button of its own such as
   Undo. One with a button shall also show beside as many errors. A notice repeated while it is shown shall be counted and shown for
   longer instead of stacked, unless it has a button.

.. req:: Controls say what they do
   :id: REQ_APP_LABELS
   :status: implemented
   :component: blip
   :satisfies: STK_CONFIDENCE

   The button of the Presets menu shall show "Presets: " and the name of the
   active preset. The View menu shall have the entries "Traces panel" and
   "Properties panel", each checked while its panel is shown, and "Light
   theme", "Dark theme" and "System theme", the one in use chosen. Help ›
   Documentation shall open in a new tab.

   The other entries of the View and Help menus and the new tab of the
   documentation are checked by hand.

.. req:: Start with a layout and a recording
   :id: REQ_APP_ARGS
   :status: implemented
   :component: blip
   :satisfies: STK_AGENT, STK_REVIEW
   :rationale: An agent that collected data with the MCP server (:doc:`mcp-tools`)
      launches blip with it for the user.

   The native blip shall take the options ``--layout <file>`` and ``--recording
   <file>``, each alone or both, and the web app none. With ``--layout`` blip
   shall import the presets of the file, a presets file of any version it reads
   (:need:`REQ_FILE_PRESETS`), as Import does, without its dialog, replacing a
   kept preset of the same name, and make the first preset of the file the active
   one, with its layout shown. With ``--recording`` blip shall open the
   recording, as Open does, so that it shows in the layout that is active, the
   one of the file given or else the one kept. The connections of the preset
   shall be listed and not opened.

.. req:: A bad option is told before the window
   :id: REQ_APP_ARGS_ERRORS
   :status: implemented
   :component: blip
   :satisfies: STK_AGENT, STK_CONFIDENCE
   :rationale: The agent that launched blip sees the message and the exit status;
      a window that opened empty would tell it nothing.

   An unknown option, an option without its file, a file that cannot be read, a
   ``--layout`` file that is not a presets file and a ``--recording`` file that is
   not a recording shall be told on standard error, and blip shall exit with a
   status other than 0 before a window opens.

.. req:: The side panels stay collapsed
   :id: REQ_APP_PANELS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE
   :rationale: A user who works with a wide layout hides the panels once.

   The traces panel and the properties panel shall each collapse and expand,
   from the View menu or by dragging the edge of the panel past its smallest size
   (:need:`REQ_APP_LABELS`). Whether they are collapsed shall be kept across
   restarts, with the state of blip and not in a preset.
