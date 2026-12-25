Store queries
=============

How a store answers what the views, the triggers and the MCP tools read from it,
as a time-series database does: by a read for a path and a range of time, with a
small answer that the reader owns, or with a pass over the numbers of the range.
A store has five reads, and the readers compute the other aggregates from them.
These are the requirements of the developer of an application on ``blip-kit``,
who reads a store, and of the one who writes a store of an application; the
arguments of the MCP tool are in :doc:`mcp-tools`, the blocks of the in-memory
store in :doc:`memory-blocks`.

The reads
---------

.. req:: A store answers every read with five reads
   :id: REQ_LIB_QUERY_ONE
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA
   :rationale: A store of an application, for InfluxDB or for its own files, shall
      be five reads of work and not the aggregates of every view and every tool.

   An application's store shall need to implement five reads of samples, besides
   describing the traces it holds (:need:`REQ_LIB_STORE`), to have the views, the
   triggers and the MCP tools of ``blip-kit`` work on it: the value at a time
   (:need:`REQ_LIB_QUERY_AT`), the runs of a value (:need:`REQ_LIB_QUERY_RUNS`), a
   bounded range of raw samples (:need:`REQ_LIB_QUERY_RAW`), the buckets of a range
   (:need:`REQ_LIB_QUERY_BUCKETS`) and a pass over the numbers of a range
   (:need:`REQ_LIB_QUERY_SCAN`). A read shall name a path and, but for the value at
   a time, a range of time. A store shall need to compute no other aggregate: the
   mean, the quantiles, the histogram, the join of two paths and the search for a
   match are computed by ``blip-kit`` from the five reads
   (:need:`REQ_LIB_QUERY_AGGREGATES`). A read shall say, for a path the store does
   not hold, that it holds none. A reader shall be able to read a store that the
   application knows only as a ``Store``.

.. req:: An answer is small and owned
   :id: REQ_LIB_QUERY_OWNED
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LONG_RUN
   :rationale: A reader that borrows a column of the store ties the store to one
      layout and cannot work with a store that is not in memory.

   The answer to a read of buckets, of the value at a time, of runs and of raw
   samples shall be a value that the reader owns, and its size shall follow what
   the read asked for (the buckets, the limit), not the samples in its range. The
   pass over the numbers of a range shall lend them to the reader, part by part, for
   the time of the call only. No reader shall be able to borrow a column of the
   samples of a store, or to keep what a pass lent.

.. req:: A wrong answer of a store does not fail a view
   :id: REQ_LIB_QUERY_CHECKED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_CONFIDENCE
   :rationale: A store of an application is code of the application; a view must
      not fail on its mistake. The types of the reads leave only the mistakes of
      length and of order.

   A view, a trigger and an MCP tool shall not fail on a wrong answer of an
   application's store: no panic, and blip and ``blip-mcp`` go on. They shall
   show what fits. The wrong answers that the types of the reads leave are those
   with lists of lengths that do not match (the lists of buckets that are not as
   long as their starts times their lanes, the times and the values of a part of a
   pass or of raw samples that are not as many) and those with times that are not
   in order (starts of buckets, times of runs, of raw samples and of a pass that go
   back). Of such an answer a reader shall take what fits: of buckets those for
   which each list has an entry, of times and values the pairs that both have, and
   of times that are not in order those that follow the one before, and shall leave
   the rest out, as it leaves out an answer for a path not held when nothing fits.

.. req:: A store honours the range and the limits
   :id: REQ_LIB_QUERY_RANGE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA
   :rationale: The reader relies on the size of an answer, so a store of an
      application must keep to it.

   A store shall answer a read with the samples of its range only, both ends of the
   range included, and in the order of time, and shall answer no more than a limit
   of the read, such as the runs or the raw samples it allows. An answer that
   stopped at a limit shall say from where to go on, and the store shall tell
   whether more data is pending (:need:`REQ_LIB_STORE`).

.. req:: A pass over the numbers of a range
   :id: REQ_LIB_QUERY_SCAN
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE, STK_AGENT
   :rationale: Every aggregate that is no more than a pass over the samples is
      computed by the reader from this one read, so that a store of an application
      does not write it again.

   A store shall hand over the numbers of a trace, or of one element of an array
   trace, in a range, in the order of time, as times with their values, in as
   many parts as it likes and without a copy of the range as a whole. A null shall
   be handed over as a value that is not a number. The store shall say that it
   holds no numbers for a path that it does not hold and for a trace of texts or of
   another kind that has no numbers.

Buckets
-------

.. req:: Buckets by step or by count
   :id: REQ_LIB_QUERY_BUCKETS
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE, STK_AGENT
   :rationale: A view with a width of a few hundred pixels, and an agent with a
      small context, need the shape of millions of samples and not the samples.

   A store shall be able to cut a range into buckets of a fixed step of time (with
   an offset), or into a given number of buckets of equal length, or to take the
   whole range as one bucket, and to answer every bucket of the cut, also one with no
   samples, with the time it starts at and what :need:`REQ_LIB_QUERY_SELECTORS` says.
   An array trace shall be answered for every element in the one answer. A bucket
   with no samples shall hold no value. The buckets of a trace of texts shall hold
   their count.

.. req:: Selectors give the sample and its time
   :id: REQ_LIB_QUERY_SELECTORS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: A plot draws the extremes of a bucket where they are, not where the
      bucket starts.

   Each bucket shall give the first, the last, the smallest and the greatest
   sample, each with the time of the sample itself, the count of its samples with
   a finite value and the count of those without one (null, infinite), which a plot
   draws as a gap. Values are compared as floats, also integers beyond 2^53.

What ``blip-kit`` computes from the reads
-----------------------------------------

.. req:: Aggregates, by count or by time
   :id: REQ_LIB_QUERY_AGGREGATES
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: The stats of a plot weigh by time and a time-series database by
      count; both are asked for. The store computes none of them.

   ``blip-kit`` shall be able to aggregate a range, and each bucket of it, to its
   mean, root mean square and standard deviation, each weighted by count (every
   sample once) or by time (a value holds until the next sample, and the newest
   sample holds no time), as the stats of a plot are
   (:need:`REQ_VIS_PLOT_STATS`), from the five reads of any store
   (:need:`REQ_LIB_QUERY_ONE`) and with the same results as before.

.. req:: Quantiles are exact
   :id: REQ_LIB_QUERY_QUANTILES
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE

   ``blip-kit`` shall be able to give any quantile of a range and of each bucket,
   such as the median, from the numbers that a store hands over
   (:need:`REQ_LIB_QUERY_SCAN`). The quantile q shall be exact: the linear
   interpolation between the order statistics of the finite values of the bucket
   (type 7, the default of numpy), so that the quantiles 0 and 1 are the minimum
   and the maximum.

.. req:: Histograms of given bins
   :id: REQ_LIB_QUERY_HISTOGRAM
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE

   ``blip-kit`` shall be able to count the samples of a range in given bins, and the
   samples below and above them.

.. req:: Filling empty buckets
   :id: REQ_LIB_QUERY_FILL
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: A heatmap of a trace that changes seldom needs every column to hold
      the value that holds, and a plot needs to see a gap.

   A reader of buckets shall be able to say what an empty bucket gets: nothing, so
   that it is left out; a null, so that it is kept without a value; or the previous
   value, that of the last sample before the bucket. With no choice, nothing.

.. req:: What a box plot and the stats need
   :id: REQ_LIB_QUERY_BOXES
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: The views leave no pass of their own over the samples
      (:need:`REQ_LIB_QUERY_READERS`), so what the box plot and the stats need
      from them comes from the reads of the store.

   ``blip-kit`` shall be able to give, for a range, the smallest value above a
   bound, the greatest below a bound, and the values outside a band as distinct
   values at a resolution (values closer than it merge), so that a box plot draws
   the whiskers and its outliers from it. Of a range it shall also be able to give
   the cycles of a trace across a level, so that frequency, period and duty of the
   stats of a plot (:need:`REQ_VIS_PLOT_STATS`) are read from the store.

.. req:: Join of two paths on time
   :id: REQ_LIB_QUERY_JOIN
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE

   ``blip-kit`` shall be able to join two paths on time over a range and give the
   pairs of their values, at most a number given: of more pairs, every second,
   third, ... one as needed, and always the newest (as :need:`REQ_VIS_XY_THIN`).

.. req:: The first match of a condition
   :id: REQ_LIB_QUERY_FIND
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_AGENT
   :rationale: A trigger waits for a condition without reading the samples again
      and again, and any store should answer it.

   ``blip-kit`` shall be able to find the time of the first sample at or after a
   time that matches a condition of a trace: that it crosses a level rising or
   falling (:need:`REQ_LIB_TRIGGER_CROSS`) or equals a state
   (:need:`REQ_LIB_TRIGGER_EQUALS`). The answer shall be none when nothing matches.
   The triggers shall read their hits with it, so that a store needs no search of
   its own.

.. req:: The aggregates are not API
   :id: REQ_LIB_QUERY_PRIVATE
   :status: implemented
   :component: blip-kit
   :priority: medium
   :satisfies: STK_OWN_DATA
   :rationale: Public, the code of the aggregates could not change without breaking
      an application; a view of an application computes what it needs from the
      five reads.

   ``blip-kit`` shall not offer the code that computes the aggregates of
   :need:`REQ_LIB_QUERY_AGGREGATES` to :need:`REQ_LIB_QUERY_FIND` as public API.

   That the API documentation lists none of it is checked by review of the public
   modules of ``kit/src/lib.rs`` and of the store.

The other reads
---------------

.. req:: The value at a time
   :id: REQ_LIB_QUERY_AT
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE, STK_AGENT
   :rationale: The cursor, the tooltips, the table, the actions and the tool
      ``read_trace`` with ``at`` ask for the value at a time of a trace of any
      kind.

   A store shall be able to give the sample at a time: the last at or before it,
   the first at or after it, or the closest, with its time, and the value as
   it is (a number, a text, an array), so that the reader formats it as it formats
   any value of the trace. The answer shall be none while the trace has no such
   sample.

.. req:: Runs of a value
   :id: REQ_LIB_QUERY_RUNS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE, STK_AGENT

   A store shall be able to give the runs of a trace over a range: the start and
   end of each time that the value stays the same, with the value. Neighbouring
   runs shorter than a width given shall merge into one run without a value, a
   single short run keeping its value. A limit shall cap the runs, with the time to
   go on from, where the next runs start without repeating one.

.. req:: A bounded range of raw samples
   :id: REQ_LIB_QUERY_RAW
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_AGENT
   :rationale: An agent reads the exact samples when they are few, and a store that
      answers no other kind can still be asked for them.

   A store shall be able to give the samples of a range as they are, with their
   times, at most a limit, and say from which time to go on when there are more.

The readers
-----------

.. req:: Every reader reads through the reads of the store
   :id: REQ_LIB_QUERY_READERS
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: One way to read means one place to make fast, and a store that is not
      in memory serves every view.

   The plot, the states, the table, the cursor, the heatmap, the stats, the
   distribution and box plots, the XY plot, the triggers and the tools of the
   MCP server that read traces shall read samples only through the five reads of
   the ``Store`` (:need:`REQ_LIB_QUERY_ONE`), and compute the aggregates they need
   from them with the code that the views share
   (:need:`REQ_LIB_QUERY_AGGREGATES`), so that a view of an application, written on
   the same reads, gets what they get, and the tests of the views can use a store
   that is not the in-memory one.

.. req:: The views look the same
   :id: REQ_LIB_QUERY_VIEWS_SAME
   :status: implemented
   :component: blip, blip-kit
   :priority: high
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The change is a restructuring: the user of blip shall not notice it.

   blip shall draw each view as before the queries: the plot, the states, the
   table, the heatmap, the stats, the XY plot and the histogram, and also the box
   plots and the distributions.
