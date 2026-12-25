Menu, files and settings
========================

File menu
---------

**Open recording** (:kbd:`Ctrl+O`)
   Reads a recording file. Until it is read, the connections and a running
   recording stay as they are, and cancelling the dialog leaves everything as
   it was. Pressing **Record** while the file is read cancels the opening:
   *Opening <file> was cancelled by recording*. Once read, blip disconnects all
   connections, stops recording and shows the data of the file as if it had
   been received, in place of all data, traces and actions before, with the
   time range fitted to all of it and the traces panel started anew. The
   name of the file shows in the connections chip and, natively, in the title
   of the window. A file that was cut off, e.g. because the outpost was
   killed, opens up to its last whole message, with a warning. Opening a
   recording also clears the failures of the connections that the chip shows.

**Save recording** (:kbd:`Ctrl+S`)
   Saves all messages received since the data was last cleared to a ``.blip``
   file named after the current time, with the names of their connections,
   also those of an opened recording. The file holds each message as blip received it,
   byte for byte, also those blip cannot read, e.g. of a newer protocol; only
   the latest trace metadata and actions at the start of a recording that
   began late are written anew. A recording you opened and save again is written unchanged, as it
   was opened. In the browser, the file is downloaded, and the menu item has
   no ellipsis, as it asks for nothing. blip tells *Saved <name>* in a notice;
   with nothing recorded, :kbd:`Ctrl+S` says *Nothing recorded to save*. A file
   you save over is replaced only once the new one is written beside it, so it
   stays as it was if the disk is full.

**Clear recording**
   Removes all received data but the latest trace metadata and actions of the targets,
   which they may send only when connecting or when they change. The recording
   starts again with them, so a saved recording has them too. It is disabled
   without data.

Discarding an unsaved recording
-------------------------------

A recording is **unsaved** from its first recorded message until you save it,
clear it or replace it. blip asks before it drops an unsaved recording: *Discard
the unsaved recording?* with **Discard** and **Cancel**: :kbd:`Enter`
discards and :kbd:`Escape` cancels. It asks before **Record**, **File › Clear recording**, opening a
recording and dropping one onto the window, and when you quit: *Quit and
discard the unsaved recording?*. The browser warns when you reload or leave the page.
If the first messages are recorded only while a file is read, blip asks once it is read.

Connecting does not wipe an unsaved recording: it stays, and the logs of the
new connection are not added to it. A recording you opened is not unsaved until
you record anew.

Recording and presets files can also be **dropped onto the window**; blip
tells them apart by their contents. A dropped presets file is imported, see
:doc:`/blip/presets`.

Recording files are also written by the outpost (``record``, see
:doc:`/outpost/index`) and by sonde's ``FileSink`` (see :doc:`/sonde/index`),
and the outpost replays them. Their format is described in
:doc:`/reference/protocol`.

Starting with a layout and a recording
--------------------------------------

The native blip can open files at the start, e.g. a recording an agent saved with
:doc:`/mcp/index`; the web app takes no options::

   blip --layout bench-layout.json --recording bench-run.blip

``--layout <file>``
   Imports the presets of the file, as **Import presets** does but without its
   dialog. A preset of the same name as one you have replaces it; the first
   preset of the file becomes the active one and its layout shows. Presets files
   of older versions open as ever.

``--recording <file>``
   Opens the recording as **Open recording** does, so that the data shows in
   the active layout: the one of ``--layout`` if given, else the one kept. If
   there is an unsaved recording, blip asks before it replaces it.

The connections of the preset are listed and not opened. blip tells an unknown
option, an option without a file, a file it cannot read, and a file that is no
presets file or no recording on standard error, and exits with status 2 before
the window opens.

View menu
---------

**Add view** adds a view of the chosen type after the selected view, and
**Clear layout** removes all views and tabs of the active preset, keeping its
connections, see :doc:`/blip/layout`. **Undo delete** brings back the view, tab
or group, or the layout, that was deleted last.

**Zoom in**, **Zoom out** and **Reset zoom** (with the zoom in percent) zoom the
whole UI, also with :kbd:`Ctrl` and :kbd:`+`, :kbd:`-` and :kbd:`0` in the
native app. In the browser, these keys zoom the page. The zoom is kept across
restarts.

Presets menu
------------

The button reads *Presets: <name>* with the active preset. The menu has the
presets to switch between, and **New**, **Rename** and
**Delete preset**, **Import presets** and **Export presets**, see
:doc:`/blip/presets`.

Help menu
---------

The version of blip, **Keyboard shortcuts**, see :doc:`/blip/controls`, and a
link to this documentation, which opens in a new tab.

.. _memory-limit:

The memory limit
----------------

blip keeps the samples and log entries it received in memory, up to a limit:
4 GB natively and 2 GB in the browser, where 1 GB is 2\ :sup:`30` bytes. The chip
left of the connections in the menu bar shows what they take, a bar and the text
``0.6 / 2 GB``.

.. figure:: /screenshots/memory-gauge.png
   :target: ../_images/memory-gauge.png
   :class: screenshot
   :width: 330px
   :alt: The memory chip with a bar and 0.6 / 2 GB, and its popup with the bar and the limit choice 1, 2, 4, 8 and 16 GB.

   The memory chip and its popup.

In a narrow menu bar the chip shows the bar only; the text is in its hover text.

.. figure:: /screenshots/memory-gauge-narrow.png
   :target: ../_images/memory-gauge-narrow.png
   :class: screenshot
   :width: 330px
   :alt: The memory chip in a narrow menu bar: the bar only.

   The chip in a narrow menu bar.

When the limit is reached, blip drops the oldest data, by time and from all
traces and logs at once, down to 90 % of the limit, so that every view covers
the same window. The traces, their metadata and the actions stay, also those
that have no sample left. The chip then adds *Kept since* and the oldest time
kept, and its hover text names the time before which data was dropped.

.. figure:: /screenshots/memory-gauge-dropped.png
   :target: ../_images/memory-gauge-dropped.png
   :class: screenshot
   :width: 330px
   :alt: The memory chip after data was dropped: 1.9 / 2 GB, Kept since 17:12:03, and its popup with the hint that data before 17:12:03.412 was dropped.

   After data was dropped.

Click the chip to choose another limit under **Limit**: 1, 2, 4, 8 or 16 GB, in
the browser 1, 2 or 4 GB, which a page cannot address more of. The choice
applies at once.

.. figure:: /screenshots/memory-gauge-sizes.png
   :target: ../_images/memory-gauge-sizes.png
   :class: screenshot
   :width: 330px
   :alt: The popup of the memory chip with the sizes 1, 2, 4, 8 and 16 GB.

   The sizes of the limit.

A lower one drops at once what does not fit, without
asking. A sample that arrives later with a time before the window is dropped
without a notice. The limit is saved with the settings, not with a preset.

What is dropped is dropped from the views only. A recording keeps everything it
received, so saving it after data was dropped writes all of it. Opening a
recording larger than the limit reads the whole file and shows its newest part;
a notice says *Only the newest part fits the memory limit: shown from 12:03:04.*,
and saving it again writes the whole file.

.. figure:: /screenshots/memory-toast.png
   :target: ../_images/memory-toast.png
   :class: screenshot
   :width: 330px
   :alt: The notice Only the newest part fits the memory limit: shown from a time.

   The notice on opening a recording larger than the limit.

What blip remembers
-------------------

blip keeps, across restarts:

* the presets, each with its layout, with all settings of the views, and its
  connections, their names and addresses,
* which preset is active,
* the length of the window,
* the memory limit,
* the zoom, the theme and whether the side panels are hidden.

The native window starts at 1280 × 800 points and cannot be made smaller than
800 × 500. **View › Traces panel** and **View › Properties panel** hide or show
the side panels, and **View** chooses the light, dark or system theme. A browser
without WebGL shows *blip needs WebGL, which this browser does not offer.*

It does not keep the received data: save a recording to keep it. The native
app stores its settings in the configuration directory of the user, the web
app in the local storage of the browser for the site it is served from.

Next steps
----------

* :doc:`/reference/files` -- the formats of recordings and presets.
* :doc:`/blip/controls` -- all mouse and keyboard controls.
