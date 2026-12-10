Sonde
=====

Tests of the requirements in :doc:`/requirements/system/sonde`.

.. test:: sonde sends a Hello
   :id: TEST_SONDE_HELLO
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_HELLO

   ``sonde/tests/test_hello.cpp`` (all cases) and ``sonde/tests/test_file_sink.cpp``
   ("a file sink writes a recording") -- checks that a queue given a ``Hello``
   sends it once, before its first message of any kind, with or without a sink,
   with the given name and clock (left out when empty or unknown) and the sender
   ``sonde 1.0.0``, that a queue without one sends the default ``Hello`` (version
   and sender only), that a ``Hello`` too large for a batch is dropped once, and
   that a recording begins with it. ``proto/tests/sonde.rs`` decodes it from the
   fixture.

.. test:: sonde sends metadata
   :id: TEST_SONDE_METADATA
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_METADATA

   ``sonde/tests/test_encoding.cpp`` ("trace metadata leaves out what is not declared",
   "a unit is trace metadata"), ``sonde/tests/test_tracer.cpp`` ("a tracer sends
   metadata below its name") -- checks the encoded ``TraceMetadata`` with the
   path and each of unit, description, labels (negative and wide values, in
   order) and range (as floats), that undeclared ones are left out and that a
   tracer joins the path. ``proto/tests/sonde.rs`` decodes the fixture's
   metadata.

.. test:: sonde sends blocks of samples
   :id: TEST_SONDE_SAMPLES
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_SAMPLES

   ``sonde/tests/test_encoding.cpp`` ("samples at a period", "samples at
   timestamps", "samples need as many timestamps as values"),
   ``sonde/tests/test_tracer.cpp`` ("a tracer sends samples below its name") and
   ``sonde/tests/test_batches.cpp`` ("a block larger than a batch is dropped")
   -- checks that a block with a period and one with timestamps encode as one
   ``Samples`` with exactly one of them, from C arrays, ``std::array``, ``Span``
   and ``array()``, also empty and with null values, that unequal lengths are
   ``Invalid`` and nothing is sent, that a tracer joins the path and that a block
   larger than a batch is dropped as ``TooLarge``; proto decodes the fixture's
   blocks.

.. test:: sonde keeps messages in storage of the application
   :id: TEST_SONDE_STORAGE
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_STORAGE

   ``sonde/tests/test_batches.cpp`` ("a message takes the expected bytes", "a message
   that does not fit goes to the next batch", "a message as large as a batch fits")
   and the ``constexpr`` queues and tracers of ``test_batches.cpp`` and
   ``test_tracer.cpp`` (static tracers and children of dynamic ones, also with the
   default clock), "a static child sends with the queue of its parent" -- checks
   that messages fill the batches of the given size and number, and that a queue
   and its tracers are constant-initialized (the build fails otherwise).

.. test:: sonde hands over the batches
   :id: TEST_SONDE_HANDOVER
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_HANDOVER

   ``sonde/tests/test_batches.cpp`` ("batches are ready on commit", "the consumer
   requests a commit", "the indices wrap around", "a sink takes the batches"),
   ``sonde/tests/test_threads.cpp`` ("a producer and a consumer on two threads") --
   checks that a batch is taken once committed, stays the same until released, that
   a requested commit is done at the next message or commit, that the indices wrap
   around, that with a sink each ready batch is written and nothing is left to take,
   and that a producer and a consumer on two threads lose and repeat nothing (run
   under ThreadSanitizer by the job ``test`` of ``.github/workflows/sonde.yml``). The
   lock-free atomics are a ``static_assert`` of the header.

.. test:: sonde does not block
   :id: TEST_SONDE_DROP
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_DROP

   ``sonde/tests/test_batches.cpp`` ("a message that does not fit goes to the next
   batch", "a message larger than a batch is dropped", "the messages of a batch the
   sink fails to take are dropped", "a message that encodes differently in the next
   batch is checked again"), ``sonde/tests/test_encoding.cpp`` ("wrong counts are
   invalid and leave the batch unchanged"), ``sonde/tests/test_threads.cpp`` --
   checks the status ``Full``, ``TooLarge``, ``SinkError`` and ``Invalid``, that
   ``dropped()`` counts the dropped messages and that the producer
   never waits for the consumer.

.. test:: sonde timestamps with a clock
   :id: TEST_SONDE_CLOCK
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_CLOCK

   ``sonde/tests/test_encoding.cpp`` ("timestamps come from the clock", "logs have no
   component and leave out an empty path": no clock gives 0, an explicit timestamp
   is kept), ``sonde/tests/test_tracer.cpp`` and ``sonde/tests/test_batches.cpp``
   ("the clock is not read for a message without a batch") check the clock the
   user gives, no clock and explicit timestamps. ``sonde/tests/test_encoding.cpp``
   ("a hosted queue without a clock timestamps with the system clock") checks that
   the timestamp of a queue without a clock argument lies between two readings of
   *std::chrono::system_clock* since the Unix epoch, and the project of
   ``sonde/tests/project`` (ctest *a_project_adds_sonde_with_add_subdirectory*)
   asserts at compile time that a build without ``SONDE_HOSTED`` has no default
   clock (``default_clock()`` is ``nullptr``).

.. test:: sonde tracers
   :id: TEST_SONDE_TRACER
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_TRACER

   ``sonde/tests/test_tracer.cpp`` ("a tracer sends values and units below its name",
   "a tracer without a name sends the paths as they are", "a child is below its
   parent", "a tracer logs at its name, without a component", "a tracer sends
   metadata below its name", "a path longer than SONDE_PATH_MAX is dropped as too
   large", "a static child sends with the queue of its parent") -- checks that a
   tracer and its children join the path of what they send and of their logs, with
   the level shortcuts, and that a path of 97 bytes is dropped as ``TooLarge`` where
   one of 96 bytes is sent.

.. test:: sonde formatted logs
   :id: TEST_SONDE_LOGF
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_LOGF

   ``sonde/tests/test_encoding.cpp`` ("logf formats into a message", "logf cuts off
   long messages before a UTF-8 sequence", "logs have no component and leave out an
   empty path") and ``sonde/tests/test_tracer.cpp`` ("a tracer logs at its name,
   without a component") -- checks that ``logf`` equals ``log`` of the formatted
   text, with and without a path and from a tracer, that a message is cut to 127
   bytes and before a UTF-8 sequence it would cut, and the path of a log.

.. test:: sonde traces types
   :id: TEST_SONDE_TYPES
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_TYPES

   ``sonde/tests/test_encoding.cpp`` ("null", "integers take the major type of their
   sign", "bools", "floats take the shortest width that keeps the value",
   "strings", "arrays", "records keep the order of their fields", "user types
   encode with an encode function next to them") -- checks the encoding of each
   kind of value, of C arrays, ``std::array``, ``Span``, ``optional``, nested
   records and arrays, and of a user type through its ``encode``, also in an array
   and in an ``optional``.

.. test:: sonde sinks
   :id: TEST_SONDE_SINKS
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_SINKS

   ``sonde/tests/test_file_sink.cpp`` ("a file sink writes a recording", "the
   recording fixture is what sonde writes", "a file sink that cannot open its
   file fails", "a memory sink clears") -- checks that the file sink creates its
   directory and writes the header and the batches, that a file it cannot open
   is reported by ``is_open()`` and its writes fail, and that the memory sink
   keeps the batches and clears them.

.. test:: sonde builds with CMake
   :id: TEST_SONDE_BUILD
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_BUILD

   The jobs of ``.github/workflows/sonde.yml`` build sonde as the top-level project
   with ``SONDE_WERROR=ON``, run the tests of ``SONDE_BUILD_TESTS`` and build the
   examples, and the tests link the CMake target *sonde::sonde*.
   ``sonde/tests/CMakeLists.txt`` (ctest *a_project_adds_sonde_with_add_subdirectory*)
   builds and runs the project of ``sonde/tests/project``, which adds sonde with
   ``add_subdirectory``, ``SONDE_FETCH_TINYCBOR=OFF``, ``SONDE_LOGF_MAX=16`` and
   ``SONDE_PATH_MAX=8`` -- checks that sonde adds no target of its tests or
   examples, that an application set to C++14 that links *sonde::sonde* compiles as
   C++17, that it gets a compile definition of the project's ``tinycbor`` target
   through *sonde::sonde*, that ``logf`` cuts a message of 20 bytes to 15 and that
   a tracer sends a full path of 8 bytes and drops one of 9 as ``TooLarge``.

.. test:: sonde builds hosted and bare-metal
   :id: TEST_SONDE_TARGET
   :status: implemented
   :component: sonde
   :verifies: REQ_SONDE_TARGET

   ``.github/workflows/sonde.yml`` -- the job ``test`` builds hosted with GCC, clang
   and MSVC; the job ``freestanding`` builds the library and the examples (``desktop`` only
   where hosted) with ``-fno-exceptions -fno-rtti`` and cross-compiled for Cortex-M0 and M4 with
   ``cmake/arm-none-eabi.cmake``, where ``SONDE_HOSTED`` is off.
