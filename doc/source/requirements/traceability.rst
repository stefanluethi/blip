Traceability
============

All requirements
----------------

.. needtable::
   :types: req
   :columns: id, title, status, component, satisfies, satisfies_back as "Satisfied by"
   :style: table
   :sort: id

Implemented requirements without test
-------------------------------------

.. needtable::
   :types: req
   :filter: not tests and status in ("implemented", "verified")
   :columns: id, title, status, component
   :style: table

Requirements not linked to a stakeholder need
---------------------------------------------

.. needtable::
   :types: req
   :filter: len(satisfies) == 0
   :columns: id, title, status
   :style: table

Status overview
---------------

.. needpie:: Requirements by status
   :labels: draft, approved, implemented, verified
   :style: transparent

   type == "req" and status == "draft"
   type == "req" and status == "approved"
   type == "req" and status == "implemented"
   type == "req" and status == "verified"

Trace graph
-----------

.. needflow::
   :types: stk, req
   :show_link_names:

.. include:: verification.txt
