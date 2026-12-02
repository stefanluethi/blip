Triggers
========

Conditions in the data that an application can wait for, in ``blip-kit`` with
or without the ``mcp`` feature. The MCP server uses them for its ``wait`` tool
(:need:`REQ_LIB_MCP_WAIT`); no view of blip sets or shows them.

.. req:: Watching a store for a condition
   :id: REQ_LIB_TRIGGERS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT, STK_OWN_DATA
   :rationale: An agent or a script waits for something to happen in the data
      instead of reading it again and again. Whatever the application is, it
      holds the time it is willing to wait.

   ``blip-kit`` shall let an application watch a store for a condition from a
   time on, and ask whenever it likes whether the condition has held since and
   at which timestamp it first did. The watch shall read only what the store
   holds after that time, through the ``Store`` trait, so that it works for any
   store and for an opened recording, and shall be usable with and without the
   ``mcp`` feature. It shall keep no clock and no timeout: the application that
   waits holds them. It shall add nothing to what a store does when data
   arrives, so that the intake of the in-memory store stays as fast as
   :need:`REQ_LIB_STORE_MEMORY` says.

.. req:: Trigger: a trace crosses a level
   :id: REQ_LIB_TRIGGER_CROSS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   A condition shall be that a numeric trace, or one element of an array trace,
   crosses a level rising or falling. Rising shall be a pass from below the
   level to the level or above it, falling from above the level to the level or
   below it. The value the trace had at the start time shall count as the one
   before the first sample after it, so a trace that already is beyond the level
   at the start does not hit until it has gone back and crossed again. The hit
   shall be the timestamp of the sample that is across.

.. req:: Trigger: a trace equals a state
   :id: REQ_LIB_TRIGGER_EQUALS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   A condition shall be that a trace equals a state: a number (a bool being 0
   or 1), or a text that is a string value of the trace or the label of one of
   its numbers (:need:`REQ_META_LABELS`). When the trace already holds the state
   at the start time, the condition shall hit at once, at the start time; else
   at the first sample that takes the state.

.. req:: Trigger: a log record matches
   :id: REQ_LIB_TRIGGER_LOG
   :status: implemented
   :component: blip-kit
   :satisfies: STK_AGENT

   A condition shall be that a log record after the start time has a message
   that matches a regular expression, of the syntax of the filter of the log
   table, optionally only of one log path and optionally only at or above a
   level (:need:`REQ_PROTO_LEVELS`). An expression that is not valid shall be
   refused when the condition is made, not on each check. The hit shall be the
   timestamp of the first matching record.
