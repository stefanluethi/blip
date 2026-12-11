Writing Requirements
====================

Need types
----------

.. list-table::
   :header-rows: 1
   :widths: 15 15 70

   * - Directive
     - ID prefix
     - Use for
   * - ``stk``
     - ``STK_``
     - Stakeholder needs: *why* something is wanted, from a user's view.
   * - ``req``
     - ``REQ_``
     - System/software requirements: *what* the software shall do.
   * - ``arch``
     - ``ARCH_``
     - Architecture elements (components) that implement requirements.

IDs are mandatory and must match ``^(STK|REQ|ARCH)_[A-Z0-9_]+$``.

Where items go
--------------

Stakeholder needs are in :doc:`stakeholder` and architecture elements in
:doc:`architecture`. Requirements have one page per area in ``system/`` (and
``documentation/`` for the documentation). A new area gets a page in
``system/``, listed in its ``index.rst``. Keep a page to a few hundred lines;
split one that grows past that by topic.

Options and links
-----------------

``:status:``
   One of ``draft``, ``approved``, ``implemented``, ``verified``,
   ``rejected``.
``:component:``
   Affected component(s): ``blip``, ``blip-kit``, ``blip-mcp``, ``proto`` (``blip-proto``), ``outpost``, ``sonde``,
   ``doc`` (the user documentation).
``:priority:``
   ``high``, ``medium`` or ``low``.
``:rationale:``
   Optional justification.
``:satisfies:``
   ``req`` |rarr| ``stk``, ``arch`` |rarr| ``req``.
``:implements:``
   Reserved for linking code-level items to ``arch`` elements.

.. |rarr| unicode:: U+2192

Tests
-----

A test is not a need. It names the requirements it verifies in a ``verifies``
comment with one or more IDs, comma separated; more than fit in 100 columns
go on a second ``verifies`` line. ``doc/trace.py`` collects the comments from
the code, lists the tests in the box of each requirement and fails the build
when an ``implemented`` or ``verified`` requirement has none. A comment that
names an ID that is not a requirement fails the build too. A requirement
that cannot be tested by a program says in its text how it is checked (by
review, by hand, by eye in the screenshots).

The comment names the nearest definition above it in the same file (``fn``,
``def`` or ``TEST_CASE``), so it goes inside the test:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Where
     - Form
   * - Rust ``#[test] fn``
     - ``// verifies REQ_A, REQ_B`` as the first line inside the ``{``
   * - pytest ``def test_x``
     - ``# verifies REQ_A`` as the first line of the body, before the docstring
   * - Catch2 ``TEST_CASE``
     - ``// verifies REQ_A`` as the first line inside the ``{``; a ``SECTION``
       about another requirement gets its own line inside it
   * - a row of a table-driven test
     - ``// verifies REQ_C`` at the end of the row or on the line above it,
       inside the test function
   * - ``check.sh``, ``doc/Makefile``, a workflow
     - ``# verifies REQ_A`` on the line above the command or step

Example
-------

.. code-block:: rst

   .. req:: Export plot data
      :id: REQ_VIS_EXPORT
      :status: draft
      :component: blip
      :priority: low
      :satisfies: STK_LIVE_OBSERVE

      blip shall export the visible plot data as CSV.

The configuration lives in ``doc/source/conf.py`` (``needs_types``,
``needs_extra_links`` …). Every build also writes ``needs.json`` to the build
directory for use by external tools.
