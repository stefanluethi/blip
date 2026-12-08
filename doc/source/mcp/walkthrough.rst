Walkthrough with the simulator
==============================

This tour lets an agent test the outpost's simulator: connect, look around,
record, set the motor speed, wait for the speed to rise, read a small window and
leave a layout for you. The arguments are what an agent sends to the tools of
:doc:`/reference/mcp`; the answers are shortened.

.. note::

   Nobody has run this tour against the simulator yet. It is written from the
   code of ``blip-mcp`` and of ``outpost/examples/simulator.py``: the names of the
   traces and actions are the simulator's, the answers show the form the tools
   give, and the numbers in them are made up. Where the real run may differ, the
   text says so.

1. Start the simulator and register blip-mcp
--------------------------------------------

::

   cd outpost
   uv run python examples/simulator.py

Register ``blip-mcp`` with your client, see :doc:`index`; the entry with
``--connect`` would connect at the start, here the agent connects itself.
Then ask the agent, for instance: *Connect to the simulator at
ws://127.0.0.1:3000/ws/outpost, set the motor speed to 3000 rpm, tell me when it
passes 2900 rpm and show me how it got there.*

2. Connect and look
-------------------

``connect`` with ``{"url": "ws://127.0.0.1:3000/ws/outpost"}`` answers when the
connection is open, or fails within 5 s::

   {"name": "outpost"}

The name is the last part of the address. ``list`` with ``{"prefix": "motor"}``
shows what the simulator sends below ``motor`` and the actions announced there
(the other kinds are left out here)::

   {"traces": [
      {"path": "motor.mode", "kind": "int", "samples": 0,
       "labels": {"0": "idle", "1": "accelerating", "2": "running", "3": "braking"}, ...},
      {"path": "motor.speed_rpm", "kind": "int", "samples": 0, "unit": "rpm",
       "expected": [0, 3000]}],
    "logs": [],
    "actions": [
      {"path": "motor/enable", "source": "outpost", ...},
      {"path": "motor/speed", "source": "outpost", "readback": "motor.speed_rpm",
       "params": [{"name": "rpm", ...}], ...}],
    "notes": ["Nothing is recorded: call `record` with `on: true` first, ..."]}

The traces have no samples yet and the note says why: the data is kept only while
recording. A trace that the target only declared with metadata has no ``kind``. The exact spelling of ``kind`` and of the fields of an action is that
of blip's protocol, see :doc:`/reference/protocol`.

3. Record
---------

``record`` with ``{"on": true}`` answers ``{"recording": true}``. It clears what
was collected before; there is nothing yet.

4. Carry out an action
----------------------

``invoke`` with ``{"action": "motor/speed", "args": {"rpm": 3000}}`` sends the
invocation and answers with what the target says, within 5 s by default::

   {"outcome": "accepted"}

``imu/calibrate`` asks for confirmation: ``invoke`` refuses it until the call has
``"confirmed": true``, and the refusal says so. If the motor were disabled, the
simulator would reject ``motor/speed``: the answer is ``{"outcome": "rejected",
"reason": "the motor is disabled, enable it first"}``.

5. Wait for the speed to rise
-----------------------------

.. code-block:: json

   {"condition": {"crosses": {"path": "motor.speed_rpm", "level": 2900, "edge": "rising"}},
    "timeout_s": 30, "before_s": 3, "max_points": 40}

The motor follows its setpoint with a time constant of 0.8 s, so it should pass
2900 rpm about two seconds after the invocation. The answer holds the time of the
hit and the 3 s of the trace before it, thinned to at most 40 points::

   {"hit": true, "t": 14.62,
    "window": {"path": "motor.speed_rpm", "samples": 61, "thinned": true,
               "points": [[11.62, 1500], ..., [14.62, 2903]]}}

A wait watches the data that arrives **after the call**. If the client is slower
than two seconds between ``invoke`` and ``wait``, the speed has passed the level
already and the wait times out with ``{"hit": false}``. The data is not lost, as
it is kept: read it with ``read_trace``, or wait for a condition that stays true,
as ``equals`` does when the latest value holds the state already. This is the
step most likely to need another try on a real run.

6. Read a small window
----------------------

``read_trace`` with ``{"path": "motor.mode", "from": 14, "to": 20}`` gives the
changes of a state, here with labels::

   {"path": "motor.mode", "samples": 120,
    "changes": [[14.0, "accelerating"], [15.2, "running"]], "more": false}

``read_logs`` with ``{"paths": ["log/motor"], "from": 14, "pattern": "speed"}``
gives the log records of the motor that mention the speed::

   {"records": [{"t": 14.03, "path": "log/motor", "level": "info",
                 "message": "speed setpoint changed to 3000 rpm"}]}

7. Save the run and a layout
----------------------------

``record`` with ``{"on": false, "path": "/tmp/simulator-run.blip"}`` stops and
saves the recording on the machine of ``blip-mcp``::

   {"recording": false, "messages": 4210, "path": "/tmp/simulator-run.blip"}

``write_layout`` with the views the agent found worth showing:

.. code-block:: json

   {"path": "/tmp/simulator-run.json", "preset": "Motor speed test",
    "views": [
      {"type": "plot", "name": "Speed", "paths": ["motor.speed_rpm"]},
      {"type": "states", "paths": ["motor.mode"]},
      {"type": "logs", "paths": ["log/motor"]}],
    "arrange": "rows"}

answers ``{"path": "/tmp/simulator-run.json", "preset": "Motor speed test"}``. The
file is a presets file with the connection to the simulator, see
:doc:`/reference/files`.

8. Look at it in blip
---------------------

On the machine that holds the two files::

   cargo run --release -p blip -- --layout /tmp/simulator-run.json --recording /tmp/simulator-run.blip

blip opens with the preset *Motor speed test* active and the recording in it: a
plot of the speed, the states of the mode and the log of the motor. If blip holds
an unsaved recording, it asks before it replaces it, as Open does. Over HTTP the
files are on the host of ``blip-mcp``: copy them first, see :doc:`index`.
