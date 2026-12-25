Presets
=======

A **preset** is a named set of the layout of the views, with all their
settings, and the connections, with their names and addresses. Keep one per
project, target or test bench and switch between them. One preset is active:
the views and connections you see are its own, and changing them changes it.
blip keeps all presets across restarts and starts with the one that was
active. If the kept presets cannot be read, blip starts with the default
preset and does not lose them, see :doc:`/help/troubleshooting`. The first
start has one preset, *Default*, with an empty layout and a connection to an
outpost on this machine.

Several windows of blip, or several tabs of the browser, share the presets: what
you change in one is kept, and the menu of the others offers it within a minute.
A window goes on showing its active preset as it is. When you change the same
preset in two windows, the one saved last stays.

Presets menu
------------

The **Presets** button reads *Presets: <name>* with the active preset. Its menu
lists the presets; the active one is highlighted. Click another to switch to
it. While the kept presets are of a newer version of blip, which blip leaves
as they are, the menu starts with *Changes to presets are not kept*.

**New preset…**
   Adds a preset and switches to it. The dialog asks what to start from:
   *Empty*, an empty layout and the default connection, or one of the presets,
   to copy it, e.g. to try out a layout and keep the original. It offers the
   name *Preset 1* (or the next free number), or the name of the copied preset
   with *copy*, selected to type over; the names of the presets differ.

**Rename preset…**
   Renames the active preset; the dialog opens with the name selected. The
   names of the presets differ.

**Delete preset…**
   Deletes the active preset after asking, and switches to the next one.
   :kbd:`Enter` confirms, :kbd:`Escape` cancels. The only preset cannot be
   deleted.

**Import presets…**, **Export presets…**
   Import presets from a file and export them to one, see below.

Switching to a preset, or adding one with **New**, keeps the
open connections that the new preset also has, with the same name and address,
and disconnects the others; connect again from the connection chip (see
:doc:`/blip/connecting`). The data received stays. While
recording, the active preset stays: switching, adding and deleting are
disabled. Stop recording first.

Exporting and importing
-----------------------

**Presets › Export presets…** asks which presets to export, all are checked
at first, and saves them to one JSON file, ``blip-presets.json`` by default.
In the browser, the file is downloaded. Keep it in a repository next to the
firmware, share it with the team or generate it, see :doc:`/reference/files`.

**Presets › Import presets…** opens a presets file, as does dropping one onto
the window. blip lists the presets in the file, all checked: uncheck those to
leave out. A preset with
the name of one you have is marked *replaces the existing one*; importing it
replaces that preset, with its layout and connections, and the button reads
**Import and replace** while a checked preset replaces one, else **Import**. Replacing the active
preset shows the imported one at once, so it is disabled while recording;
its choice comes back once recording stops. A file dropped while a dialog of
the presets is open is not imported: close the dialog and drop it again.

The native blip also imports a presets file at the start, with ``blip --layout
<file>``, see :doc:`/blip/files`.

blip opens presets files of its own and of older versions. A file of a newer
version of blip is refused, see :doc:`/help/troubleshooting`.

Next steps
----------

* :doc:`/blip/layout` -- arrange the views of a preset.
* :doc:`/blip/connecting` -- the connections of a preset.
* :doc:`/reference/files` -- the presets file, to keep, compare or generate.
