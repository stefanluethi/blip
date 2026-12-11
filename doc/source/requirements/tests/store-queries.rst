Store queries
=============

Tests of the requirements in :doc:`/requirements/system/store-queries`. Their
locations are filled in by the developer; the quantile tests compare with the
exact quantile within the error that the documentation states.

.. test:: A store of an application answers through one method
   :id: TEST_LIB_QUERY_STORE
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_RANGE, REQ_LIB_QUERY_READERS

   ``kit/tests/store.rs::every_view_reads_another_store_through_bounded_queries`` --
   ``Loading``, a store of the test that answers the descriptors of its traces and
   the one query method from what it loaded (it no longer has a method of its own
   for samples), holds 2 000 samples of a float, an integer, a bool, a text, a
   two-element array and a record. The plot (with four stats of a trace), the
   states, the table, the heatmap over time and at the cursor, the distribution
   with histogram and boxes, and the XY view are shown with the cursor in the data.
   The store records every query it gets with the size of its answer: buckets,
   runs, a join and the sample of the array at a time were asked; every query is
   within the shown time or asks for the sample at a time; every answer holds at
   most the buckets of its query (one for the whole range, the count asked, or the
   range over the step) or at most its limit, one sample or hit for ``at`` and
   ``find``. ``a_plot_reads_another_store_and_asks_for_what_it_shows`` checks that
   raw samples are asked only up to a limit and answered within it, and
   ``a_trigger_reads_another_store_from_its_start`` that a trigger finds its hit
   on the store. That no answer holds a reference to the store follows from the
   type ``Answer``, which has no lifetime. Not checked here: ``read_trace`` and
   ``wait`` on this store (the tools are reached only through a transport), and
   ``more_from`` of an answer that stopped at its limit.

.. test:: A query is a chain with a typed answer, and a wrong answer is none
   :id: TEST_LIB_QUERY_BUILDER
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_BUILDER, REQ_LIB_QUERY_TYPED, REQ_LIB_QUERY_CHECKED

   ``kit/src/store/query/select/tests.rs::a_chain_gives_the_query_and_the_type_of_its_answer``
   -- a chain to buckets, with a fill, and one to the value at a time give their
   path, range and selection, a chain to raw samples its range and selection;
   the first two run on the in-memory store and on it known only as
   ``&dyn Store``, and answer with the type of their selection (``Buckets``,
   ``Sample``, and ``Answer`` for the untyped query). The doc tests of
   ``kit/src/store/query/select.rs``: the example on ``from`` compiles and runs; a
   window of buckets without a range (on ``Source``) and the value at a time with
   a range (on ``Ranged``) do not compile (``compile_fail``).
   ``kit/tests/store.rs::an_answer_that_does_not_fit_the_query_is_none`` -- a
   store that answers a query for buckets with a sample, with fewer columns than
   aggregates asked, with a column of the wrong kind or with columns of the wrong
   length gives none, still pending as the store said; the right buckets come
   through, and buckets as the answer to the value at a time give none; raw
   samples more than the limit give none, as many as the limit come through; so do
   runs more than the limit and points of a join more than the number given. The
   chains to runs and to a join give their path, range and selection (in
   ``a_chain_gives_the_query_and_the_type_of_its_answer``).
   The chain to the first match gives its path, range and selection and answers
   with the time of the match (``u64``) on the store known as ``&dyn Store`` (in
   ``a_chain_gives_the_query_and_the_type_of_its_answer``); without a range it
   does not compile (``compile_fail`` on ``Ranged::find``); a time of a match as
   the answer to buckets gives none, and one after the end of the range gives
   none, at the end of the range it comes through (in
   ``an_answer_that_does_not_fit_the_query_is_none``).

.. test:: Buckets, selectors and fill
   :id: TEST_LIB_QUERY_BUCKETS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_BUCKETS, REQ_LIB_QUERY_SELECTORS, REQ_LIB_QUERY_FILL

   ``kit/src/store/query/engine/tests.rs::buckets_hold_what_a_plain_pass_over_the_samples_gives``
   -- a table of buckets by a step with an offset (the first bucket starting before
   the range), by a count and the whole range as one, each with fill none, null
   and previous, over a float trace with a spike, nulls, an infinite value, an
   empty stretch of time, a late sample and its first rows dropped, over an array
   trace of two elements in one answer and over one element of it: the starts and
   the count, gap, first, last, min and max of each bucket and element equal those
   of a plain pass over the samples written in the test, the selectors with the
   time of their own sample. Empty buckets are left out with fill none, kept with
   NaN and no sample with null, and hold the last sample before them, as it is,
   with counts of 0 with previous. The spike is the max with its time; a range
   without samples gives no bucket with fill none.
   ``buckets_of_texts_count_them_and_no_range_or_step_has_no_answer`` -- texts
   count those that are not null and select none; a step of 0 and a range that ends
   before it starts give none, a count of 0 no buckets.
   ``kit/src/store/numbers/tests.rs::extents_of_rows_are_read_from_blocks`` -- the
   counts and the extremes with their rows, read from blocks, equal a scan.
   ``kit/src/widgets/view/heatmap/tests.rs::over_time_holds_each_sample_until_the_next``
   -- a heatmap over time, whose columns are buckets filled with the previous
   sample, shows in each column the sample current at its middle, none before the
   first sample and after the latest; after a late sample with a null element
   arrives, that element shows none in its column and in the next, empty one, not
   the value before it, while the other element shows the late sample's value.

.. test:: Aggregates and histograms equal a pass over the samples
   :id: TEST_LIB_QUERY_AGGREGATES
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_AGGREGATES, REQ_LIB_QUERY_HISTOGRAM, REQ_LIB_QUERY_BOXES

   ``kit/src/store/query/engine`` unit tests:
   ``means_and_histograms_hold_what_a_plain_pass_over_the_samples_gives`` -- for a
   float trace with a spike, nulls, an infinite value, a late sample and a drop, an
   array trace (both lanes) and a constant trace, over five ranges of whole, counted
   and stepped buckets (one without samples), mean, RMS and standard deviation by
   count and by time equal a plain weighted sum written in the test (by time: the
   sample before a bucket holds into it, each until the next sample or the bucket's
   end, the newest for no time; by count where nothing holds time; NaN for an empty
   bucket); the histogram of each bucket equals the bars' counting of its samples
   in the same bins, with those outside the range binned and the infinite ones below
   and above.
   ``kit/src/widgets/view/stats`` unit tests, the stats of a plot read from a store
   with the same expectations as before the move:
   ``levels_are_weighted_by_the_time_each_value_holds``,
   ``the_sample_before_the_window_holds_into_it`` (also in the min and max; a sample
   after the window counts for nothing),
   ``a_window_without_time_between_samples_averages_their_values``,
   ``nulls_are_left_out``, ``values_far_from_zero_keep_a_precise_spread`` and the
   cycles: ``frequency_and_duty_come_from_the_edges``,
   ``linear_edges_are_where_the_line_crosses_the_mid_level``,
   ``a_cycle_needs_three_edges``, ``noise_around_the_mid_level_makes_no_edges``,
   ``edges_outside_the_window_are_left_out``, ``a_gap_ends_a_cycle``,
   ``cycles_are_found_only_when_asked``.
   ``kit/src/widgets/view/distribution`` unit tests
   ``samples_outside_a_fixed_range_are_counted_below_and_above_it`` and
   ``mean_and_sigma_count_each_binned_sample_once`` -- the counting of the
   histogram, its samples below and above a range and its mean and sigma; the bars
   of a live window count a long-held sample once, unlike the stats of a plot.

   The same engine test, for what a box plot takes: in each bucket and lane the
   lowest finite value at or above -20 and the highest at or below 30 (NaN for an
   empty bucket) and the finite values below -20 or above 30, sorted, each kept
   only 3 or more above the one kept before (none for an empty bucket), equal a
   plain pass over the samples.
   ``kit/src/widgets/view/distribution/boxes`` unit test
   ``whiskers_end_at_the_fences_the_percentiles_or_the_extremes`` -- the box plot
   read from these: the whiskers of 1.5×IQR end at the furthest samples within the
   fences, the outliers are the samples beyond the whiskers and their number is
   counted; at a resolution of 0.5, outliers closer than it are one, the lowest,
   and each of their samples is still counted.

.. test:: Estimated quantiles stay within their error
   :id: TEST_LIB_QUERY_QUANTILES
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_QUANTILES

   ``kit/src/store/query/engine`` unit test
   ``quantiles_lie_within_half_a_percent_in_rank_of_the_exact_ones`` -- the
   quantiles 0.01, 0.05, 0.25, 0.5, 0.75, 0.95 and 0.99 of the whole range of
   traces of uniform, skewed (exponential), constant and two-level values, of 9,
   1 000 and 2 000 000 samples each, lie between the exact quantiles (type 7) of
   q − 0.005 and q + 0.005, and the quantiles 0 and 1 are the exact minimum and
   maximum; the same for the finite values of a float trace with a late sample and
   a drop of its first samples (``traces()`` of the engine tests).

.. test:: Quantiles of a live range do not pass over its samples
   :id: TEST_LIB_QUERY_QUANTILES_COST
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_QUANTILES_COST

   ``kit/src/store/query/engine`` unit test
   ``merged_digests_of_chunks_lie_within_half_a_percent_after_drops_and_late_samples``
   -- a float trace of 70 chunks and part of one more: a quantile query keeps no
   digest until the next count of the memory, here at a frame (``Session::update``)
   of a session that takes in nothing, which then grows the heap by at least 501
   centroids of 16 bytes per chunk; the next query builds the digest of each whole
   chunk and none of the open one; after a drop that leaves part of a chunk and a
   late sample three chunks back, the digests of the partly dropped chunk and of the
   chunks from the late one on are gone and the others kept. Before, between and
   after, the quantiles 0.01 to 0.99 of the whole range and of a range that starts
   and ends inside chunks lie within 0.005 in rank of the exact ones, 0 and 1 are
   the exact minimum and maximum (the late sample is the maximum).
   ``kit/tests/baseline.rs`` ``distribution_frame_time`` (ignored, run by hand, one
   machine): the frame time of box plots over 10 million samples that take in 100
   samples before each frame. Before the change, with a sort: 210.8 ms; after
   slice 9, one digest of all samples per frame (``090b86d``): 413.4 ms; with the
   digests of chunks: 87.4 ms. Only 10 million samples are measured.

.. test:: The value at a time
   :id: TEST_LIB_QUERY_AT
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_AT

   ``kit/src/store/query/engine/tests.rs::the_sample_at_a_time_is_picked_as_it_is``
   -- a table of times before the first sample, on one, between two (also halfway,
   where the closest is the earlier) and after the last, with the last at or
   before, the first at or after and the closest: each gives the sample with its
   time, or none where there is none, for a float trace with a null, a text trace
   with a null (answered as a null number), bools, an array trace with a null
   element and one element of it, each value as it is. A path not held and a range
   without the sample give none.
   ``kit/src/store/query/answer/tests.rs::a_value_is_written_with_its_shape_digits_format_and_labels``
   -- values written as the table writes them: a 2 × 3 array with a line per row
   and its columns aligned, cut to 2 and to 1 element per dimension with an
   ellipsis; an array in hex, one of an integer above 2^53 written exactly, an
   empty one; a text; a null (also of a null text) as ``null``, with labels too;
   an integer with a label as the label with the format Labels and as the number
   otherwise; a float to 6 significant digits and with all of them.
   ``arrays_are_formatted_with_a_line_per_row`` -- a 1D array on one line, a 3D one
   with a line per row and an empty line between its 2D arrays, an empty one.

.. test:: Runs of a value
   :id: TEST_LIB_QUERY_RUNS
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_RUNS

   ``kit/src/store/query/engine/tests.rs::runs_hold_a_value_until_it_changes_narrow_ones_merge_and_a_limit_stops_them``
   -- for a text, a bool and an integer trace with the same changes, a run of
   nulls among them: each run has the start of its first sample, the time of the
   next sample as its end (none for the newest) and its value, a null run its
   null; pages from a limit of 1 to 4 give each run once, none more than the
   limit; two narrow neighbours merge into one run without a value, a single
   narrow one keeps its value and the null run merges with none; the run that
   holds on counts to the end of the range; at the limit a narrow run still
   merges and the next one gives the time to go on from; a path not held gives
   none. ``kit/src/widgets/view/states/tests.rs::runs_start_before_the_range``
   -- the states view asks from the sample before the shown range.
   ``kit/tests/store.rs::an_answer_that_does_not_fit_the_query_is_none`` -- more
   runs than the limit give none.

.. test:: Join of two paths on time
   :id: TEST_LIB_QUERY_JOIN
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_JOIN

   ``kit/src/store/query/engine/tests.rs::a_join_pairs_y_with_x_current_then_and_keeps_every_nth_with_the_newest``
   -- each sample of y in the range is paired with the sample of x current at its
   time, NaN before the first x and for a null y; a range of one time gives its
   one pair; of 10 pairs, 10, 4, 3, 1 and 0 given keep every n-th counted back
   from the newest, the newest always while one is given; a text or a path not
   held gives none.

.. test:: The first match of a condition
   :id: TEST_LIB_QUERY_FIND
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_FIND

   ``kit/src/store/query/engine/tests.rs::the_first_match_from_the_start_of_the_range_on_is_found``
   -- a crossing rising (across a null, and of an element of an array) and
   falling, a state of a number, a bool, a text and a label, as in
   :need:`TEST_LIB_TRIGGER_CROSS` and :need:`TEST_LIB_TRIGGER_EQUALS`, are found
   from the start of the range on: a sample at the start counts, a crossing there
   from the number before the range too, one after the end of the range does not;
   a number given with the crossing counts only where the store holds no number
   before the range (the store's one wins at the start of a range after the first
   sample, the given one makes the first sample a falling crossing);
   none when nothing matches, for a text state of a number without labels, a
   number state of a text, a whole array and a path not held. The unit tests of
   ``kit/src/store/triggers`` pass with the triggers reading their hits and the
   newest sample through queries, and
   ``kit/tests/store.rs::a_trigger_reads_another_store_from_its_start`` -- a
   trigger on another store finds its hit; each query it asks is of its path and
   starts after its start or covers all samples (the newest sample), and it reads
   no samples by window.

.. test:: A bounded range of raw samples
   :id: TEST_LIB_QUERY_RAW
   :status: implemented
   :component: blip-kit
   :verifies: REQ_LIB_QUERY_RAW

   ``kit/src/store/query/engine/tests.rs::raw_samples_come_as_they_are_and_go_on_each_once``
   -- a number trace with a null and three samples at one time, read from 5 to 45
   ns with limits 3 to 7 a page at a time from ``more_from``: each page holds at
   most the limit, and the pages give each sample of the range once, in order,
   as it is with its time (the null as a null). A page does not split the samples
   of one time (limit 3 from 5 gives one sample and goes on from 20); a limit that
   one time fills gives those samples and goes on after that time; a range
   without samples gives none and no ``more_from``, a path not held no answer.
   ``kit/src/store/query/select/tests.rs`` -- ``raw`` gives a query of
   ``Select::Raw``.

.. test:: The views look the same
   :id: TEST_LIB_QUERY_VIEWS_SAME
   :status: implemented
   :component: blip, blip-kit
   :verifies: REQ_LIB_QUERY_VIEWS_SAME

   ``doc/shots.sh`` renders the shots of the documentation: none
   differs, but those of box plots and distributions, where a value moves by less
   than a pixel or the error of the estimate (each shot that differs is looked at);
   the tests of the views of ``kit/src/widgets/view`` pass, those of quantiles with
   the error of the estimate as tolerance.
