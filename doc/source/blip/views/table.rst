Table
=====

.. figure:: /screenshots/view-table.png
   :target: ../../_images/view-table.png
   :class: screenshot
   :alt: A table of values at the time cursor, with units and arrays.

The values of the checked traces at the time cursor, i.e. the latest sample
at or before it. Arrays show a few elements per dimension; hover them for
more, and hovering a value shows all its digits. Right-click a cell for **Copy
value** or **Copy row**, the row tab separated, or press :kbd:`Ctrl+C`
(:kbd:`⌘C`) to copy the row under the pointer. Values with labels show them, and hovering the name of a trace shows its
path, type and description.

A trace the target declared with metadata and that has no sample yet has a row
with a dashed circle in place of its type icon and an empty value.

.. figure:: /screenshots/view-table-declared.png
   :target: ../../_images/view-table-declared.png
   :class: screenshot
   :alt: A table with a row of a declared trace: a dashed circle and no value.

Properties, **Rows**:

* **Layout** -- *Traces*: a row per trace. *Records*: a row per record and a
  column per field, e.g. ``acc.z``; the traces panel then checks whole
  records, and a checked branch adds the records that arrive below it later.
* **Traces** (*Traces* layout) -- list them as a *Tree*, by their full
  *Paths*, or by their *Names* only.
* **Show empty traces** (*Traces* layout) -- also show traces without a value
  at the cursor time.

With the *Records* layout, the **Columns** section shows and hides the fields,
reorders them by dragging, and sets the number format of each, with the description, expected range and
labels the target sent under it. Hovering the header of a column shows the path,
type and description of its trace. Fields that arrive later are shown.
