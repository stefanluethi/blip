"""Tests of the outpost as a script uses it: serving from a thread, sending from any
thread, and what blips connecting later get."""

import asyncio
import gzip
import signal
import socket
import subprocess
import sys
import threading
import time
from typing import List

import cbor2
import pytest

import blip_outpost
import blip_outpost.outpost as outpost_module
from blip_outpost import Outpost
from blip_outpost.proto import Message
from blip_outpost.recording import read_frames

from blip_client import connect, connect_stalled, free_port, messages_until, receive


def test_a_started_outpost_serves_from_its_own_thread():
    # verifies REQ_OUTPOST_PROTOCOL, REQ_OUTPOST_SERVE, REQ_OUTPOST_WAIT_CLIENT
    outpost = Outpost(port=3970).start()
    try:
        assert outpost.serving
        with pytest.raises(RuntimeError, match="serves already"):
            outpost.start()

        async def blip() -> List[dict]:
            async with connect(3970) as ws:
                # sent from this thread while blip is connected
                assert await asyncio.to_thread(outpost.wait_for_client, 2.0)
                await asyncio.to_thread(send_from_another_thread, outpost)
                return await messages_until(ws, "Sample", 100)

        values = [m["Sample"]["value"] for m in asyncio.run(blip()) if "Sample" in m]
        # in the order they were sent
        assert values == list(range(100))
    finally:
        outpost.stop()
    assert not outpost.serving
    assert not outpost.wait_for_client(0.0)


def test_sends_from_other_threads_go_on_after_a_flush_was_lost():
    # verifies REQ_OUTPOST_PROTOCOL
    outpost = Outpost(port=3982)
    # the outpost stopped as another thread handed a message over: the loop is closed
    loop = asyncio.new_event_loop()
    loop.close()
    outpost._schedule_flush(loop)
    assert not outpost._flush_scheduled
    # or the loop ended before it ran the flush
    outpost._flush_scheduled = True
    outpost.start()
    try:

        async def blip() -> List[dict]:
            async with connect(3982) as ws:
                assert await asyncio.to_thread(outpost.wait_for_client, 2.0)
                await asyncio.to_thread(send_from_another_thread, outpost)
                return await messages_until(ws, "Sample", 100)

        values = [m["Sample"]["value"] for m in asyncio.run(blip()) if "Sample" in m]
        assert values == list(range(100))
        outpost._flush_scheduled = True
    finally:
        outpost.stop()
    assert not outpost._flush_scheduled
    assert not outpost._pending


def test_a_script_sending_without_a_pause_leaves_time_for_blip(tmp_path):
    # verifies REQ_OUTPOST_PROTOCOL, REQ_OUTPOST_RECORD
    path = tmp_path / "run.blip"
    outpost = Outpost(port=free_port(), record=path).start()
    sending = True
    sent = 0

    def send() -> None:
        nonlocal sent
        while sending:
            outpost.value("count", sent)
            sent += 1

    async def blip() -> None:
        async with connect(outpost.port) as ws:
            sender.start()
            # more than what fits the queue of a blip, in case the outpost sends that at first
            while (await messages_until(ws, "Sample"))[-1]["Sample"]["value"] < 20_000:
                pass

    sender = threading.Thread(target=send)
    try:
        asyncio.run(blip())
    finally:
        sending = False
        sender.join()
        outpost.stop()
    # and `stop` passed on all that was left, in order
    values = [message["Sample"]["value"] for message in map(cbor2.loads, read_frames(path)) if "Sample" in message]
    assert values == list(range(sent))


async def test_a_blip_does_not_fall_behind_a_thread_that_sends_too_fast(caplog):
    # verifies REQ_OUTPOST_QUEUE
    async with Outpost(port=free_port()) as outpost:
        async with connect(outpost.port) as ws:
            await messages_until(ws, "Hello")
            # more than the queue of a blip holds, passed on before it is sent any
            thread = threading.Thread(target=lambda: [outpost.value("count", i) for i in range(15_000)])
            thread.start()
            thread.join()
            await asyncio.sleep(0.5)
    assert "does not keep up" in caplog.text


async def test_what_the_event_loop_sends_goes_after_what_a_thread_sent_before():
    # verifies REQ_OUTPOST_ACTIONS_CHANGE
    async with Outpost(port=free_port()) as outpost:
        outpost.actions.add("cal", lambda: None)
        async with connect(outpost.port) as ws:
            await messages_until(ws, "Actions")
            thread = threading.Thread(target=outpost.actions.set_enabled, args=(False, "cal"))
            thread.start()
            thread.join()
            outpost.actions.set_enabled(True, "cal")
            announced = [m["Actions"] for m in await messages_until(ws, "Actions", 2) if "Actions" in m]
    assert [actions[0]["enabled"] for actions in announced] == [False, True]


async def test_what_an_action_sent_goes_before_its_result(monkeypatch):
    # verifies REQ_OUTPOST_PROTOCOL
    # a message at a time: more waits when the action returns than is passed on at once
    monkeypatch.setattr(outpost_module, "FLUSH_SEC", 0.0)
    loop = asyncio.get_running_loop()
    async with Outpost(port=free_port()) as outpost:
        @outpost.action("fill")
        def fill() -> None:
            loop.call_soon_threadsafe(time.sleep, 0.3)
            for i in range(2000):
                outpost.value("count", i)

        async with connect(outpost.port) as ws:
            await ws.send(cbor2.dumps({"Invoke": {"id": 1, "path": "fill", "args": {}}}))
            messages = await messages_until(ws, "ActionResult")
    assert sum("Sample" in message for message in messages) == 2000


def send_from_another_thread(outpost: Outpost) -> None:
    for i in range(100):
        outpost.value("count", i)


def test_a_port_in_use_is_reported_by_start():
    # verifies REQ_OUTPOST_SERVE
    first = Outpost(port=3971).start()
    try:
        with pytest.raises(OSError):
            Outpost(port=3971).start()
    finally:
        first.stop()


async def test_units_and_actions_reach_blips_connecting_later():
    # verifies REQ_CTRL_ANNOUNCE, REQ_OUTPOST_METADATA
    outpost = Outpost(port=3972)
    # before serving: the units and the actions are kept, the samples dropped
    outpost.unit("motor/speed_rpm", "rpm")
    outpost.value("motor/speed_rpm", 1)
    outpost.unit("imu.acc", "g")
    outpost.unit("imu.acc", "m/s²")

    @outpost.action("motor/stop")
    def stop() -> None:
        pass

    async with outpost:
        outpost.value("motor/speed_rpm", 2)
        async with connect(3972) as ws:
            first = [cbor2.loads(await receive(ws, 2.0)) for _ in range(4)]
    assert "Hello" in first[0]
    assert first[1:] == [
        {"TraceMetadata": {"path": "motor/speed_rpm", "unit": "rpm"}},
        {"TraceMetadata": {"path": "imu.acc", "unit": "m/s²"}},
        {"Actions": outpost.actions.descriptors()},
    ]


async def test_the_recording_starts_with_the_units_and_actions_sent_before(tmp_path):
    # verifies REQ_OUTPOST_RECORD
    path = tmp_path / "run.blip"
    outpost = Outpost(port=3973, record=path)
    outpost.unit("speed", "rpm")
    outpost.actions.add("stop", lambda: None)
    async with outpost:
        outpost.value("speed", 1500, timestamp_ns=1)
    recorded = [cbor2.loads(frame) for frame in read_frames(path)]
    assert [next(iter(message)) for message in recorded] == ["Hello", "TraceMetadata", "Actions", "Sample"]


async def test_actions_may_change_from_another_thread():
    # verifies REQ_OUTPOST_ACTIONS_CHANGE
    async with Outpost(port=3974) as outpost:
        outpost.actions.add("stop", lambda: None)
        async with connect(3974) as ws:
            await messages_until(ws, "Actions")
            await asyncio.to_thread(outpost.actions.set_enabled, False)
            actions = (await messages_until(ws, "Actions"))[-1]["Actions"]
            assert actions[0]["enabled"] is False


async def test_drain_waits_for_room_from_another_thread():
    # verifies REQ_OUTPOST_DRAIN
    async with Outpost(port=3975, max_queued=10) as outpost:
        # no blip: returns right away
        await asyncio.wait_for(asyncio.to_thread(outpost.drain), 1.0)
        with pytest.raises(RuntimeError, match="drain_async"):
            outpost.drain()
        await asyncio.wait_for(outpost.drain_async(), 1.0)


def test_the_module_functions_use_one_outpost():
    # verifies REQ_OUTPOST_ACTIONS_REGISTER, REQ_OUTPOST_PROTOCOL
    outpost = blip_outpost.get_outpost()
    assert blip_outpost.serve(port=3976) is outpost
    assert outpost.port == 3976

    @blip_outpost.action("test/module")
    def module_action() -> None:
        pass

    class Device:
        @blip_outpost.action("test/device")
        def method(self) -> None:
            pass

    try:
        assert "test/module" in outpost.actions
        assert "test/device" not in outpost.actions
        blip_outpost.register(Device())
        assert "test/device" in outpost.actions
    finally:
        outpost.actions.clear()


def test_stop_finishes_the_recording_of_a_started_outpost(tmp_path):
    # verifies REQ_OUTPOST_RECORD, REQ_OUTPOST_SERVE
    path = tmp_path / "run.blip"
    outpost = Outpost(port=3977, record=path).start()
    # sent right before stopping, still recorded
    outpost.value("speed", 1500)
    outpost.stop()
    assert [next(iter(cbor2.loads(frame))) for frame in read_frames(path)] == ["Hello", "Sample"]


def test_wait_returns_and_stops_the_outpost_when_another_thread_stops_it():
    # verifies REQ_OUTPOST_EXIT
    outpost = Outpost(port=3992).start()
    threading.Timer(0.3, outpost.stop).start()
    started = time.monotonic()
    outpost.wait()
    assert 0.2 < time.monotonic() - started < 3
    assert not outpost.serving


def test_wait_does_not_stop_an_outpost_that_another_thread_started_anew():
    # verifies REQ_OUTPOST_EXIT
    outpost = Outpost(port=free_port()).start()

    def restart() -> None:
        outpost.stop()
        outpost.start()

    threading.Timer(0.1, restart).start()
    outpost.wait()
    try:
        assert outpost.serving
    finally:
        outpost.stop()


SCRIPT = """
import sys
from blip_outpost import Outpost

outpost = Outpost(port={port}, record=sys.argv[1]).start()
outpost.value("speed", 1500)
print("serving", flush=True)
{end}
"""


def run_script(tmp_path, end: str, interrupt: bool) -> tuple[int, str]:
    """Runs a script that serves with a recording and ends with `end`, interrupted with
    Ctrl+C once it serves if `interrupt`. Its exit code and output."""
    path = tmp_path / "run.blip"
    script = SCRIPT.format(port=free_port(), end=end)
    process = subprocess.Popen([sys.executable, "-c", script, str(path)], stdout=subprocess.PIPE, text=True)
    if interrupt:
        assert process.stdout.readline() == "serving\n"
        time.sleep(0.3)  # until it waits
        process.send_signal(signal.SIGINT)
    out, _ = process.communicate(timeout=20)
    return process.returncode, out


@pytest.mark.parametrize("end, interrupt", [
    ('outpost.wait()\nprint("stopped", outpost.serving)', True),
    ("# the script ends here, the outpost still serves", False),
])
def test_wait_on_ctrl_c_and_the_end_of_a_script_finish_the_recording(tmp_path, end, interrupt):
    # verifies REQ_OUTPOST_EXIT, REQ_OUTPOST_RECORD
    code, out = run_script(tmp_path, end, interrupt)
    assert code == 0
    if interrupt:
        # wait returned instead of raising KeyboardInterrupt, and stopped
        assert out.endswith("stopped False\n")
    # finished: gzip raises on a file that is cut off
    gzip.decompress((tmp_path / "run.blip").read_bytes())
    assert [next(iter(cbor2.loads(frame))) for frame in read_frames(tmp_path / "run.blip")] == ["Hello", "Sample"]


@pytest.mark.parametrize("end", [Outpost.wait, Outpost.stop])
def test_an_action_that_stops_the_outpost_leaves_a_finished_recording(tmp_path, end):
    # verifies REQ_OUTPOST_EXIT, REQ_OUTPOST_RECORD
    path = tmp_path / "run.blip"
    outpost = Outpost(port=free_port(), record=path)
    stopping = threading.Event()

    @outpost.action("quit")
    async def quit() -> None:
        outpost.stop()
        stopping.set()

    async def invoke_quit() -> None:
        async with connect(outpost.port) as ws:
            await ws.send(cbor2.dumps({"Invoke": {"id": 1, "path": "quit", "args": {}}}))

    outpost.start()
    outpost.value("speed", 1500)
    # closing takes until this one is gone
    stalled = connect_stalled(outpost.port)
    asyncio.run(invoke_quit())
    assert stopping.wait(2.0)
    threading.Timer(0.5, stalled.close).start()
    # what the script does next, `stop` also at the end of a `with` block or of the program
    end(outpost)
    assert not outpost.serving
    gzip.decompress(path.read_bytes())
    # and it serves again
    outpost.start()
    outpost.stop()


def hello_of(name: str, clock: str = "epoch") -> dict:
    return {"Hello": {"version": 1, "name": name, "clock": clock, "sender": f"blip-outpost {blip_outpost.__version__}"}}


async def test_a_client_gets_a_hello_first():
    # verifies REQ_OUTPOST_HELLO, REQ_PROTO_HELLO
    outpost = Outpost(port=3950)
    outpost.unit("a", "V")
    outpost.actions.add("stop", lambda: None)
    async with outpost:
        async with connect(3950) as ws:
            first = [cbor2.loads(await receive(ws, 2.0)) for _ in range(3)]
    assert first == [
        hello_of(socket.gethostname()),
        {"TraceMetadata": {"path": "a", "unit": "V"}},
        {"Actions": outpost.actions.descriptors()},
    ]


async def first_message(port: int) -> dict:
    async with connect(port) as ws:
        return cbor2.loads(await receive(ws, 2.0))


async def test_name_and_clock_are_settable():
    # verifies REQ_OUTPOST_HELLO
    async with Outpost(port=3951, name="robby", clock="boot") as outpost:
        assert await first_message(3951) == hello_of("robby", "boot")
        outpost.name = "arm"
        assert await first_message(3951) == hello_of("arm", "boot")
        outpost.name = None
        assert await first_message(3951) == hello_of(socket.gethostname(), "boot")

    with pytest.raises(ValueError, match="epoch or boot"):
        Outpost(clock="utc")
    outpost = Outpost()
    with pytest.raises(ValueError, match="epoch or boot"):
        outpost.clock = "utc"
    assert outpost.clock == "epoch"


async def test_the_module_options_set_name_and_clock():
    # verifies REQ_OUTPOST_HELLO
    outpost = blip_outpost.get_outpost()
    try:
        assert blip_outpost.serve(port=3951, name="x", clock="boot") is outpost
        assert (outpost.name, outpost.clock) == ("x", "boot")
        blip_outpost.serve(port=3951)
        assert (outpost.name, outpost.clock) == ("x", "boot")
    finally:
        outpost.name = None
        outpost.clock = "epoch"
        outpost.port = 3000


async def test_a_hello_the_script_sends_replaces_its_own():
    # verifies REQ_OUTPOST_HELLO
    async with Outpost(port=3952) as outpost:
        async with connect(3952) as ws:
            assert "Hello" in cbor2.loads(await receive(ws, 2.0))
            await asyncio.to_thread(outpost.wait_for_client, 2.0)
            outpost.send(Message.create_hello(name="target", clock="boot"))
            assert cbor2.loads(await receive(ws, 2.0)) == {"Hello": {"version": 1, "name": "target", "clock": "boot"}}
        async with connect(3952) as ws:
            assert cbor2.loads(await receive(ws, 2.0)) == {"Hello": {"version": 1, "name": "target", "clock": "boot"}}
            await asyncio.to_thread(outpost.wait_for_client, 2.0)
            outpost.value("marker", 1)
            assert "Sample" in cbor2.loads(await receive(ws, 2.0))
