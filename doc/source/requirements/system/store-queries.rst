Store queries
=============

How a store answers what the views, the triggers and the MCP tools read from it,
as a time-series database does: by a query for a path and a range of time, with
a small answer that the reader owns. These are the requirements of the
developer of an application on ``blip-kit``, who writes queries, and of the one
who writes a store of an application; the arguments of the MCP tool are in
:doc:`mcp-tools`, the blocks of the in-memory store in :doc:`memory-blocks`.

The query
---------

.. req:: A store answers every read with one query
   :id: REQ_LIB_QUERY_ONE
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA
   :rationale: A store of an application, for InfluxDB or for its own files, shall
      be one method of work and not one for each way a view reads.

   A store shall answer every read of samples with one query method. The
   developer of an application with a store of its own shall need to write that
   one method, besides describing the traces it holds (:need:`REQ_LIB_STORE`), to
   have the views, the triggers and the MCP tools of ``blip-kit`` work on it. A
   query shall name a path, a range of time and what is selected from it, of six
   kinds of selection: buckets (:need:`REQ_LIB_QUERY_BUCKETS`), the value at a time
   (:need:`REQ_LIB_QUERY_AT`), runs (:need:`REQ_LIB_QUERY_RUNS`), the join of two
   paths (:need:`REQ_LIB_QUERY_JOIN`), the first match of a condition
   (:need:`REQ_LIB_QUERY_FIND`) and a bounded range of raw samples
   (:need:`REQ_LIB_QUERY_RAW`). The answer shall be none for a path the store does not
   hold.

.. req:: An answer is small and owned
   :id: REQ_LIB_QUERY_OWNED
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LONG_RUN
   :rationale: A reader that borrows a column of the store ties the store to one
      layout and cannot work with a store that is not in memory.

   The answer to a query shall be a value that the reader owns, and its size shall
   follow what the query asked for (the buckets, the limit), not the samples in
   its range. No reader shall be able to borrow a column of the samples of a store.

.. req:: A query is written as a chain
   :id: REQ_LIB_QUERY_BUILDER
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA
   :rationale: Readers and agents think of a query as a time-series query: from a
      path, over a range, what to select.

   The developer of an application on ``blip-kit`` shall be able to write a query
   as a chain that reads as one of a time-series database: from a path, over a
   range of time, to what is selected, such as buckets of a step with their
   aggregates and then how to fill the empty ones. A selection over a range shall
   not be written without the range, and the value at a time shall be written with
   none. A query shall run on any store, also on one that the application knows
   only as a ``Store``.

.. req:: The type of the answer follows from the chain
   :id: REQ_LIB_QUERY_TYPED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA
   :rationale: A reader that asked for buckets should not have to handle a value at
      a time that cannot come back.

   Where the chain says what is selected, the answer shall have the type of that
   selection: buckets for a window of buckets, a sample for the value at a time,
   runs for runs, and so on, so that a reader does not distinguish answers that
   cannot come back.

.. req:: A wrong answer of a store is no answer
   :id: REQ_LIB_QUERY_CHECKED
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_CONFIDENCE
   :rationale: A store of an application is code of the application; a view must
      not fail on its mistake.

   Where a store hands an answer over, ``blip-kit`` shall check it once: an answer
   of another kind than the query selects, or buckets that lack a column for an
   aggregate asked, or have a column of the wrong length, shall be taken as no
   answer, as the answer for a path that is not held, and shall not reach a
   reader.

.. req:: A store honours the range and the limits
   :id: REQ_LIB_QUERY_RANGE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA
   :rationale: The reader relies on the size of an answer, so a store of an
      application must keep to it.

   A store shall answer a query with the samples of its range only, both ends of the
   range included, and shall answer no more than a limit of the query, such as
   the runs, the pairs or the raw samples it allows. An answer that stopped at a
   limit shall say from where to go on, and each answer shall tell whether more
   data is pending (:need:`REQ_LIB_STORE`).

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

   A query shall be able to cut its range into buckets of a fixed step of time
   (with an offset), or into a given number of buckets of equal length, or to take
   the whole range as one bucket, and to answer for each bucket, with the time
   it starts at, the aggregates and selectors asked for. An array trace shall be
   answered for every element in the one answer. A bucket with no samples shall
   hold no value, except as :need:`REQ_LIB_QUERY_FILL` says.

.. req:: Selectors give the sample and its time
   :id: REQ_LIB_QUERY_SELECTORS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: A plot draws the extremes of a bucket where they are, not where the
      bucket starts.

   A query shall be able to select from each bucket the first, the last, the
   smallest and the greatest sample, each with the time of the sample itself, and to
   count the samples of the bucket.

.. req:: Aggregates, by count or by time
   :id: REQ_LIB_QUERY_AGGREGATES
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: The stats of a plot weigh by time and a time-series database by
      count; both are asked for.

   A query shall be able to aggregate each bucket to its mean, root mean square
   and standard deviation, each weighted by count (every sample once) or by time
   (a value holds until the next sample, and the newest sample holds no time), as
   the stats of a plot are (:need:`REQ_VIS_PLOT_STATS`).

.. req:: Quantiles are estimated
   :id: REQ_LIB_QUERY_QUANTILES
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: The exact quantiles of millions of samples need a sort of them for
      each frame while live; the box plots can do with an estimate.

   A query shall be able to give any quantile of each bucket, such as the median,
   as an estimate. The estimate of the quantile q shall lie between the exact
   quantiles q − 0.005 and q + 0.005 (an error in rank of at most 0.5 %), and the
   quantiles 0 and 1 shall be the exact minimum and maximum. The documentation of
   ``blip-kit`` shall state this error.

.. req:: Quantiles do not sort the samples
   :id: REQ_LIB_QUERY_QUANTILES_COST
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LIVE_OBSERVE
   :rationale: Box plots of traces that run live must not cost a pass over, and a
      sort of, all samples for each frame.

   The in-memory store shall answer quantiles without sorting the samples of the
   range, and for a range that it has answered before and that grows or moves at
   its ends, as the shown window of a live view does, without a pass over all its
   samples.

.. req:: Histograms of given bins
   :id: REQ_LIB_QUERY_HISTOGRAM
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE

   A query shall be able to count the samples of each bucket in given bins, and the
   samples below and above them.

.. req:: Filling empty buckets
   :id: REQ_LIB_QUERY_FILL
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: A heatmap of a trace that changes seldom needs every column to hold
      the value that holds, and a plot needs to see a gap.

   A query for buckets shall say what an empty bucket gets: nothing, so that it is
   left out; a null, so that it is kept without a value; or the previous value,
   that of the last sample before the bucket. With no choice, nothing.

.. req:: What a box plot and the stats need
   :id: REQ_LIB_QUERY_BOXES
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: The views leave no pass of their own over the samples
      (:need:`REQ_LIB_QUERY_READERS`), so what the box plot and the stats need
      from them is a selection of the store.

   A query shall be able to give, for a range, the smallest value above a bound,
   the greatest below a bound, and the values outside a band as distinct values at
   a resolution (values closer than it merge), so that a box plot draws the
   whiskers and its outliers from it. Of a range it shall also be able to give the
   cycles of a trace across a level, so that frequency, period and duty of the
   stats of a plot (:need:`REQ_VIS_PLOT_STATS`) are read from the store.

The other kinds of selection
----------------------------

.. req:: The value at a time
   :id: REQ_LIB_QUERY_AT
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE, STK_AGENT
   :rationale: The cursor, the tooltips, the table, the actions and the tool
      ``read_trace`` with ``at`` ask for the value at a time of a trace of any
      kind.

   A query shall be able to select the sample at a time: the last at or before it,
   the first at or after it, or the closest, with its time, and the value as
   it is (a number, a text, an array), so that the reader formats it as it formats
   any value of the trace. The answer shall be none while the trace has no such
   sample.

.. req:: Runs of a value
   :id: REQ_LIB_QUERY_RUNS
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE, STK_AGENT

   A query shall be able to select the runs of a trace over a range: the start and
   end of each time that the value stays the same, with the value. Neighbouring
   runs shorter than a width given shall merge into one run without a value, a
   single short run keeping its value. A limit shall cap the runs, with the time to
   go on from.

.. req:: Join of two paths on time
   :id: REQ_LIB_QUERY_JOIN
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE

   A query shall be able to join two paths on time over a range and give the pairs
   of their values, at most a number given: of more pairs, every second, third,
   ... one as needed, and always the newest (as :need:`REQ_VIS_XY_THIN`).

.. req:: The first match of a condition
   :id: REQ_LIB_QUERY_FIND
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_AGENT
   :rationale: A trigger waits for a condition without reading the samples again
      and again, and any store should answer it.

   A query shall be able to select the time of the first sample at or after a time
   that matches a condition of a trace: that it crosses a level rising or falling
   (:need:`REQ_LIB_TRIGGER_CROSS`) or equals a state
   (:need:`REQ_LIB_TRIGGER_EQUALS`). The answer shall be none when nothing matches.
   The triggers shall read their hits with it.

.. req:: A bounded range of raw samples
   :id: REQ_LIB_QUERY_RAW
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_DATA, STK_AGENT
   :rationale: An agent reads the exact samples when they are few, and a store that
      answers no other kind can still be asked for them.

   A query shall be able to select the samples of a range as they are, with their
   times, at most a limit, and say from which time to go on when there are more.

The readers
-----------

.. req:: Every reader reads through queries
   :id: REQ_LIB_QUERY_READERS
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_OWN_DATA, STK_LIVE_OBSERVE
   :rationale: One way to read means one place to make fast, and a store that is not
      in memory serves every view.

   The plot, the states, the table, the cursor, the heatmap, the stats, the
   distribution and box plots, the XY plot, the triggers and the tools of the
   MCP server that read traces shall read samples only through queries. No view
   shall thin or aggregate samples in code of its own, so that a view of an
   application, written on the same queries, gets what they get, and the tests
   of the views can use a store that is not the in-memory one.

.. req:: The views look the same
   :id: REQ_LIB_QUERY_VIEWS_SAME
   :status: implemented
   :component: blip, blip-kit
   :priority: high
   :satisfies: STK_LIVE_OBSERVE
   :rationale: The change is a restructuring: the user of blip shall not notice it,
      apart from the estimate of the quantiles.

   blip shall draw each view as before the queries: the plot, the states, the
   table, the heatmap, the stats, the XY plot and the histogram, and also the box
   plots and the distributions, in which a value that comes from a quantile may
   differ by the error of the estimate (:need:`REQ_LIB_QUERY_QUANTILES`), or by
   less than a pixel.
