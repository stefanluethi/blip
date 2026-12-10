Platforms
=========

Tests of the requirements in :doc:`/requirements/system/platforms`.

.. test:: Presets are switched and kept
   :id: TEST_BLIP_PRESETS
   :status: implemented
   :component: blip
   :verifies: REQ_PRESETS, REQ_PERSIST_STATE

   ``blip/src/app.rs`` tests -- switching, adding, copying and deleting
   presets shows the layout and connections of each, and the presets menu
   does not switch while recording. ``kit/src/workbench/presets.rs`` tests --
   the presets are kept with the active one, kept presets of a newer version
   are not read.
   ``kit/src/workbench/connections.rs::connections_of_a_preset_keep_their_addresses_and_names_apart``
   -- the connections of a preset keep their addresses and names apart.
   ``kit/src/workbench/connections/tests.rs::a_preset_keeps_the_open_connections_it_also_has``
   -- a preset keeps the open connections of the same name and address and
   disconnects the others, forgetting the failures of those it drops.
   ``blip/src/app/tests.rs::switching_presets_keeps_the_layout_and_connections_of_each``
   -- switching shows the layout and connections of each preset.

.. test:: The presets menu and its dialogs
   :id: TEST_BLIP_PRESETS_DIALOGS
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_PRESETS_DIALOGS

   ``kit/src/workbench/presets/tests.rs`` --
   ``a_new_preset_starts_from_the_chosen_one_with_a_name_that_follows_it``
   checks that the offered name follows the preset chosen to copy until it is
   edited and Create asks for that copy;
   ``the_rename_field_takes_the_focus_once_with_the_name_selected`` checks that
   typing replaces the selected name and Tab moves on to the buttons;
   ``deleting_a_preset_is_confirmed_with_enter_or_kept_with_escape`` that the
   Enter that opened the dialog does not confirm it, a later Enter does, and
   Escape keeps the preset; ``the_presets_menu_tells_while_changes_are_not_kept``
   that the menu says "Changes to presets are not kept" only while kept presets
   of a newer version are not read.

.. test:: Rules of the presets
   :id: TEST_BLIP_PRESETS_RULES
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_PRESETS_RULES

   ``kit/src/workbench/presets/tests.rs::deleting_makes_a_neighbour_active_but_keeps_the_last_preset``
   -- the next preset becomes active, the one before for the last, and the only
   preset stays. ``the_active_preset_is_not_replaced_while_recording`` -- an
   import leaves out the active preset while recording.
   ``blip/src/app/tests.rs::presets_are_not_switched_while_recording`` -- the
   menu does not switch.
   ``kit/src/workbench/presets/tests.rs::a_blank_or_taken_name_is_refused_with_its_reason``
   -- for a blank name and the name of another preset the dialogs of New preset
   and Rename preset show "A preset needs a name" or "Another preset has this
   name" and disable Create or Rename; a new name, and in Rename the name the
   preset has, shows neither and leaves the button enabled.
   ``new_and_delete_are_disabled_while_recording`` -- New preset and Delete preset
   of the menu are disabled while recording and enabled while not.

.. test:: Kept presets that cannot be read are not lost
   :id: TEST_BLIP_PERSIST_UNREAD
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_PERSIST_UNREAD

   ``kit/src/workbench/presets/tests.rs::kept_presets_that_cannot_be_read_are_not_lost``
   -- kept presets of a newer version start the default preset with a problem to
   tell once and stay as they are after a save; damaged ones start it too, are put
   aside and are not in the way of the next save.
