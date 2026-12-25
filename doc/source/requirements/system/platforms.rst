Platforms
=========

Where blip runs and what it keeps across restarts.

.. req:: Web application
   :id: REQ_PLAT_WEB
   :status: implemented
   :component: blip
   :satisfies: STK_ZERO_INSTALL

   blip shall run in current desktop web browsers as a WebAssembly
   application. In a browser without WebGL it shall say "blip needs WebGL,
   which this browser does not offer."

.. req:: Native application
   :id: REQ_PLAT_NATIVE
   :status: implemented
   :component: blip

   blip shall be buildable as a native desktop application on Linux, whose
   window opens 1280 × 800 points large and cannot be made smaller than
   800 × 500.

.. req:: Persist UI state
   :id: REQ_PERSIST_STATE
   :status: implemented
   :component: blip

   blip shall persist the presets, each with the layout of the views and the
   connections, and which preset is active across restarts.

.. req:: Presets
   :id: REQ_PRESETS
   :status: implemented
   :component: blip
   :satisfies: STK_LIVE_OBSERVE

   blip shall keep named presets, each with the layout of the views and the
   connections, show those of the active preset, and switch between them
   while not recording. Changes of the layout and the connections shall apply
   to the active preset. A new preset, and switching to another,
   shall keep the open connections that the new preset also has, with the same
   name and address, and disconnect the others.

.. req:: Presets menu and dialogs
   :id: REQ_PRESETS_DIALOGS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE, STK_CONFIDENCE

   The dialog to add a preset shall ask for the preset to copy, or none for an
   empty one, and for its name, offering one that follows the choice until it
   is edited. The dialog to rename a preset shall open with its name selected. The dialog
   to delete one shall be confirmed with Enter, once it has been shown, and
   cancelled with Escape. While the kept presets are of a newer version of blip
   and changes are not kept, the menu shall start with "Changes to presets are
   not kept".

.. req:: Rules of the presets
   :id: REQ_PRESETS_RULES
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LIVE_OBSERVE, STK_CONFIDENCE
   :rationale: blip always has a preset to show, a name tells presets apart, and a
      recording keeps the connections it started with.

   The last preset shall not be deleted. After a delete the next preset shall be
   the active one, or the one before it if the last was deleted. The name of a
   preset, new or renamed, shall not be blank and shall differ from that of
   every other preset, and its dialog shall say why a name is refused ("A preset
   needs a name", "Another preset has this name") and keep its button disabled. While
   recording, New preset, Delete preset and importing a presets file that
   replaces the active preset shall be refused, as switching is
   (:need:`REQ_PRESETS`).

.. req:: Presets of several windows
   :id: REQ_PERSIST_WINDOWS
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: Two windows of blip, or two tabs of the browser, keep their presets
      in one place, and the one closed last must not cost the user what the
      other kept.

   When several windows of blip run, each save of the presets shall keep those
   that another window added, changed or deleted since. Of a preset that both
   changed, what was saved last shall stay. A window shall go on showing its
   active preset as it is, and offer the other presets as they are kept.

.. req:: Kept presets that cannot be read
   :id: REQ_PERSIST_UNREAD
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: A start with the wrong presets must not cost the user the ones
      kept.

   When the presets kept across restarts cannot be read, blip shall start with
   the default preset and tell the user in a notice. Damaged presets shall be
   put aside and not overwritten by the next save. Presets of a newer version of
   blip shall be left as they are, with changes not kept
   (:need:`REQ_PRESETS_DIALOGS`).
