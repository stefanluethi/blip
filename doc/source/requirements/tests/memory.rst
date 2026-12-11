Memory limit
============

Tests of the requirements in :doc:`/requirements/system/memory`.

.. test:: The store stays within its limit and drops in steps
   :id: TEST_MEM_LIMIT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_LIMIT, REQ_MEM_STEP

   ``kit/src/store/tests.rs`` unit tests. ``a_new_store_has_the_default_limit``: a new
   in-memory store has a limit of 2\ :sup:`32` bytes (4 GB) natively and 2\ :sup:`31`
   (2 GB) on wasm32; the wasm32 value is checked by the wasm32 build and the review
   only, the test runs natively. ``a_store_stays_within_its_limit_and_drops_in_steps``:
   with a limit of 4 194 304 bytes it takes a million ticks of floats, records,
   integers in blocks of 100, texts and log records (about 60 MB), and checks after
   each message that the count of the heap is at or below the limit, that after each
   message that dropped data the heap once the next rows took their blocks, with the
   texts and logs taken since (the store's committed count), is at most 90 % of the
   limit, and
   that the data was dropped at least twice and at most once for each tenth of the
   limit of new data.
   ``a_store_full_of_logs_gets_under_the_step``: 100 000 log records at one path
   with a limit of 1 MiB keep the count at or below the limit, and after each drop at
   or below 90 %. ``a_copy_that_no_cut_lowers_keeps_a_window``: with a limit of 5 MiB,
   60 000 records of two fields, the second null, and then one that gives the second
   its first value (a column of all rows at once, taken before the store can check)
   keep the count at or below the limit and more than a thousand rows of the first
   field.
   ``a_log_buffer_that_moves_counts_the_old_and_the_new_one``: 40 000 log records at one
   path with a limit of 3 MiB keep the count at or below the limit while the entries
   move to a larger buffer, and drop data. No column of samples is copied as it
   grows (:need:`TEST_MEM_BLOCKS_NOCOPY`), so no count of a copy is checked.

.. test:: The oldest data goes by time from every trace and log, the rest stays
   :id: TEST_MEM_WINDOW
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_WINDOW, REQ_MEM_KEPT

   ``kit/src/store/tests.rs`` unit test
   ``the_oldest_data_goes_by_time_from_every_trace_and_log``: with a limit of 1 MiB it
   takes 200 000 ticks of a fast trace, a slow one, texts, a record, a trace that
   stops early and a log path, after a Hello with the boot clock, metadata, a
   declared trace and an action with a readback. For each trace and the log it checks
   that what is kept is exactly what was sent at or after the time dropped to, the
   same for all, and that the newest is kept; that the slow trace holds fewer than the
   200 it got; that the trace that stopped is listed with no sample; and that the
   units, the declared trace, the action, the time base, the readback and its count
   of samples are as sent.

.. test:: Views, caches, triggers and the cursor are correct after a drop
   :id: TEST_MEM_CONSISTENT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_CONSISTENT

   unit tests. ``kit/src/store/tests.rs``
   ``ranges_count_the_kept_samples_only``: after a drop the value range of a trace is
   that of the samples kept, the samples version changed, the paths version and the
   origin did not. ``ever_new_texts_stay_within_the_limit``: 200 000 samples of ever
   new texts keep the count at or below a limit of 256 KiB, and the texts held are at
   most the rows kept. ``kit/src/widgets/view/log_table/tests.rs``
   ``entries_gone_from_the_store_leave_the_table``: after the store dropped all but the
   newest entries the table shows the entries that remain.
   ``kit/src/widgets/time/tests.rs`` ``a_drop_keeps_the_times_and_the_origin``: the
   range, the cursor and the origin of the time range are the same after a drop.
   ``kit/src/store/triggers/tests.rs`` ``a_trigger_goes_on_after_a_drop``: a trigger
   that scanned values goes on after a drop and reports the crossing that arrives
   after it.

.. test:: A late sample before the window is dropped
   :id: TEST_MEM_LATE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_LATE

   ``kit/src/store/tests.rs`` unit test
   ``a_sample_older_than_the_window_is_dropped_silently``: after a drop, a sample and
   a timestamped log record older than the time dropped to leave the count of
   samples, the first time, the log paths and the memory in use as they were and
   raise no notice; a sample and a record newer are kept.
   ``a_late_text_after_a_trim_is_dropped``: a text sample whose room for its text drops
   the data past its time is dropped and leaves no sample at the path.

.. test:: The limit and the memory in use are read and set
   :id: TEST_MEM_API
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_API, REQ_MEM_REPORT

   unit tests. ``kit/src/store/tests.rs``
   ``the_limit_is_set_read_and_lowered``: 100 000 samples fit the default limit and
   drop nothing; a lower limit drops at once so that the memory in use is below it and
   the newest sample is kept; ``Store::memory`` of the in-memory store gives the memory
   in use, the limit and the time dropped to; clearing resets the memory in use and the
   time dropped to and keeps the limit, as does ``Ingest::reset``.
   ``kit/tests/store.rs`` ``a_store_that_does_not_count_its_memory_reports_none``: a
   store that does not implement ``Store::memory`` gives ``None``; its view tests in
   that file run unchanged.

.. test:: The recording holds what the store dropped
   :id: TEST_MEM_RECORDING
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_RECORDING

   ``kit/src/store/session/tests.rs`` unit test
   ``the_recording_holds_what_the_store_dropped``: a session that records from the
   start takes 50 000 samples with a limit of 256 KiB, which drops data and keeps the
   memory in use at or below it, and the recording is unsaved; the file read back into
   a store without a limit holds all 50 000 samples.

.. test:: The limit costs the rate nothing
   :id: TEST_MEM_SPEED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_SPEED

   :need:`TEST_LIB_STORE_MEMORY` says how it is run: ``kit/tests/baseline.rs``
   (``ingest_rate``, ``ingest_typed``, ``ingest_unrecorded``, ``ingest_blocks`` and
   ``plot_frame_time``), run by hand on one machine before and after the limit with a
   limit far above the data; the numbers of both runs are in
   ``.claude/specs/memory-limit-log.md``, not here; each after shall be within 10 % of
   its value before. ``ingest_trimming`` takes in 2 000 000 frames and 2 000 000
   floats in blocks with a limit of 8 MiB, which drops data throughout, and without a
   limit, and prints both rates and their ratio, which shall be within 10 %; it
   asserts nothing.

.. test:: A recording larger than the limit opens with its end
   :id: TEST_MEM_OPEN_NEWEST
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_MEM_OPEN_NEWEST

   ``blip/src/app/tests.rs``
   ``a_recording_larger_than_the_limit_opens_with_its_end_and_warns_once``: opens a
   recording of 200 000 samples with a limit of 256 KiB through the opening of the
   application, and checks that the store holds the newest part (its last sample is
   the last of the file, its first is not the first), that the recorder holds all
   200 000 messages and writes the file byte for byte, and that the popup of the
   gauge shows "Kept since". Opens a recording of 1000 samples and checks that
   nothing was dropped.

.. test:: Opening such a recording shows a warning once
   :id: TEST_MEM_OPEN_NOTICE
   :status: implemented
   :component: blip
   :verifies: REQ_MEM_OPEN_NOTICE

   ``blip/src/app/tests.rs``
   ``a_recording_larger_than_the_limit_opens_with_its_end_and_warns_once``: opens a
   recording larger than the limit and checks that one warning notice has the text "Only the newest part fits the memory limit:
   shown from 12:03:04." with the oldest time kept of the store, that it is still one
   after a few frames, and that opening a recording that fits shows none.

.. test:: blip-mcp holds its data within the default limit
   :id: TEST_MEM_MCP
   :status: implemented
   :component: blip-mcp
   :verifies: REQ_MEM_MCP

   ``kit/src/mcp/tests.rs`` ``record_and_open_recording``: after
   ``open_recording`` the store of the session and that of ``Session::default()``, which
   ``blip-mcp`` starts with, have ``MemoryStore::DEFAULT_MEMORY_LIMIT``.
   ``mcp/tests/stdio.rs`` ``help_names_no_memory_limit``: ``blip-mcp --help`` prints
   its usage and names neither memory nor a limit.

.. test:: The memory limit is saved with the state
   :id: TEST_MEM_SETTING
   :status: implemented
   :component: blip
   :verifies: REQ_MEM_SETTING

   ``blip/src/app/tests.rs``
   ``the_memory_limit_is_saved_with_the_state_and_not_in_presets``: a new app and its store have the limit 4 GiB natively
   and 2 GiB on wasm32 (the default of the store); saving and loading the state of the app keeps a
   changed limit; a state saved without the
   setting loads with that default; the presets and the file of presets do not hold the
   limit and switching a preset does not change it; the limit changed in the
   running app is the limit of the store of its session at once.

.. test:: The sizes of the limit and what a lower one does
   :id: TEST_MEM_SIZES
   :status: implemented
   :component: blip
   :verifies: REQ_MEM_SIZES

   ``blip/src/app/tests.rs`` ``a_lower_limit_drops_at_once_without_asking``: the sizes given to the gauge are 1, 2, 4, 8 and 16 GB
   for a native build; the list of the WebAssembly build (1, 2 and 4 GB) is checked by
   its build and by review only. Setting a lower limit than the data in the store
   needs drops data at once, with no question asked.

.. test:: The gauge shows the memory and what was dropped
   :id: TEST_MEM_GAUGE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED

   ``kit/src/widgets/memory/tests.rs`` ``the_amounts_are_in_the_unit_of_the_limit``,
   ``a_drop_adds_the_time_kept_since`` and ``the_gauge_shows_the_count_of_the_store``
   in a harness: the chip text and the popup
   text for 0.6 of 2 GB, 1.9 of 2 GB, 0 of 2 GB, 312 of 512 MB and 0.6 of 1.5 GB;
   the text of the gauge on a ``MemoryStore`` with 1000 samples is the one for
   the store's own count (``memory_used``); no "Kept since" without a drop, and
   with one "Kept since" and the oldest time kept as ``H:MM:SS``; the hover text
   without and with the drop, the time with milliseconds; the fills of the bar are
   the same in both. ``kit/tests/store.rs``: a store that tells no memory gives no
   gauge and no size.

.. test:: The look of the gauge
   :id: TEST_MEM_GAUGE_LOOK
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_GAUGE_LOOK

   ``kit/src/widgets/memory/tests.rs`` ``the_chip_looks_as_the_other_chips``,
   ``a_narrow_chip_shows_the_bar_only`` and
   ``the_parts_read_left_to_right_in_a_bar_that_lays_out_right_to_left``: the chip is
   24 high; its parts, the bar, the amount and the time kept since, follow left to
   right in a bar that lays out right to left; the bar is 40 by 4 and
   56 wide where the text is left out; the text is monospace at size 12; the fills
   (``control``, ``hover`` under the pointer, ``selected`` while the popup is open),
   in both themes, and no shape in the warning colour. By review of the screenshots of
   ``doc/shots.sh``: the chip empty, in use and dropping, in both themes.

.. test:: The popup of the gauge
   :id: TEST_MEM_GAUGE_POPUP
   :status: implemented
   :component: blip-kit, blip
   :verifies: REQ_MEM_GAUGE_POPUP

   ``kit/src/widgets/memory/tests.rs`` ``the_popup_chooses_a_size``: a click opens the popup 300 wide below the
   chip, its right edge at the chip's; its rows and hint before and after a drop; the
   sizes that the test gives are the ones shown and the current one is chosen;
   a click on a size is what the widget gives back to the application.

.. test:: blip shows the gauge in the status area
   :id: TEST_MEM_CHIP
   :status: implemented
   :component: blip
   :verifies: REQ_MEM_CHIP

   ``blip/src/app/tests.rs`` ``the_gauge_sits_left_of_the_connections_chip``: the menu bar of a new app shows "0.0 / 4 GB" (the
   default limit, "0.0 / 2 GB" on wasm32); the gauge is left of the connections chip
   (a gap of ``GAP_MEDIUM``, the same centre height) with no data and with data
   recorded while connected, and a size chosen in its popup changes the setting and
   the limit of the store.
