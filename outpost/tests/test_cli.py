"""Tests of the blip-outpost command: its address and options, how it ends, and the
options of the protobuf command. The commands run as processes, as a user starts them."""

import asyncio
import contextlib
import gzip
import signal
import socket
import subprocess
import sys
import time
from pathlib import Path
from typing import AsyncIterator, List

import cbor2
import pytest
import websockets
from websockets.asyncio.server import serve

from blip_outpost.proto import Message
from blip_outpost.recording import RecordingWriter, read_frames

from blip_client import free_port, messages_until
from test_protobuf import PROTOS, schema, up  # noqa: F401  (the schema is a fixture)

BATTERY = {"t_ns": 1_000, "voltage_mv": 8000}
UPLINK = ["--uplink", "test.link.Up"]


def arguments(command: str, tmp_path: Path) -> List[str]:
    """What the command needs besides the options of the server, with nothing to serve."""
    if command == "protobuf":
        return [command, "ws://127.0.0.1:9/robby", "--proto", str(PROTOS / "test_link.proto"), *UPLINK]
    if command == "replay":
        recording = RecordingWriter(tmp_path / "in.blip")
        recording.write(Message.create_value("speed", 1, timestamp_ns=1_000).encode_cbor())
        recording.close()
        return [command, str(tmp_path / "in.blip")]
    return [command, "127.0.0.1", "9"]


@contextlib.asynccontextmanager
async def running(*args: str) -> AsyncIterator[asyncio.subprocess.Process]:
    """The blip-outpost command with `args`, killed if it still runs afterwards."""
    process = await asyncio.create_subprocess_exec(
        sys.executable, "-m", "blip_outpost.main", *args, stderr=subprocess.PIPE
    )
    try:
        yield process
    finally:
        if process.returncode is None:
            process.kill()
        await process.wait()


async def connect_blip(port: int, path: str = "/ws/outpost", host: str = "127.0.0.1"):
    """Connects as blip does, once the command serves."""
    deadline = time.monotonic() + 15
    while True:
        try:
            return await websockets.connect(f"ws://{host}:{port}{path}")
        except OSError:
            if time.monotonic() > deadline:
                raise
            await asyncio.sleep(0.1)


@pytest.mark.parametrize("command", ["tcp", "udp", "protobuf", "replay"])
async def test_each_command_serves_blip_at_the_default_address(command, tmp_path):
    # verifies REQ_OUTPOST_CLI
    async with running(*arguments(command, tmp_path)):
        await (await connect_blip(3000)).close()


@pytest.mark.parametrize("command", ["tcp", "udp", "protobuf", "replay"])
async def test_the_ws_options_set_where_the_command_serves(command, tmp_path):
    # verifies REQ_OUTPOST_CLI
    port = free_port()
    options = ["--ws-host", "127.0.0.2", "--ws-port", str(port), "--ws-path", "/ws/test"]
    async with running(*arguments(command, tmp_path), *options):
        await (await connect_blip(port, "/ws/test", "127.0.0.2")).close()
        wrong = await connect_blip(port, "/ws/outpost", "127.0.0.2")
        with pytest.raises(websockets.ConnectionClosed):
            await wrong.recv()
        with pytest.raises(OSError):
            await websockets.connect(f"ws://127.0.0.1:{port}/ws/test")


async def test_record_writes_what_blip_received_to_a_recording(tmp_path):
    # verifies REQ_OUTPOST_CLI
    port = free_port()
    copy = tmp_path / "copy.blip"
    async with running(*arguments("replay", tmp_path), "--ws-port", str(port), "--record", str(copy)) as process:
        blip = await connect_blip(port)
        sample = (await messages_until(blip, "Sample"))[-1]["Sample"]
        process.send_signal(signal.SIGINT)
        await asyncio.wait_for(process.wait(), 10)
    assert sample["value"] == 1
    # finished: gzip raises on a file that is cut off
    gzip.decompress(copy.read_bytes())
    assert [cbor2.loads(frame)["Sample"]["value"] for frame in read_frames(copy)] == [1]


@pytest.mark.parametrize("sig", [signal.SIGINT, signal.SIGTERM])
async def test_a_signal_ends_the_command_with_status_0(sig, tmp_path):
    # verifies REQ_OUTPOST_CLI
    port = free_port()
    async with running(*arguments("tcp", tmp_path), "--ws-port", str(port)) as process:
        await (await connect_blip(port)).close()
        process.send_signal(sig)
        assert await asyncio.wait_for(process.wait(), 10) == 0


@pytest.mark.parametrize("options, debug", [(["-v"], True), ([], False)])
async def test_dash_v_prints_debug_output(options, debug, tmp_path):
    # verifies REQ_OUTPOST_CLI
    port = free_port()
    async with running(*arguments("tcp", tmp_path), "--ws-port", str(port), *options) as process:
        await (await connect_blip(port)).close()
        process.send_signal(signal.SIGINT)
        stderr = (await process.stderr.read()).decode()
    assert ("[DEBUG]" in stderr) == debug


def run_to_the_end(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, "-m", "blip_outpost.main", *args], capture_output=True, text=True, timeout=30)


def test_a_port_in_use_ends_the_command_with_status_1_and_the_error(tmp_path):
    # verifies REQ_OUTPOST_CLI
    with socket.socket() as taken:
        taken.bind(("127.0.0.1", 0))
        taken.listen()
        port = taken.getsockname()[1]
        result = run_to_the_end(*arguments("tcp", tmp_path), "--ws-port", str(port))
    assert result.returncode == 1
    assert "Stopped" in result.stderr and "address already in use" in result.stderr


def test_a_schema_that_does_not_load_ends_the_command_with_status_1_and_the_error(tmp_path):
    # verifies REQ_OUTPOST_CLI
    bad = tmp_path / "bad.proto"
    bad.write_text('syntax = "proto3"; message M { nonsense }\n')
    result = run_to_the_end("protobuf", "ws://127.0.0.1:9/robby", "--proto", str(bad), *UPLINK)
    assert result.returncode == 1
    assert "Error: protoc failed" in result.stderr


@pytest.mark.parametrize("content, options, status, error", [
    # of a script that was killed as it started
    (b"", [], 1, "in.blip is not a blip recording"),
    (None, ["--speed", "0"], 2, "0.0 is not in the range x>0"),
])
def test_a_replay_that_cannot_start_ends_with_the_error(tmp_path, content, options, status, error):
    # verifies REQ_OUTPOST_CLI
    command = arguments("replay", tmp_path)
    if content is not None:
        (tmp_path / "in.blip").write_bytes(content)
    # at a port in use, so that it ends in any case
    with socket.create_server(("127.0.0.1", 0)) as taken:
        result = run_to_the_end(*command, *options, "--ws-port", str(taken.getsockname()[1]))
    assert result.returncode == status
    assert "Error: " in result.stderr and error in result.stderr
    assert "Traceback" not in result.stderr


# The options of the protobuf command


def protobuf_options(tmp_path: Path, port: int, target: int, *more: str) -> List[str]:
    """The command with the schema of the tests, which imports test_link.proto by -I."""
    wrapper = tmp_path / "wrapper.proto"
    wrapper.write_text('syntax = "proto3"; package wrapper; import "test_link.proto";\n')
    return ["protobuf", f"ws://127.0.0.1:{target}/robby", "--proto", str(wrapper), "-I", str(PROTOS), *UPLINK,
            "--ws-port", str(port), *more]


def target_serving(schema, port: int, answers: bool = True, sends: bool = True):
    """A protobuf target: it sends a battery message every 0.1 s, answers invocations if
    it `answers`, and counts its connections."""
    connections: List[int] = []
    result_type = schema.message_class("test.link.Result")

    async def handler(ws):
        connections.append(1)

        async def send() -> None:
            seq = 0
            while sends:
                battery = schema.message_class("test.link.Battery")(**BATTERY)
                await ws.send(up(schema, seq=seq, battery=battery))
                seq += 1
                await asyncio.sleep(0.1)

        sender = asyncio.create_task(send())
        try:
            async for frame in ws:
                if answers:
                    down = schema.message_class("test.link.Down").FromString(frame)
                    await ws.send(up(schema, seq=99, result=result_type(id=down.invoke.id)))
        except websockets.ConnectionClosed:
            pass  # the command was killed
        finally:
            sender.cancel()

    return serve(handler, "127.0.0.1", port), connections


async def invoke(blip, id: int = 5) -> dict:
    await blip.send(cbor2.dumps({"Invoke": {"id": id, "path": "motor/speed", "args": {"rpm": 5}}}))
    return (await messages_until(blip, "ActionResult"))[-1]["ActionResult"]


async def test_proto_include_uplink_and_downlink_bring_the_traces_and_the_actions(schema, tmp_path):
    # verifies REQ_OUTPOST_PROTOBUF_OPTIONS
    port, target = free_port(), free_port()
    server, _ = target_serving(schema, target)
    async with server, running(*protobuf_options(tmp_path, port, target, "--downlink", "test.link.Down")):
        blip = await connect_blip(port)
        messages = await messages_until(blip, "Sample", 3)
        voltage = [m["Sample"]["value"] for m in messages if m.get("Sample", {}).get("path") == "battery/voltage"]
        assert voltage[0] == pytest.approx(8.0)
        actions = [m["Actions"] for m in messages if "Actions" in m][-1]
        assert [a["path"] for a in actions] == ["motor/speed", "mode"]
        assert await invoke(blip) == {"id": 5, "result": {"Ok": None}}


async def test_without_downlink_no_actions_are_offered(schema, tmp_path):
    # verifies REQ_OUTPOST_PROTOBUF_OPTIONS
    port, target = free_port(), free_port()
    server, _ = target_serving(schema, target)
    async with server, running(*protobuf_options(tmp_path, port, target)):
        blip = await connect_blip(port)
        messages = await messages_until(blip, "Sample", 3)
        assert not any("Actions" in m for m in messages)
        assert (await invoke(blip))["result"] != {"Ok": None}


async def test_timeout_is_the_wait_for_the_answer_to_an_action(schema, tmp_path):
    # verifies REQ_OUTPOST_PROTOBUF_OPTIONS
    port, target = free_port(), free_port()
    server, _ = target_serving(schema, target, answers=False)
    options = ("--downlink", "test.link.Down", "--timeout", "0.2")
    async with server, running(*protobuf_options(tmp_path, port, target, *options)):
        blip = await connect_blip(port)
        await messages_until(blip, "Sample")
        started = time.monotonic()
        result = await invoke(blip)
        # the default is 1 s
        assert "no answer" in result["result"]["Err"]
        assert time.monotonic() - started < 0.8


async def test_idle_timeout_is_the_silence_after_which_the_target_is_connected_again(schema, tmp_path):
    # verifies REQ_OUTPOST_PROTOBUF_OPTIONS
    port, target = free_port(), free_port()
    server, connections = target_serving(schema, target, sends=False)
    async with server, running(*protobuf_options(tmp_path, port, target, "--idle-timeout", "0.3")):
        # 0.3 s of silence and the 3 s before connecting again, the default is 5 s of silence
        for _ in range(60):
            if len(connections) >= 2:
                break
            await asyncio.sleep(0.1)
        assert len(connections) >= 2
