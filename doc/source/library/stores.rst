Stores
======

A **store** keeps what the targets sent. The widgets read it through the
``Store`` trait, not from a type, so a store may keep its data elsewhere than in
memory, e.g. in a database, and load what the widgets ask for. The trait is in
``store/query.rs``, the queries and answers in ``store/query/``.

The Store trait
---------------

The widgets hold a ``&dyn Store``. It tells them:

* what there is: ``all_traces`` (every trace, with its path, kind and shape),
  ``paths_version`` (changes when a trace, a trace declared by metadata, a log
  path or a list of actions arrives or goes, so widgets list the paths again only then), ``kinds``, the
  ``origin``, ``time_base`` and ``time_span`` of the data and the ``activity``
  of the timeline;
* A trace that the target declared with metadata and that has no sample yet is
  in ``all_traces`` and ``trace`` as a ``Trace`` of the kind
  ``TraceKind::Declared``. It is a normal trace from its first sample on;
* ``trace(path)``, what a trace is without its samples: a ``Trace`` with its
  ``path``, ``kind`` (``Numbers``, ``Strings``, ``Arrays`` with their shape,
  ``Nulls`` or ``Declared``), the number of its ``samples`` and the ``range`` of
  its finite values, also for one element of an array (``imu.acc[0]``). Its
  ``kind.label()`` is the type as the user reads it, e.g. ``int[2×3]``;
* the samples of a trace: ``query``, see below, and ``samples_version``, which
  changes when more arrives or was loaded;
* what a trace means: ``metadata``, ``unit``, ``description``, ``labels`` and
  ``expected``;
* the log records: ``logs_in`` a range of time, all of them with ``None``;
* the actions the targets announced, ``announced_actions``, and the latest sample of the
  trace that holds the state of an action, ``readback``, with the ``Trace`` it is of;
* ``pending``, whether the store is loading what a widget asked for.

Queries
-------

A widget asks for what it shows, not for all there are, and gets a small answer
that it owns. The store has one method for it, ``query(&Query)``, and a store of
an application implements that one. A reader writes the query as a chain, as in
InfluxDB's Flux: from the path, through the range, to what is selected.

.. code-block:: rust

   use blip_kit::store::{Agg, Every, Fill, Pick, from};

   // the lowest and highest sample of each of 100 buckets of the first second,
   // an empty bucket kept without a value
   let buckets = from("adc")
       .range(0, 999_999_999)
       .aggregate_window(Every::Count(100), &[Agg::Min, Agg::Max])
       .fill(Fill::Null)
       .of(&store);
   // the sample current at 0.5 s
   let sample = from("adc").at(500_000_000, Pick::AtOrBefore).of(&store);

``of(&store)`` runs the query on any store, also a ``&dyn Store``, and gives a
``Loaded<Option<A>>``. The type ``A`` of the answer follows from the chain, so a
reader does not match an answer that cannot come back: ``aggregate_window``
gives ``Buckets``, ``at`` a ``Sample``. A selection needs its range and ``at``
takes none, which the compiler checks. ``None`` is a path the store does not
hold. It is also an answer that does not fit the query: ``of`` checks what the
store gave once, so that a store with a mistake gives ``None`` and not a panic
in a view. It checks the kind of the answer, its limit, a match inside the
range, and for buckets a column of the right kind and length for each
aggregate.

The range is in nanoseconds, both ends included. The chain ends in one of:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Chain
     - Answer
   * - ``.aggregate_window(every, aggs)``, then ``.fill(fill)``
     - ``Buckets``: the range cut as ``every`` says, with a column for each
       aggregate.
   * - ``from(path).at(time, pick)``
     - ``Sample``: the sample at ``time``, as it is. ``Pick::AtOrBefore`` is the
       one current then, ``AtOrAfter`` the next, ``Nearest`` the closest (the
       earlier of two as close). It takes no range.
   * - ``.raw(limit)``
     - ``Rows``: the samples of the range as they are, at most ``limit``, and
       ``more_from``, the time to go on from.
   * - ``.runs(min_width, limit)``
     - ``Runs``: the runs of equal values, with their start, end and value, at
       most ``limit``. Runs next to each other that are narrower than
       ``min_width`` merge into one without a value. A run of nulls is a gap.
       The run that holds on lasts to the end of the range.
   * - ``.join(y, max_points)``
     - The pairs ``[x, y]``: each sample of ``y`` with the value of the path
       current at its time, at most ``max_points``, every n-th and the newest.
   * - ``.find(&Match)``
     - The time of the first sample of the range that matches: a number that
       crosses a level (the number before the range counts) or a sample that
       equals a ``State``. ``Match::Crosses { level, edge, before }`` crosses
       from ``before`` when the store holds no number before the range, e.g. the
       last one a trigger saw before the store dropped it. Not for a whole array.

``every`` is ``Every::All`` (one bucket), ``Every::Step { step, offset }``
(buckets that start at ``offset + k * step``, the first at the start of the
range) or ``Every::Count(n)`` (n buckets of equal length). A bucket without
samples is left out (``Fill::None``), kept without a value (``Fill::Null``: NaN
in values, ``None`` in samples) or given the last sample before it
(``Fill::Previous``, as it is, with its own time and a count of 0), as in
InfluxDB. An array trace gives a value for each element, its lanes.

The aggregates of a bucket, one column each in the order asked for:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - ``Agg``
     - The column
   * - ``Count``, ``Gap``
     - The samples with a finite value, and those without (null, infinite),
       which a plot draws as a gap.
   * - ``First``, ``Last``, ``Min``, ``Max``
     - The sample with its own time, the first of equal values for ``Min`` and
       ``Max``. The ``M4`` list is ``First``, ``Min``, ``Max``, ``Last`` and
       ``Gap``, with which a plot draws a bucket.
   * - ``Mean(w)``, ``Rms(w)``, ``StdDev(w)``
     - The mean, root mean square and population standard deviation, NaN without
       a value. ``Weight::Count`` counts each sample once, as InfluxDB does.
       ``Weight::Time`` weighs each value by the time it holds until the next
       sample, the one before the bucket from its start, the newest not at all:
       what the stats of a plot show.
   * - ``Quantile(q)``
     - An estimate of the quantile of the finite values, 0.5 for the median.
   * - ``MinAbove(x)``, ``MaxBelow(x)``
     - The lowest value at or above, the highest at or below a bound.
   * - ``Outside { low, high, resolution }``
     - The values below ``low`` and above ``high``, ascending, each at least
       ``resolution`` above the one before: of values closer, the lowest stands
       for them. The outliers of a box plot.
   * - ``Histogram { bins, within }``
     - The values counted in ``Bins`` of equal width (``Counts``: the count of
       each bin, those below and above, their mean and standard deviation),
       leaving out the values outside ``within``.
   * - ``Cycles { linear }``
     - The average length and the high part of the full cycles across the mid
       level of the bucket.

The estimate of a quantile lies between the exact quantiles 0.005 below and
above it, that is, its rank is off by at most half a percent, and ``Quantile(0.0)``
and ``Quantile(1.0)`` are the exact lowest and highest value. The in-memory
store merges a t-digest that it keeps for each chunk of 16 384 rows, so a live
box plot of tens of millions of samples costs no sort of its samples. The
digests of a trace that was asked for quantiles take about 6 % of its values
more memory, see :doc:`/blip/internals`. A store of an application may answer
exactly if it likes: the estimate is the most a reader may rely on.

What the widgets ask:

* The plot asks for the shown time range as buckets of time, two for each pixel of
  its width, with the selectors of ``M4``, and draws the samples as they are
  when the buckets hold four or fewer on average. It asks ``at`` for the sample
  before and after the range, so that the curve reaches its edges.
* Tooltips, tables and the cursor ask ``at`` for the time they show.
* The stats and distributions ask for one bucket of the shown range with their
  aggregates, the box plots for quantiles and ``Outside``.
* States ask for ``runs``, the heatmap for buckets of ``Step`` with
  ``Fill::Previous``, XY for a ``join`` and triggers for ``find``.
* The traces tree and the checks of what a view can show of a trace read
  ``trace``: they need the kind, not the samples.
* The log table asks ``logs_in`` for all records.

No widget downsamples or sums samples on its own, so a view of your own that
asks the same query shows what the views of the library show.

A store of an application answers each of the six selections for the samples in
the range of the query only, and honours the limits of ``raw``, ``runs`` and
``join`` and the count of buckets. ``raw`` is the bounded escape hatch: a store
that cannot do more answers it from its data.

Loaded
------

``query`` and ``logs_in`` answer with a ``Loaded<T>``:

* ``data`` is what the store has of what was asked for.
* ``pending`` is whether the store is still loading it.

``Loaded::complete(data)`` and ``Loaded::partial(data)`` make the two. No
widget shows a loading state yet: ``pending`` is there for the application,
e.g. to show a spinner when ``Store::pending()`` is true.

The rules
---------

* The widgets ask each frame, so **a call never blocks**.
* A store that has to load what was asked for **answers with what it has**,
  sets ``pending`` and loads the rest on its own. The methods take ``&self``,
  so it notes what was asked for behind a ``Cell`` or a lock.
* When more arrived, it **asks for a repaint**, and the widget asks again.
* ``samples_version`` changes when more was loaded, so widgets that cache see
  it.

The data types
--------------

The answers of a query are owned and as small as the query asks for: a store
lends nothing of its columns, and keeps its samples as it likes. A ``Sample`` is
a time in nanoseconds and a ``Datum``, a number (``Number``: int, uint, float,
bool or null), a text or the elements of an array in row-major order;
``Datum::format`` writes it as the table does. The log records are lent as
``Logs``, those of each path in the order of their times.

Putting data in
---------------

A store takes data through the ``Ingest`` trait, with typed arguments: no CBOR
and no bytes.

.. code-block:: rust

   pub trait Ingest {
       fn ingest(&mut self, source: &str, input: Input<'_>);
       fn clear(&mut self);
       fn reset(&mut self);
       fn take_notices(&mut self) -> Vec<(Level, String)> { Vec::new() }
       fn tidy(&mut self) {}
   }

``source`` is the name of the connection or file the input came from. The
paths of traces and logs are kept as they come, without it. ``tidy`` is the work
a store does between inputs, e.g. keeping its summaries within the memory limit
while nothing is taken in; a ``Session`` calls it once a frame, and the default
does nothing. An ``Input`` is one
of:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Input
     - Meaning
   * - ``Sample``
     - The ``value`` of a path at a ``timestamp``, in nanoseconds.
   * - ``Samples``
     - Several values of a path (``values``, ``Rows``) taken at ``times``. A
       block counts once for the readbacks of actions.
   * - ``Latest``
     - The newest value of a path while samples are not kept (not recording):
       only the latest value of each path is kept, for the readbacks.
   * - ``Log``
     - A log record: timestamp, path, level and message.
   * - ``Metadata``
     - What describes a trace: unit, description, labels, expected range.
   * - ``Actions``
     - All actions of a source, replacing those it announced before.
   * - ``Clock``
     - The clock of the timestamps of a source, or none.

``Times`` tells when the values of a block were taken: ``Times::Period {
timestamp, period }`` (value ``i`` at ``timestamp + i * period``) or
``Times::Each(&[u64])``, a timestamp for each value. ``clear`` removes the
samples and log records and keeps what describes the sources and the latest
values; ``reset`` drops everything. ``take_notices`` is what the user is to be
told, e.g. that sources have different clocks.

You rarely call ``ingest`` yourself. A ``Session`` does it with what its sources
hand over, see :doc:`sources`, and also decides what goes in: while not
recording, a sample arrives as ``Latest`` and a log record not at all. A store
only does what it is told.

The value of a sample
---------------------

A sample holds a ``Value``, the protocol's data model (null, integer, float,
bool, text, array, record) in two buffers that are reused, so a value that is
set again allocates nothing once they grew. ``ValueRef`` borrows one; its
``node()`` says what it is, a ``Node`` that is a number, a text, ``Array`` or
``Record`` whose elements and fields are read in order. ``Rows`` is the values
of a block.

Anything that is an ``AsValue`` can be written as a value: numbers, ``bool``,
text, ``Option``, arrays and slices of these, a ``&proto::Data`` and a record
built with ``record``:

.. code-block:: rust

   use blip_kit::store::value::{record, Value};

   let mut value = Value::default();
   value.set(21.5);
   value.set(record(|r| {
       r.field("t", 21.5);
       r.field("mode", "run");
   }));

The in-memory store
-------------------

``MemoryStore`` implements ``Ingest`` and ``Store``. It keeps everything it
took in since the data was cleared, the latest value of each path, and the
actions the targets announced. It has no method that takes bytes. It answers
each query from its columns, which it keeps in blocks of 4 KiB with a summary of
each group of 256 samples, so that the count, extremes, mean and the like of a
range of ten million samples read the summaries of its groups and the samples
at its ends only, and no answer borrows a column. It is what ``Session`` holds
by default. The public fields ``traces``, ``logs`` and ``actions`` are there for
the application, e.g. to read the metadata or the log records; the samples are
read with queries and ``Store::trace``, the lookup of a sample by time is
``from(path).at(t, Pick::AtOrBefore)`` or ``Nearest``, and a range of samples as
they are ``from(path).range(a, b).raw(limit)``.

The memory limit
^^^^^^^^^^^^^^^^

The store keeps the heap its samples and log entries take under a limit,
``MemoryStore::DEFAULT_MEMORY_LIMIT``: 4 GiB natively and 2 GiB on
``wasm32``. ``set_memory_limit(bytes)`` changes it at any time and drops at once
what a lower limit does not fit; ``memory_limit()`` reads it and
``memory_used()`` gives the bytes the data takes now, the whole blocks and
buffers and not only the part in use. When a sample would pass the limit, the store drops the
oldest data by time, the same time for all traces and logs, down to 90 % of the
limit, so it drops once for each tenth of the limit of new data. Its columns are
blocks of a fixed size and a block freed at the front is used again at the back,
so no column is copied as it grows, the count has no peak above what the store
holds, and with traces of floats the samples fill over 80 % of the limit (86 %
or more in the test), also after a drop. A sample or log
entry older than that time that arrives later is dropped without a notice.
``dropped_before()`` is that time in nanoseconds, ``None`` while nothing was
dropped.

Only samples and log entries go. The metadata, the declared traces, the actions,
the clocks and the latest value of each path stay. The limit survives
``clear``; ``clear`` resets the memory count and ``dropped_before``. The
recorder of the session is not limited and keeps everything, see below.

.. code-block:: rust

   session.store.set_memory_limit(1 << 30); // 1 GiB
   let (used, limit) = (session.store.memory_used(), session.store.memory_limit());
   if let Some(t) = session.store.dropped_before() {
       println!("{used} of {limit} bytes; the data before {t} ns is gone");
   }

``Store::memory()`` returns ``Option<Memory>``: ``used``, ``limit`` and
``dropped_before``. Its default is ``None``, a store that does not count its
memory; ``MemoryStore`` answers it. ``Opening::set_memory_limit`` sets the limit
of the store of a recording that is being opened, so that a recording larger
than the limit keeps its newest part in the views. Saving it writes the whole
file. The widget that shows it is ``widgets::memory::gauge``, see
:doc:`widgets`.

What it keeps for a recording file is not in the store: the ``Recorder`` of the
session is beside it, see :doc:`sources`. How the store ingests and keeps the
samples is in :doc:`/blip/internals`.

Writing another store
---------------------

Implement ``Store`` for your type. ``kit/tests/store.rs`` is a model: a
``Loading`` store that keeps what it loaded in a ``MemoryStore``, notes the
queries it is asked for behind a ``RefCell``, and says ``pending``. The views
read it, and the test checks what they asked for: buckets and limits, never all
the samples. The one method that reads samples is ``query``:

.. code-block:: rust

   impl Store for Loading {
       fn pending(&self) -> bool {
           true
       }
       // ...
       fn query(&self, query: &Query<'_>) -> Loaded<Option<Answer>> {
           self.queried.borrow_mut().push(query.select);
           Loaded::partial(self.loaded.query(query).data)
       }
   }

Also implement ``Ingest`` to have a session feed the store. ``Session<S>`` works
with any ``S: Ingest + Store``, so an application with a store of its own gives
it to ``Session::new(my_store)`` and the sources, the recorder and the invoker
work as with the ``MemoryStore``. The widgets read it as ``&session.store``. An
application that feeds its store itself does not need a session:
``ViewContext::new(&store, ...)`` takes any ``Store``.

Triggers
--------

A ``Trigger`` finds the first time a condition holds in what arrives in a store.
It is in ``store::triggers``, whatever the features, reads through the ``Store``
trait only and keeps no clock, so it works with any store and for an opened
recording. The condition on a trace is the ``find`` query of the store, so the
scan is in the store. The MCP server waits with it, see :doc:`mcp`.

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - ``Condition``
     - Holds when
   * - ``Crosses { path, level, edge }``
     - The numeric trace at ``path`` (an element of an array too) goes from below
       ``level`` to at or above it (``Edge::Rising``) or from above to at or
       below (``Edge::Falling``). A null value is skipped.
   * - ``Equals { path, state }``
     - The trace holds the ``State``: a number (a bool is 0 or 1) or a text, which
       matches a string sample or the label of a number.
   * - ``Log { pattern, path, min_level }``
     - A log record's message matches the ``regex::Regex``, in ``path`` if given
       and of ``min_level`` or more severe if given.

.. code-block:: rust

   use blip_kit::store::triggers::{Condition, Edge, Trigger};

   let from = store.time_span().map_or(0, |(_, newest)| newest);
   let mut trigger = Trigger::new(
       Condition::Crosses { path: "motor.speed_rpm".into(), level: 2900.0, edge: Edge::Rising },
       from,
   );
   // later, after more data arrived
   if let Some(t) = trigger.check(&store) {
       // t: nanoseconds of the first hit after `from`
   }

``Trigger::new(condition, from)`` watches what is at or after ``from``
nanoseconds; ``check(&store)`` looks at what is newer than at the last call, per watched path, and
gives the time of the first hit, or ``None``: call it again when more may have
arrived. A trigger that hit is not meant to be checked again. A trace that
already holds the state of an ``Equals`` at ``from`` hits at ``from``. The
timeout belongs to whoever waits.
``Trigger::after_now(condition, &store)`` watches from now on: each log path
starts at its own newest time, and a log path that appears later at its beginning.

Baseline
--------

``kit/tests/baseline.rs`` measures what the store and the plot cost, so that
changes to how the widgets read the store can be compared. The tests are ignored
by default:

.. code-block:: console

   cargo test --release -p blip-kit --test baseline -- --ignored --nocapture

On the development machine the store takes in about 1.9 million samples a second
while recording and 7 million while not recording, and a plot of 10 million
samples takes about 0.8 ms a frame. The stats of a range of 10 million samples take
about 30 ms where they took 95 ms before the summaries, and a box plot about 90 ms
where it took 210 ms. The numbers depend on the machine: compare runs of the same
machine only.
