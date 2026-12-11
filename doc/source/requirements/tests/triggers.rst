Triggers
========

Tests of the requirements in :doc:`/requirements/system/triggers`. Their
locations are filled in by the developer.

.. test:: A trigger watches any store from a time on
   :id: TEST_LIB_TRIGGERS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_TRIGGERS

   ``kit/src/store/triggers`` unit test ``a_trigger_sees_only_what_arrives_after_its_start``
   and ``kit/tests/store.rs`` ``a_trigger_reads_another_store_from_its_start`` --
   a check before data arrives after the start time gives no hit, a later check
   gives the timestamp of the first hit, also when a sample of another path
   newer than it arrived in between (the unit test ``a_late_log_record_of_the_watched_path_matches``
   does the same for a log path); the same for a store opened from a recording. The second test feeds a store that only implements the ``Store``
   trait and checks that every window the trigger asks for starts at or after the
   start time.

.. test:: Crossing a level
   :id: TEST_LIB_TRIGGER_CROSS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_TRIGGER_CROSS

   ``kit/src/store/triggers`` unit test ``crossing_a_level`` -- table of traces and
   levels: rising and falling hit at the timestamp of the sample that is across;
   a sample that only reaches the level counts, one that stays on its side does
   not; a trace beyond the level at the start gives no hit until it has gone
   back and crossed again; the value before the start time seeds the first edge;
   an element of an array trace by its path; no sample after the start time
   gives none. ``a_slow_trace_crosses_from_a_number_the_store_dropped`` -- the only
   sample of a trace, before or at the start time, is dropped with the older data
   of a faster trace while the trigger waits: the next sample of the trace, across
   the level from it, hits.

.. test:: A trace equals a state
   :id: TEST_LIB_TRIGGER_EQUALS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_TRIGGER_EQUALS

   ``kit/src/store/triggers`` unit test ``a_trace_equals_a_state`` -- table: a float
   number, a bool as 0 and 1, a string value and the label of an integer as
   state; a trace that holds the state at the start time hits at the start time,
   one that takes it later hits at the first sample that does, one that never does
   gives none.

.. test:: A log record matches
   :id: TEST_LIB_TRIGGER_LOG
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_TRIGGER_LOG

   ``kit/src/store/triggers`` unit test ``a_log_record_matches`` -- table of records:
   a message that matches the expression hits at the first such record after the
   start time and a record before it does not; the restriction to one log path
   and to a level and above. Tests ``a_late_log_record_of_the_watched_path_matches``
   and ``a_late_record_of_another_log_path_matches_without_a_path``: a record that
   arrives late with an earlier time than the newest one of another log path hits.
   Test ``a_new_log_path_is_scanned_from_its_start_without_a_path``: with
   ``after_now``, a record of a log path that did not exist then hits at its time,
   though it is older than the newest record of another path.
   The refusal of an expression that is not valid is
   the type's (``regex::Regex::new``); the tests of ``wait`` in the MCP slice
   check that it is answered at once.