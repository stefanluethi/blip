Memory limit
============

How much memory the in-memory store of ``blip-kit`` may take, what it drops when
the limit is reached, and how blip shows and sets the limit. The recording, the
files and other stores are not limited (:need:`REQ_MEM_RECORDING`).

The limit
---------

.. req:: The in-memory store has a memory limit
   :id: REQ_MEM_LIMIT
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LONG_RUN
   :rationale: A tool that is left running against a target must not grow until
      the machine or the browser tab runs out of memory.

   The in-memory store shall have a memory limit, 4 GB natively and 2 GB in the browser
   (WebAssembly) unless it is set, where 1 GB is 2\ :sup:`30` bytes. It shall count the memory that its samples and log
   entries take on the heap, the whole blocks and buffers and not only the part in
   use, and a log buffer while it is being copied (no column of samples is copied,
   :need:`REQ_MEM_BLOCKS_NOCOPY`), so that the memory the store really takes
   stays at or below the limit, in the browser as well. When what it holds would
   exceed the limit it shall drop its oldest data and not grow.

.. req:: The store drops in steps
   :id: REQ_MEM_STEP
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LONG_RUN
   :rationale: Dropping at each sample would cost the rate at which the store
      takes data in.

   When a sample would pass the limit, the store shall drop its oldest data so that
   what it counts is at most 90 % of the limit, so that it drops about once for
   each tenth of the limit of new data. What it counts shall not exceed the limit
   at any moment (:need:`REQ_MEM_LIMIT` holds at every moment).

.. req:: The oldest data goes by time, from every trace and log
   :id: REQ_MEM_WINDOW
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LONG_RUN
   :rationale: Views and statistics of several traces are read against each other;
      traces of different spans would give them no common window.

   The store shall drop by time: everything before one time, the same for all
   traces and all logs, so that after a drop every trace and every log covers the
   same window and none holds data from before it. A trace that fills fast shall
   shorten the window of all. Which trace or log has more data shall not change
   the time.

.. req:: What is not dropped
   :id: REQ_MEM_KEPT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LONG_RUN, STK_CONFIDENCE
   :rationale: Only samples and log entries grow without bound; what describes the
      traces is small and a view cannot do without it.

   The store shall drop samples and log entries only. It shall keep the metadata of
   every trace, the traces declared by metadata (:need:`REQ_LIB_STORE_DECLARED`),
   also the traces that have no sample left, the announced actions, the clocks of
   the sources and the latest value of each path.

.. req:: Views, triggers and the cursor stay correct after a drop
   :id: REQ_MEM_CONSISTENT
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LONG_RUN, STK_CONFIDENCE
   :rationale: A drop happens while the user looks at the data; it must not show as
      a stale row, a wrong range or an error.

   After data was dropped, every view, the statistics, a trigger and the time
   cursor shall behave as for a store that never held the dropped data: a view
   shows no sample and no log entry from before the oldest time kept, the log
   table keeps the entries that remain and shows no entry that is gone, the range
   of a trace and the statistics count the samples kept only, a trigger goes on
   from what it has read, and the times of the views and the time cursor do not
   change. Text of a value that no sample holds any more shall not be held, so
   that a long run with ever new texts does not grow.

.. req:: A sample older than the window is dropped
   :id: REQ_MEM_LATE
   :status: implemented
   :component: blip-kit
   :satisfies: STK_LONG_RUN
   :rationale: A source that delivers late must not put data back in front of the
      window that all traces share.

   After the store has dropped data, a sample or a log entry with a time that
   lies before the oldest time dropped to, which arrives later, shall be dropped
   when it arrives, with no notice.

What an application on blip-kit can do
--------------------------------------

.. req:: Set and read the limit and the memory in use
   :id: REQ_MEM_API
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_UI, STK_LONG_RUN
   :rationale: An application with its own settings or its own display of the
      memory needs no more than the store.

   The developer of an application on ``blip-kit`` shall be able to set the limit
   of the in-memory store at any time, to read it, to read the memory the store
   counts against it, and to read whether and before which time it dropped data.
   Setting a lower limit shall drop at once what exceeds it. Clearing the data
   shall reset the memory count and the time dropped to, and clearing or
   resetting the store shall keep the limit.

.. req:: A store tells its memory
   :id: REQ_MEM_REPORT
   :status: implemented
   :component: blip-kit
   :satisfies: STK_OWN_UI, STK_OWN_DATA
   :rationale: The widget that shows the memory works on any store of an
      application and does not depend on the in-memory one; a store that does not
      know its memory costs the application nothing.

   The ``Store`` trait shall let a store tell the memory it takes, its limit and
   whether it dropped data, the oldest time kept being the start of its time
   span. A store of an application that does not tell it shall keep working and
   tell that it has no memory to report.

.. req:: The recording keeps everything
   :id: REQ_MEM_RECORDING
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_REVIEW, STK_CONFIDENCE
   :rationale: What was dropped from the views must not be lost for the user who
      saves; the recording is the complete copy.

   The recording that the session keeps while recording shall not count against
   the memory limit and shall not be trimmed. What the store dropped shall be in
   the recording, so that a recording saved after data was dropped holds every
   message received since recording began (:need:`REQ_FILE_REENCODE`) and is
   unsaved as before (:need:`REQ_FILE_UNSAVED`).

.. req:: The limit costs the rate nothing
   :id: REQ_MEM_SPEED
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_LIVE_OBSERVE
   :rationale: REQ_LIB_STORE_MEMORY still holds: a limit that is not reached must
      not slow the store.

   With a limit well above what it holds, the in-memory store shall take in
   samples at a rate, while recording and while not recording, for single samples
   and for blocks, and a plot of tens of millions of samples shall have a frame
   time, within 10 % of what they were before the limit. In a run in which the store
   drops data, the rate of taking in samples shall stay within 10 % of the rate of
   the same run without a limit.

.. req:: Opening a recording larger than the limit loads its end
   :id: REQ_MEM_OPEN_NEWEST
   :status: implemented
   :component: blip, blip-kit
   :satisfies: STK_LONG_RUN, STK_REVIEW
   :rationale: A recording larger than the memory must still open, with what the
      user most likely looks for, the end.

   Opening a recording larger than the memory limit shall read the whole file and
   keep in the store only its newest part that fits the limit, as the store does for
   live data, with the gauge showing the time kept since. Saving it again shall
   write the whole file (:need:`REQ_FILE_REOPEN`). The limit of the application
   shall apply to a recording that is being opened as it does to the store the
   views show.

.. req:: Opening such a recording is told
   :id: REQ_MEM_OPEN_NOTICE
   :status: implemented
   :component: blip
   :satisfies: STK_CONFIDENCE
   :rationale: The gauge shows that data was dropped; a user who opens a file
      expects all of it and should be told at once.

   When data of a recording that is being opened was dropped because it exceeds the
   limit, blip shall show a warning notice (:need:`REQ_APP_NOTICES`), once for that
   opening, that says "Only the newest part fits the memory limit: shown from 12:03:04.", with
   the oldest time kept as ``HH:MM:SS``. A recording that fits shall open with no
   such notice.

.. req:: blip-mcp holds its data within the default limit
   :id: REQ_MEM_MCP
   :status: implemented
   :component: blip-mcp
   :satisfies: STK_AGENT, STK_LONG_RUN
   :rationale: A server left running for an agent must not grow without bound; no
      option is needed for a limit that the default gives.

   ``blip-mcp`` shall hold its data in the in-memory store with the default limit
   (:need:`REQ_MEM_LIMIT`), also the data of a recording that the tool
   ``open_recording`` reads, and shall have no option to set the limit.

The setting in blip
-------------------

.. req:: The memory limit is a setting
   :id: REQ_MEM_SETTING
   :status: implemented
   :component: blip
   :priority: high
   :satisfies: STK_LONG_RUN, STK_ZERO_INSTALL
   :rationale: How much memory blip may take depends on the machine, not on the
      layout, so a preset does not carry it.

   blip shall have a setting for the memory limit of its store, 4 GB by default natively
   and 2 GB in the browser, the default of the in-memory store. blip shall save it with the state of the
   application, as the theme, across restarts, and not in the presets or their
   files; a state saved before the setting existed shall load with the default.
   A change shall apply to the store of the running application at once.

.. req:: The sizes to choose from
   :id: REQ_MEM_SIZES
   :status: implemented
   :component: blip
   :satisfies: STK_LONG_RUN, STK_ZERO_INSTALL
   :rationale: A browser addresses 4 GB at most (WebAssembly with 32-bit
      addresses), so larger sizes there would only end in a crash.

   blip shall offer the limits 1, 2, 4, 8 and 16 GB natively and 1, 2 and 4 GB in
   the browser. Choosing a size shall apply at once; choosing a lower one shall
   drop at once what exceeds it, without asking, as the recording keeps it
   (:need:`REQ_MEM_RECORDING`).

The gauge
---------

.. req:: A gauge of the memory in use
   :id: REQ_MEM_GAUGE
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_CONFIDENCE, STK_OWN_UI
   :rationale: Data that goes from the views without a sign looks like data that
      never arrived.

   ``blip-kit`` shall provide a widget, for any application on the kit, that shows
   the memory a store takes against its limit as a bar and as the text ``used /
   limit``, both in the unit of the limit: the used with one decimal and the limit
   as an integer, such as ``0.6 / 2 GB`` and ``1.9 / 2 GB``, or with one decimal when
   it is not a whole number of GB (``0.6 / 1.5 GB``); for a limit under 1 GB
   in MB, both as integers, such as ``312 / 512 MB``. It shall show the count of
   the store (:need:`REQ_MEM_REPORT`) of what its samples and log entries take, not
   the memory of the process, shall show the default limit, ``0.0 / 4 GB`` natively and
   ``0.0 / 2 GB`` in the browser, while the store holds no data, and shall show nothing for a store that tells no memory.

.. req:: The gauge tells that data was dropped
   :id: REQ_MEM_GAUGE_DROPPED
   :status: implemented
   :component: blip-kit
   :priority: high
   :satisfies: STK_CONFIDENCE
   :rationale: The user shall see that the views no longer reach back to the start,
      and how far they do.

   From the first drop of data until the data is cleared the gauge shall add "Kept
   since" and the oldest time kept to its text, as the ruler of the timeline shows
   times (``HH:MM:SS``, ``Kept since 17:12:03``). Its hover text shall say "Memory
   in use by the samples and logs, of a limit of 2 GB." and, once data was dropped,
   add "Data before 17:12:03.412 was dropped to stay within it.", the time with
   milliseconds and the limit in the unit of the limit. The gauge shall look the
   same when it drops as when it does not, and shall use no warning colour.

.. req:: The look of the gauge
   :id: REQ_MEM_GAUGE_LOOK
   :status: implemented
   :component: blip-kit
   :satisfies: STK_CONFIDENCE
   :rationale: Dropping is the limit at work and not a problem, so the gauge is
      quiet as the other chips of the bar are (design/DESIGN.md).

   The gauge shall be a chip as the connections chip of blip is: filled
   ``control``, ``hover`` under the pointer and ``selected`` while its popup is
   open, with the rounding of a control and 24 high. Inside, a bar 40 wide and 4
   high with a radius of 2, its track ``hover`` and its used part ``text_weak``, and
   the text in the monospace font at size 12 in ``text_weak``, with digits of equal
   width so that the chip keeps its width while the number changes. The bar shall
   not change its colour near the limit or while data is dropped. Where the chip
   has no room for the text, it shall show the bar only, 56 wide.

.. req:: The popup of the gauge
   :id: REQ_MEM_GAUGE_POPUP
   :status: implemented
   :component: blip-kit, blip
   :satisfies: STK_CONFIDENCE, STK_LONG_RUN
   :rationale: The place where the user sees the limit is the place where they
      change it.

   Clicking the gauge shall open a popup below it, aligned to its right edge and
   300 wide, with these rows: "1.9 GB of 2 GB in use", with the numbers as in the
   text of the gauge; the bar over the full width, 6 high with a radius of 3; the
   label "Limit" in ``text_weak`` and a segmented control of the sizes the
   application gives it, the current limit chosen; and a hint that says "When it is
   full, the oldest data goes from the views; a saved recording keeps it." or, once
   data was dropped, "Data before 17:12:03.412 was dropped from the views; a saved
   recording keeps it.". Choosing a size shall give the application that size.

.. req:: The gauge in the status area of blip
   :id: REQ_MEM_CHIP
   :status: implemented
   :component: blip
   :satisfies: STK_CONFIDENCE
   :rationale: The memory is a state of the whole application, like the connections,
      and shall be in view whatever the layout.

   blip shall show the gauge always, also with no data, in the status area at the
   right end of the menu bar, left of the connections chip and a medium gap
   (``GAP_MEDIUM``) from it. It shall give the gauge the sizes of
   :need:`REQ_MEM_SIZES` and apply the one the user chooses as the setting
   (:need:`REQ_MEM_SETTING`).
