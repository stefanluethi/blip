Blocks of the in-memory store
=============================

How the in-memory store of ``blip-kit`` holds the samples of its traces: in blocks
of a fixed size, so that the memory limit (:doc:`memory`) is used and no column of
samples is copied as it grows. The queries (:doc:`store-queries`) answer the same
before and after.

.. req:: Samples fill the memory limit
   :id: REQ_MEM_BLOCKS_FILL
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LONG_RUN
   :rationale: A store that holds a third of the limit as samples, for the
      room of the copy of a column that grows, wastes the memory the user gave it.

   With traces of floats and a limit of 64 MiB, the samples shall fill at least 80 %
   of the limit, also after the store dropped data to stay within the limit and took
   in more, with the memory that the dropped data freed at the front used again for
   the data that comes.

.. req:: No column is copied as it grows
   :id: REQ_MEM_BLOCKS_NOCOPY
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LONG_RUN
   :rationale: The copy of a column that grows takes memory twice for a moment, and
      time with it, at the rate of the data.

   The in-memory store shall hold the columns of the samples of a trace in blocks of a
   fixed size: it shall take a new block for new samples and free whole blocks at the
   front when it drops data, and shall not copy a column into a larger buffer as it
   grows. The memory that it counts against the limit shall be what it holds, whole
   blocks, with no copy peak (:need:`REQ_MEM_LIMIT`).

.. req:: The blocks change no answer
   :id: REQ_MEM_BLOCKS_SAME
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LONG_RUN, STK_CONFIDENCE
   :rationale: The change of the storage is not seen by the application: it asks
      the same queries.

   With blocks, the store shall answer every query (:doc:`store-queries`) with the
   answer it gave with columns of one buffer, including after a drop of the oldest
   data, and a sample that arrives out of order, as far back as it was taken before,
   shall go to its place in time as before.

.. req:: Summaries make long ranges cheap
   :id: REQ_MEM_BLOCKS_SUMMARIES
   :status: implemented
   :component: blip-kit
   :priority: medium
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The count, the smallest and the greatest of a trace of tens of
      millions of samples, shown while it runs, would otherwise cost a pass over all
      of them for each frame.

   The in-memory store shall keep a summary of each group of rows of a trace, with
   which the count, the gaps, and the smallest and greatest sample with their times
   of a long range (:need:`REQ_LIB_QUERY_SELECTORS`) are answered from the groups
   the range covers wholly, with the samples at its ends and the one group that
   holds each of the smallest and the greatest only, so that their cost grows with
   the number of groups and not with the number of samples. A late sample or a drop
   of data shall update the summaries it touches.

.. req:: Blocks and queries keep the speed
   :id: REQ_MEM_BLOCKS_SPEED
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Neither the queries nor the blocks must cost the user of blip
      anything (:need:`REQ_LIB_STORE_MEMORY`).

   The in-memory store shall not be more than 10 % slower than before the
   queries and the blocks: the rate at which it takes in samples, while recording
   and while not recording, and the time that the queries of the views take, such
   as the frame of a plot of tens of millions of samples. The one exception is
   the frame of a plot, which may take up to three times as long, while samples
   arrive and while they do not: the exact first, lowest, highest and last
   sample of two buckets per pixel cost reads that the plot of before, one
   bucket per pixel by rows, did not need, and the groups hold no time of their
   min and max, so the plot scans the group that holds one. A frame of a plot
   of tens of millions of samples stays within about 2 ms.

   The speed is measured by hand with ``kit/tests/baseline.rs`` (ignored), on
   one machine before and after.
