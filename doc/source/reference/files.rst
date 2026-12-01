File formats
============

The files you keep, share and maybe generate with other tools.

Recording files (``.blip``)
---------------------------

The messages as received, a CBOR sequence compressed with gzip. blip saves
them, the outpost and sonde write them, blip opens them and the outpost
replays them. The format, with its versions, is described in
:ref:`recording-files`.

Presets files (``.json``)
-------------------------

One or more presets, each a layout of the views with all their settings and
the connections, exported with **Presets › Export presets** and imported with
**Presets › Import presets** or by dropping the file onto blip (see
:doc:`/blip/presets`). It is JSON, so it can be kept in a repository next to
the firmware, compared, edited and generated. blip keeps its own presets in
the same format.

.. code-block:: json

   {
     "version": 3,
     "presets": [
       {
         "name": "Bench",
         "connections": [
           {"name": "outpost", "address": "ws://127.0.0.1:3000/ws/outpost"}
         ],
         "layout": {"Group": {
           "name": "Overview",
           "kind": "Vertical",
           "shares": [2.0, 1.0],
           "children": [
             {"View": {"name": "Motor speed",
                       "kind": {"Plot": {"traces": ["motor.speed_rpm"], "interpolation": "Step"}}}},
             {"View": {"name": "Log", "kind": {"Logs": {}}, "wildcards": [""]}}
           ]
         }}
       }
     ]
   }

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Key
     - Meaning
   * - ``version``
     - The version of the format, see below.
   * - ``presets``
     - The presets, at least one.
   * - Preset ``name``
     - The name of the preset, not blank; the names in a file differ.
   * - Preset ``connections``
     - The connections, each with its ``name`` and ``address``; left out,
       none. The name is the source of the messages of the connection and
       may be empty, see :doc:`/blip/connecting`.
   * - Preset ``layout``
     - The root of the layout, one node as every child of a group is:
       ``{"Group": {...}}`` or ``{"View": {...}}``. A view alone is a layout
       of that view with no tab row. ``null`` or left out, an empty layout.
   * - Group ``name``
     - The name shown on its tab or card; may be empty.
   * - Group ``kind``
     - ``Tabs``, ``Vertical`` (stacked) or ``Horizontal`` (side by side).
   * - Group ``children``
     - Its groups and views, each ``{"Group": {...}}`` or ``{"View": {...}}``.
   * - Group ``shares``
     - The relative sizes of the children of a vertical or horizontal group;
       left out, they share equally.
   * - Group ``active``
     - The index of the child shown in a tab group; left out, the first.
   * - View ``name``
     - The title of the view.
   * - View ``kind``
     - The type of view, one of ``Plot``, ``States``, ``Table``, ``Xy``,
       ``Distribution``, ``Heatmap``, ``Logs`` and ``Actions``, with its
       settings, e.g.
       ``{"Plot": {"traces": ["motor.speed_rpm"]}}``.
   * - View ``formats``
     - The display format of traces by path: ``Hex``, ``Binary``,
       ``Scientific`` or ``Labels``, e.g. ``{"status.flags": "Hex"}``. A
       trace with labels from the target is shown with ``Labels`` unless it
       has an entry, so ``"Default"`` is saved for it to show the numbers.
   * - View ``wildcards``
     - The branches of the traces tree whose traces are all shown, also those
       that arrive later, by path; ``""`` is the root.

A tab is always a group: in a ``Tabs`` group every child is a ``Group``. A file
from before, with a ``View`` as a child of a ``Tabs`` group, still loads, with
each such view wrapped in a ``Vertical`` group of the view's name, so the tab
and its view have the same name; the next save writes the wrapped form.

The settings of each type of view are those of its properties (see
:doc:`/blip/views/index`), e.g. ``traces`` (the paths shown), ``interpolation``
of a plot, ``fit`` (``Expected`` or ``Values``) of a plot and an XY view,
``xs``, ``against`` and ``equal_axes`` of an XY view, ``mode`` of
a heatmap, ``layout`` of a table, ``shown`` of an actions view. A setting
left out takes its default, so a generated preset only needs what differs.
To find the key of a setting, change it in blip and export the preset.

A view refers to another by its number in the file: the views counted in the
order they appear, from 0, across all groups. A distribution linked to a plot
saves the number of that plot as ``link``; here it is linked to the plot,
view 0, and shows its traces, so it needs none of its own:

.. code-block:: json

   {"View": {"name": "Speed spread",
             "kind": {"Distribution": {"orientation": "Sideways", "link": 0}}}}

The kind was ``Histogram`` before the view had boxes; files with it still
load, and are saved as ``Distribution``. The settings of a distribution are
``show`` (``Bars``, ``Boxes`` or ``Both``), ``whiskers`` (``Iqr``, ``MinMax``,
``P5`` for 5--95 % or ``P1`` for 1--99 %), ``bins`` (``Auto``, ``Number`` or
``Width``), ``bin_count``, ``bin_width``, ``range`` (``[min, max]``, or
``null`` for auto), ``counts`` (``Linear`` or ``Log``), ``orientation``
(``Upright`` or ``Sideways``), ``axis_side`` (``Left`` or ``Right``),
``link`` and ``markers`` (``Off``, ``Mean`` or ``MeanSigma``). A ``link``
that is not the number of a plot links to nothing, and the distribution shows
its own ``traces``. Moving views changes their numbers, so edit ``link``
along with them.

Versions
~~~~~~~~

blip opens presets files of its own and of older versions; it refuses a file
of a newer version (*… holds presets of a newer version of blip*), so an older
blip does not open a version 3 file. It always exports the newest version.

.. list-table::
   :header-rows: 1
   :widths: 15 85

   * - Version
     - Change
   * - 1
     - The first.
   * - 2
     - Adds the number format ``Labels`` and ``fit`` of plots and XY views.
       Version 1 files load as they are, without a notice: a plot fits to the
       expected range of its traces if they declare one, as ``fit`` defaults
       to ``Expected``.
   * - 3
     - The ``layout`` of a preset is one node, ``{"Group": ...}`` or
       ``{"View": ...}``, or left out for an empty layout, where it was a group
       of tabs at the top level. Versions 1 and 2 load unchanged, their group
       as the root, which is then an ordinary group of tabs; a group of tabs
       that holds no view loads as the empty layout. A vertical or horizontal
       group of one child loads as the child.

Layout files of the development versions before presets are no longer
opened.
