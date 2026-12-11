Blocks of the in-memory store
=============================

Tests of the requirements in :doc:`/requirements/system/memory-blocks`.

.. test:: Samples fill the limit
   :id: TEST_MEM_BLOCKS_FILL
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_BLOCKS_FILL

   ``kit/src/store/tests.rs`` unit test
   ``float_samples_fill_the_limit_after_each_drop``: with a limit of 64 MiB, a long
   trace of floats takes a sample each millisecond and 100 short ones one every
   400 ms between them, until the store has dropped data three times. Right after
   each drop, the lowest point until the next one, the bytes of the samples (a
   timestamp and a float, 16 bytes, for each sample the store's traces hold, not the
   store's count) are at least 80 % of the limit.

.. test:: No column is copied as it grows
   :id: TEST_MEM_BLOCKS_NOCOPY
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_BLOCKS_NOCOPY

   ``kit/src/store/tests.rs`` unit test
   ``a_column_grows_by_whole_blocks_and_frees_them_at_the_front``, with a test-only
   record of the blocks of its thread (``kit/src/store/blocks.rs``): with a limit of
   8 MiB, a trace of floats takes 2 million samples. The count of the heap is at or
   below the limit after each sample; the blocks allocated are exactly one per 512
   rows for the timestamps and the values and one per 128 groups of 256 rows each for
   the summaries of the groups, so nothing else is allocated and no rows are copied into a larger buffer;
   the largest block, measured after each row went in, is 4 096 bytes; the store
   dropped data, and the blocks allocated and not freed fit the limit. That the
   allocator takes the freed blocks again for new rows is not observable without an
   allocator hook (``unsafe`` is denied) and is not checked.

.. test:: The blocks change no answer
   :id: TEST_MEM_BLOCKS_SAME
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_BLOCKS_SAME

   ``kit/src/store/query/engine`` unit test
   ``blocks_answer_as_a_plain_model_after_drops_and_late_samples``: traces of
   floats with nulls, integers beyond 2^53, texts with nulls and arrays of three
   elements are written to a recording with a late sample that moves across blocks,
   read back into a store, then cut by a drop that leaves part of the first block,
   given a late sample into that block and 600 more samples. For each trace the raw
   samples of the whole range equal a plain model's, and the samples at or before and
   at or after every 97th time are the model's; for the floats and for the arrays
   (all elements) the count, gap, first, last, min and max of seven buckets equal a
   plain pass over the model. ``kit/src/store/blocks`` unit tests: rows of one, three
   and 600 lanes stay as in a plain vector through drops and late rows into the
   first block, across a boundary and within the last; the time searches (lower and
   upper bound, gallop, closest) after a drop, also of all rows, equal a search of a
   plain vector. The other kinds of query (runs, join, find) run on the blocks in
   their own tests of :doc:`store-queries`, not against this model.

.. test:: Summaries answer long ranges from the groups
   :id: TEST_MEM_BLOCKS_SUMMARIES
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_BLOCKS_SUMMARIES

   ``kit/src/store/query/engine`` unit test
   ``buckets_hold_what_a_plain_pass_over_the_samples_gives``: a float trace of 3 000
   samples with nulls, an infinite value and a spike, an array of two elements with
   nulls, and a staircase of 10 000 floats with plateaus that fill whole groups,
   steps inside groups, nulls and an infinite value; all are cut by a drop in the
   middle of a group of 256 rows, the staircase after a whole group. The float trace
   also has a late sample in the middle of a group and one at the first row of a
   group. Over the whole range, a range of whole groups that ends with the last of
   them, ranges whose buckets start and end in the middle of groups, and steps, the
   count, the gaps and the first, last, smallest and greatest sample with their times
   equal a plain pass over the samples exactly.

.. test:: Blocks and queries keep the speed
   :id: TEST_MEM_BLOCKS_SPEED
   :status: implemented
   :component: blip-kit
   :verifies: REQ_MEM_BLOCKS_SPEED

   ``kit/tests/baseline.rs`` as in :need:`TEST_LIB_STORE_MEMORY`, run by
   hand on one machine at the commit before the queries (``a0d99b3``), after the
   queries with the storage as it is (``090b86d``), and after the blocks: ``ingest_rate``,
   ``ingest_unrecorded``, ``ingest_blocks``, ``ingest_typed``, ``ingest_trimming``
   and ``plot_frame_time``, and the frame time of the other views of tens of millions
   of samples that the baseline gets for the change. Each after shall be within 10 %
   of its value before, the plot, static and while samples arrive, within three times. The numbers, before / after the queries / after the blocks
   (samples per second, ms a frame):

   - ``ingest_rate`` 1.77 / 1.80 / 1.88 M, ``ingest_unrecorded`` 6.96 / 6.75 /
     6.67 M, ``ingest_typed`` 2.25 / 2.23 / 2.34 M;
   - ``ingest_blocks`` floats 4.98 / 4.99 / 5.52 M, records 1.48 / 1.47 / 1.40 M;
   - ``ingest_trimming`` ratio of 8 MiB to unlimited, frames 1.02 / 1.02 / 1.00,
     floats 1.04 / 1.05 / 1.04;
   - ``plot_frame_time`` (10 million, static) 0.692 / 0.711 / 1.828 ms;
   - plot while samples arrive, 1 and 10 million: 0.718 / 1.528 / 1.171 ms and
     0.800 / 0.929 / 1.973 ms;
   - plot with all stats, 1 and 10 million: 10.06 / 8.34 / 11.01 ms and 94.4 /
     66.1 / 101.9 ms;
   - distribution bars and boxes, 10 million: 75.3 / 74.2 / 76.2 ms and 210.8 /
     413.4 / 341.2 ms.

   The plot, stats, bars and boxes after the blocks are measured with the plain fold, the
   exact quantiles and without the sums of the groups, in one session on one machine with
   the commit before the queries (``480f704``), which took there: plot 0.725 ms static,
   0.778 and 0.862 ms while samples arrive, stats 10.63 and 95.98 ms, bars 74.1 ms, boxes
   340.1 ms. The stats, bars and boxes are within 10 % of their value before; the plot
   takes 2.52, 1.51 and 2.29 times as long (1.828, 1.171 and 1.973 ms),
   all within three times and 2 ms.
