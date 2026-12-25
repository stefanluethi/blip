Sonde
=====

The sonde library for targets and unit tests. Its log API is in
:need:`REQ_SONDE_LOG`.

.. req:: Hello of sonde
   :id: REQ_SONDE_HELLO
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   sonde shall send a ``Hello`` at the start of what it sends, and write it
   first to a recording, with the target name and clock the user gives and
   itself and its version as the sender.

.. req:: Metadata in sonde
   :id: REQ_SONDE_METADATA
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_MEANING

   The API of sonde shall let the user declare, for a trace, its unit, a
   description, labels of integer values and an expected range, and shall send
   them as ``TraceMetadata``.

.. req:: Blocks of samples in sonde
   :id: REQ_SONDE_SAMPLES
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   The API of sonde shall let the user send many samples of one trace as one
   ``Samples`` message, at a fixed period or at their timestamps.

.. req:: Storage of sonde
   :id: REQ_SONDE_STORAGE
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   sonde shall keep the messages in batches of storage that the application
   owns, of a batch size and a number of batches it chooses. A queue and the
   tracers on it that are static shall be ready before any code runs, so that
   an interrupt may trace before the static constructors have run.

.. req:: Handing the batches over
   :id: REQ_SONDE_HANDOVER
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   sonde shall let the application take the ready batches of a queue to send them
   (take the oldest, release it once sent), and let it make the open batch ready
   (commit it, or request the commit of the producer). One context may trace
   and one may take, without a lock, so that the one that traces may be an
   interrupt. A queue given a sink shall instead write each ready batch to the
   sink, from the context that traces.

.. req:: Tracing never blocks
   :id: REQ_SONDE_DROP
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   A trace function of sonde shall return at once. A message that does not fit,
   because no batch is free, because it is larger than a batch or because the sink
   failed, shall be dropped and reported by the status the function returns, and
   a queue shall count the messages it dropped. A message that cannot be
   encoded shall be reported as invalid and not sent.

.. req:: Clock of sonde
   :id: REQ_SONDE_CLOCK
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF

   sonde shall timestamp a message with the clock function that the application
   gives a queue, called in the context that traces. Without one, a hosted
   build shall use the system clock (UTC) and a build for a target none, and
   the timestamp is 0. A value, a block of samples and a log function shall
   also take the timestamp of the message.

.. req:: Tracers of sonde
   :id: REQ_SONDE_TRACER
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   sonde shall let the application name the parts of its code that trace, with a
   tracer on a queue, and give a tracer children, which are named below it. What
   a tracer sends (values, samples, units and metadata) is below its name,
   e.g. ``motor/speed``, and its logs are at its name, with a shortcut per
   level. A message whose full path is longer than ``SONDE_PATH_MAX`` bytes shall
   be dropped.

.. req:: Formatted logs of sonde
   :id: REQ_SONDE_LOGF
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   sonde shall log with a level and a message that is plain or formatted like
   ``printf``, from a queue at a path the application gives (none for the
   target as a whole) and from a tracer at its name. A formatted message longer than
   ``SONDE_LOGF_MAX`` - 1 bytes shall be cut off, not inside a UTF-8 character.

.. req:: Tracing own types with sonde
   :id: REQ_SONDE_TYPES
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   The application shall be able to trace integers, floats, bools, strings,
   ``nullptr``, an ``std::optional``, and C arrays, ``std::array`` and
   ``sonde::Span`` of these. It shall be able to trace a type of its own: it
   declares an ``encode`` function next to the type, or builds a record of named
   fields or an array on the spot, which may contain each other.

.. req:: File and memory sinks of sonde
   :id: REQ_SONDE_SINKS
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_REVIEW

   A hosted build of sonde shall have a file sink, which writes the batches as a
   blip recording, creates the missing directories of its path and tells whether its
   file is open (a failing sink drops the messages as in :need:`REQ_SONDE_DROP`). A
   failed write shall end the recording, so that the file stays readable up to it. It
   shall also have a memory sink, which keeps the batches to check in a unit test.

.. req:: Building with sonde
   :id: REQ_SONDE_BUILD
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF

   sonde shall be a CMake project that an application adds with ``add_subdirectory``
   (or ``FetchContent``) and links as ``sonde::sonde``, in C++17. Its options are:
   ``SONDE_FETCH_TINYCBOR`` (OFF: the project provides the ``tinycbor`` target),
   ``SONDE_BUILD_TESTS``, ``SONDE_BUILD_EXAMPLES`` (both on by default only when
   sonde is the top-level project), ``SONDE_WERROR``, ``SONDE_LOGF_MAX`` and
   ``SONDE_PATH_MAX``.

.. req:: Hosted and bare-metal builds of sonde
   :id: REQ_SONDE_TARGET
   :status: implemented
   :component: sonde
   :satisfies: STK_DEVICE_IF, STK_LIVE_OBSERVE

   sonde shall build as a hosted library (``SONDE_HOSTED``, on unless cross
   compiling), with the file and memory sinks, and as a bare-metal library without
   them, for Cortex-M (M0 and M4, with a toolchain file) and without exceptions
   and RTTI. The examples ``bare_metal`` (a sketch of a firmware, which only
   compiles) and ``desktop`` (hosted, writes a recording) shall build.
