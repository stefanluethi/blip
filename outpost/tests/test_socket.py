"""Tests for the socket passthrough protocol."""

import asyncio
import socket
import struct

import cbor2
import pytest
import websockets

import blip_outpost.passthrough as socket_protocol
from blip_outpost import ActionError, Outpost
from blip_outpost.passthrough import SocketPassthrough
from blip_outpost.proto import Message
from blip_outpost.recording import RecordingWriter, read_frames
from blip_outpost.replay import Replay

from blip_client import connect, free_port


def messages() -> list[bytes]:
    return [
        Message.create_metadata("speed", "rpm").encode_cbor(),
        Message.create_value("speed", 1500, timestamp_ns=1_000_000).encode_cbor(),
        Message.create_value("imu", {"acc": [0.5, -1.0]}, timestamp_ns=2_000_000).encode_cbor(),
        Message.create_log(1, "started", timestamp_ns=3_000_000, path="log/motor").encode_cbor(),
    ]


class Reads:
    """A stream reader returning the given reads, then the end of the stream."""

    def __init__(self, *reads: bytes) -> None:
        self.reads = list(reads)

    async def read(self, n: int) -> bytes:
        return self.reads.pop(0) if self.reads else b""


def passthrough(**options) -> tuple[SocketPassthrough, list[bytes]]:
    """A passthrough and the frames it sends to blip, as they arrive."""
    frames: list[bytes] = []
    outpost = Outpost()
    outpost._send_frame = frames.append  # type: ignore[method-assign]
    return SocketPassthrough(outpost, **options), frames


async def test_several_messages_of_one_read_are_sent_one_by_one():
    # verifies REQ_OUTPOST_SOCKET
    protocol, frames = passthrough()
    await protocol._forward(Reads(b"".join(messages())))
    assert frames == messages()


async def test_messages_split_over_reads_are_sent_once_complete():
    # verifies REQ_OUTPOST_SOCKET
    protocol, frames = passthrough()
    data = b"".join(messages())
    # within the first message, and within the third
    cuts = [3, len(messages()[0]) + len(messages()[1]) + 5]
    await protocol._forward(Reads(data[:cuts[0]], data[cuts[0]:cuts[1]], data[cuts[1]:]))
    assert frames == messages()


async def test_an_incomplete_message_at_the_end_of_the_stream_is_dropped():
    # verifies REQ_OUTPOST_SOCKET
    protocol, frames = passthrough()
    first, second = messages()[:2]
    await protocol._forward(Reads(first + second[:-1]))
    assert frames == [first]


async def test_undecodable_data_is_dropped_and_later_messages_are_sent():
    # verifies REQ_OUTPOST_SOCKET
    protocol, frames = passthrough()
    first, second = messages()[:2]
    # 0x1c is no CBOR
    await protocol._forward(Reads(bytes.fromhex("1c") + first, second))
    assert frames == [first, second]


def imu(i: int) -> bytes:
    return Message.create_value("imu", {"acc": [0.1 * i, 0.2, 9.8], "n": i}, timestamp_ns=1_000_000 + i).encode_cbor()


async def test_a_damaged_message_loses_no_other(caplog):
    # verifies REQ_OUTPOST_SOCKET
    before, after = messages()[1], messages()[2]
    log = Message.create_log(1, "ab", timestamp_ns=5).encode_cbor()
    # a text cut within a character
    bad_text = log[:-2] + b"\xc3\x28"
    # what a damaged message holds may look like a message or the start of one
    head = cbor2.dumps("Sample")
    for damaged in [
        b"\x1c",
        # the last bytes of a message are whole items of their own: a text, an integer
        cbor2.dumps("speed") + b"\x05",
        bad_text,
        b"\x1c" + cbor2.dumps({"Sample": {"a": 1}}),
        b"\x1c" + cbor2.dumps({"Log": {"timestamp": "now", "level": 1, "message": "x"}}),
        b"\x1c" + cbor2.dumps({"Actions": [1]}),
        b"\x1c" + cbor2.dumps("\u00e1\x66Sample{\"a\": [1, 2, 3]}"),
        b"\x1c" + cbor2.dumps(b"\xa1" + head + b"\xbb" + bytes(3)),
        b"\x1c" + cbor2.dumps(b"\xa1" + head + b"\xa3\x5b" + b"\x7f" * 8),
    ]:
        data = before + damaged + after
        protocol, frames = passthrough()
        protocol._datagram(data, "10.0.0.1")
        assert frames == [before, after], damaged.hex()
        # wherever a read ends
        for cut in range(1, len(data)):
            protocol, frames = passthrough()
            await protocol._forward(Reads(data[:cut], data[cut:]))
            assert frames == [before, after], (damaged.hex(), cut)
    assert "bytes that are no messages" in caplog.text


@pytest.mark.parametrize("size", [100, 4096])
async def test_a_stream_that_lost_bytes_recovers_with_the_next_message(size):
    # verifies REQ_OUTPOST_SOCKET
    sent = [imu(i) for i in range(300)]
    stream = b"".join(sent)
    for lost in range(len(stream) // 3, len(stream) // 3 + len(sent[0])):
        damaged = stream[:lost] + stream[lost + 5:]
        protocol, frames = passthrough()
        await protocol._forward(Reads(*(damaged[i:i + size] for i in range(0, len(damaged), size))))
        # a part of a message, e.g. a text, is not taken for one
        received = [cbor2.loads(frame) for frame in frames]
        assert all(isinstance(message, dict) for message in received), lost
        # the bytes may be the end of one message and the start of the next
        values = [message["Sample"]["value"] for message in received if set(message) == {"Sample"}
                  and set(message["Sample"]) == {"timestamp", "path", "value"}]
        assert sum(cbor2.loads(message)["Sample"]["value"] not in values for message in sent) <= 2, lost


async def test_a_value_like_a_message_stays_in_a_message_split_over_reads():
    # verifies REQ_OUTPOST_SOCKET
    record = {"Log": {"timestamp": 1, "level": 1, "message": "x"}}
    message = Message.create_value("last", {"a": record, "b": record}, timestamp_ns=5).encode_cbor()
    for cut in range(1, len(message)):
        protocol, frames = passthrough()
        await protocol._forward(Reads(message[:cut], message[cut:]))
        assert frames == [message], cut


async def test_a_message_that_does_not_end_is_dropped(monkeypatch):
    # verifies REQ_OUTPOST_SOCKET
    monkeypatch.setattr(socket_protocol, "MAX_PENDING_BYTES", 100)
    protocol, frames = passthrough()
    # a byte string of 2^32 bytes
    await protocol._forward(Reads(bytes.fromhex("5a ffffffff") + bytes(200), messages()[0]))
    assert frames == [messages()[0]]


async def test_several_messages_of_one_datagram_are_sent_one_by_one():
    # verifies REQ_OUTPOST_SOCKET
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    protocol, frames = passthrough(mode="udp", port=port, listen=True)
    task = asyncio.create_task(protocol.run())
    try:
        for _ in range(100):
            if protocol._udp_transport is not None:
                break
            await asyncio.sleep(0.01)
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as target:
            target.sendto(b"".join(messages()), ("127.0.0.1", port))
        for _ in range(100):
            if len(frames) == len(messages()):
                break
            await asyncio.sleep(0.01)
        assert frames == messages()
    finally:
        task.cancel()


async def eventually(condition) -> None:
    """Waits until `condition` holds, for a second at most."""
    for _ in range(100):
        if condition():
            return
        await asyncio.sleep(0.01)
    raise AssertionError("timed out")


async def test_an_invocation_reaches_the_udp_target_that_sent_last():
    # verifies REQ_OUTPOST_SOCKET, REQ_OUTPOST_SOCKET_LISTEN
    port = free_port()
    protocol, frames = passthrough(mode="udp", port=port, listen=True)
    task = asyncio.create_task(protocol.run())
    try:
        await eventually(lambda: protocol._udp_transport is not None)
        with pytest.raises(ActionError, match="not connected"):
            await protocol.invoke("motor/stop", {})
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as target:
            target.settimeout(1)
            target.sendto(messages()[0], ("127.0.0.1", port))
            await eventually(lambda: len(frames) == 1)
            await protocol.invoke("motor/stop", {"now": True})
            request = await asyncio.to_thread(target.recv, 1000)
            invoke = cbor2.loads(request)["Invoke"]
            assert (invoke["path"], invoke["args"]) == ("motor/stop", {"now": True})
            # the socket goes on receiving
            target.sendto(messages()[1], ("127.0.0.1", port))
            await eventually(lambda: len(frames) == 2)
    finally:
        task.cancel()


async def test_an_old_connection_that_ends_leaves_the_actions_to_the_new_one():
    # verifies REQ_OUTPOST_SOCKET, REQ_OUTPOST_SOCKET_LISTEN
    port = free_port()
    protocol, frames = passthrough(port=port, listen=True)
    ended = []
    forward = protocol._forward

    async def spy(*args) -> None:
        await forward(*args)
        ended.append(True)

    protocol._forward = spy  # type: ignore[method-assign]
    task = asyncio.create_task(protocol.run())
    writers = []
    try:
        await asyncio.sleep(0.1)
        for i in range(2):
            reader, writer = await asyncio.open_connection("127.0.0.1", port)
            writers.append(writer)
            writer.write(messages()[i])
            await eventually(lambda: len(frames) == i + 1)
        writers[0].close()
        await eventually(lambda: ended)
        await asyncio.sleep(0.05)
        await protocol.invoke("motor/stop", {})
        assert b"motor/stop" in await asyncio.wait_for(reader.read(1000), 1)
    finally:
        task.cancel()
        for writer in writers:
            writer.close()


@pytest.mark.parametrize("listen", [True, False])
async def test_a_tcp_connection_is_probed_so_that_a_target_that_vanished_is_noticed(listen):
    # verifies REQ_OUTPOST_SOCKET_RETRY
    connected = asyncio.Event()

    async def accept(reader, writer) -> None:
        connected.set()
        await reader.read()
        writer.close()

    port = free_port()
    protocol, _ = passthrough(port=port, listen=listen)
    target = None if listen else await asyncio.start_server(accept, "127.0.0.1", port)
    task = asyncio.create_task(protocol.run())
    writer = None
    try:
        await asyncio.sleep(0.1)
        if listen:
            _, writer = await asyncio.open_connection("127.0.0.1", port)
        await eventually(lambda: protocol.writer is not None)
        sock = protocol.writer.get_extra_info("socket")
        assert sock.getsockopt(socket.SOL_SOCKET, socket.SO_KEEPALIVE)
        if hasattr(socket, "TCP_KEEPIDLE"):
            # the default is two hours
            assert sock.getsockopt(socket.IPPROTO_TCP, socket.TCP_KEEPIDLE) <= 10
        if hasattr(socket, "TCP_USER_TIMEOUT"):
            # the system does not probe while an action is not acknowledged
            assert 0 < sock.getsockopt(socket.IPPROTO_TCP, socket.TCP_USER_TIMEOUT) <= 10_000
    finally:
        task.cancel()
        for opened in (writer, target):
            if opened is not None:
                opened.close()


async def test_a_tcp_connection_that_breaks_is_logged_once(caplog):
    # verifies REQ_OUTPOST_SOCKET_RETRY
    port = free_port()
    protocol, _ = passthrough(port=port, listen=True)
    task = asyncio.create_task(protocol.run())
    try:
        await asyncio.sleep(0.1)
        _, writer = await asyncio.open_connection("127.0.0.1", port)
        await eventually(lambda: protocol.writer is not None)
        # no lingering: closing resets the connection
        linger = struct.pack("ii", 1, 0)
        writer.get_extra_info("socket").setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, linger)
        writer.close()
        await eventually(lambda: protocol.writer is None)
        await asyncio.sleep(0.05)
        errors = [record.getMessage() for record in caplog.records if record.levelname == "ERROR"]
        assert len(errors) == 1 and errors[0].startswith("Error handling TCP client")
    finally:
        task.cancel()


async def test_actions_and_action_results_within_a_batch_are_told_apart(tmp_path):
    # verifies REQ_CTRL_ANNOUNCE, REQ_OUTPOST_SOCKET
    path = tmp_path / "batch.blip"
    actions = Message.create_actions([{"path": "motor/stop", "enabled": True}]).encode_cbor()
    result = Message.create_action_result(7).encode_cbor()
    value, log = messages()[1], messages()[3]

    outpost = Outpost(port=3969, record=path)
    passthrough = SocketPassthrough(outpost)
    async with outpost:
        await passthrough._forward(Reads(value + actions + result + log))
        # kept for clients connecting later, while the result of the target is dropped
        assert outpost._server._actions_frame == actions
    assert list(read_frames(path)) == [value, actions, log]


async def test_invocations_are_forwarded_to_the_target():
    # verifies REQ_OUTPOST_SOCKET
    outpost = Outpost()
    protocol = SocketPassthrough(outpost)
    assert outpost.on_invoke == protocol.invoke


async def test_unexpected_errors_reconnect_instead_of_stopping(monkeypatch):
    # verifies REQ_OUTPOST_SOCKET_RETRY
    attempts = []

    async def open_connection(host, port):
        attempts.append((host, port))
        raise RuntimeError("unexpected")

    monkeypatch.setattr(socket_protocol, "RETRY_DELAY_SEC", 0.01)
    monkeypatch.setattr(asyncio, "open_connection", open_connection)
    task = asyncio.create_task(SocketPassthrough(Outpost(), port=9999).run())
    await asyncio.sleep(0.2)
    try:
        assert not task.done(), "run() ended on an unexpected error"
        assert len(attempts) >= 2
    finally:
        task.cancel()


async def test_failing_udp_endpoints_are_retried(monkeypatch):
    # verifies REQ_OUTPOST_SOCKET_RETRY
    attempts = []
    loop = asyncio.get_running_loop()

    async def create_datagram_endpoint(*args, **kwargs):
        attempts.append(kwargs)
        raise OSError("address in use")

    monkeypatch.setattr(socket_protocol, "RETRY_DELAY_SEC", 0.01)
    monkeypatch.setattr(loop, "create_datagram_endpoint", create_datagram_endpoint)
    task = asyncio.create_task(SocketPassthrough(Outpost(), mode="udp", listen=True).run())
    await asyncio.sleep(0.2)
    try:
        assert not task.done(), "run() ended on a failing endpoint"
        assert len(attempts) >= 2
    finally:
        task.cancel()


async def test_a_target_that_restarts_continues_after_its_time_before():
    # verifies REQ_CONN_TIMELINE
    protocol, frames = passthrough()
    first = Message.create_value("speed", 1, timestamp_ns=5_000_000_000).encode_cbor()
    await protocol._forward(Reads(first))
    # connected again, the uptime started over
    again = Message.create_value("speed", 2, timestamp_ns=1_000_000).encode_cbor()
    await protocol._forward(Reads(again))
    sent = [cbor2.loads(frame) for frame in frames]
    assert frames[0] == first
    times = [m["Sample"]["timestamp"] for m in sent if "Sample" in m]
    assert times[1] > times[0]
    assert any("restarted" in m["Log"]["message"] for m in sent if "Log" in m)


async def test_a_restart_shifts_the_timestamps_of_blocks():
    # verifies REQ_CONN_TIMELINE
    protocol, frames = passthrough()
    first = Message.create_samples("adc", [1, 2], timestamp_ns=5_000_000_000, period_ns=1_000_000).encode_cbor()
    again = Message.create_samples("adc", [1, 2], timestamps_ns=[1_000_000, 1_001_000]).encode_cbor()
    await protocol._forward(Reads(first))
    await protocol._forward(Reads(again))
    sent = [cbor2.loads(frame) for frame in frames]
    assert frames[0] == first
    times = next(m["Samples"]["timestamps"] for m in sent[1:] if "Samples" in m)
    assert 5_000_000_000 < times[0] < 6_000_000_000
    assert times[1] - times[0] == 1000
    assert any("restarted" in m["Log"]["message"] for m in sent if "Log" in m)

    protocol, frames = passthrough()
    again = Message.create_samples("adc", [3, 4], timestamp_ns=1_000_000, period_ns=10).encode_cbor()
    await protocol._forward(Reads(first))
    await protocol._forward(Reads(again))
    block = next(m["Samples"] for m in (cbor2.loads(f) for f in frames[1:]) if "Samples" in m)
    assert 5_000_000_000 < block["timestamp"] < 6_000_000_000
    assert block["period"] == 10
    assert block["values"] == [3, 4]


@pytest.mark.parametrize("times", [
    lambda start: {"timestamp_ns": start, "period_ns": 500_000_000},
    lambda start: {"timestamps_ns": [start + i * 500_000_000 for i in range(4)]},
])
def test_a_block_that_spans_seconds_is_no_restart_and_one_after_a_restart_is_shifted(times):
    # verifies REQ_CONN_TIMELINE
    protocol, frames = passthrough()
    speed = [Message.create_value("speed", i, timestamp_ns=101_500_000_000 + i).encode_cbor() for i in range(2)]
    # sent when its last sample was taken, 1.5 s after the first
    block = Message.create_samples("temp", [1, 2, 3, 4], **times(100_000_000_000)).encode_cbor()
    protocol._datagram(speed[0] + block + speed[1], "10.0.0.1")
    assert frames == [speed[0], block, speed[1]]

    # the uptime starts over
    start = 100_000_000
    protocol._datagram(Message.create_samples("temp", [5, 6, 7, 8], **times(start)).encode_cbor(), "10.0.0.1")
    after = Message.create_value("speed", 9, timestamp_ns=start + 1_600_000_000).encode_cbor()
    protocol._datagram(after, "10.0.0.1")
    clock = protocol.clock("10.0.0.1")
    assert clock.restarts == 1
    shifted, value = [m for m in map(cbor2.loads, frames[3:]) if "Log" not in m]
    assert clock.offset > 101_400_000_000
    assert shifted == cbor2.loads(
        Message.create_samples("temp", [5, 6, 7, 8], **times(start + clock.offset)).encode_cbor())
    assert value["Sample"]["timestamp"] == start + 1_600_000_000 + clock.offset


def test_the_messages_of_a_datagram_are_retimed():
    # verifies REQ_CONN_TIMELINE
    protocol, frames = passthrough()
    late = Message.create_value("speed", 1, timestamp_ns=9_000_000_000).encode_cbor()
    early = Message.create_value("speed", 2, timestamp_ns=1_000).encode_cbor()
    protocol._datagram(late + early, "10.0.0.7")
    times = [cbor2.loads(frame)["Sample"]["timestamp"] for frame in frames if b"Sample" in frame]
    assert times[0] == 9_000_000_000
    assert times[1] > times[0]


def test_each_host_has_a_clock_of_its_own():
    # verifies REQ_CONN_TIMELINE
    protocol, frames = passthrough()
    protocol._datagram(Message.create_value("a", 1, timestamp_ns=9_000_000_000).encode_cbor(), "10.0.0.1")
    protocol._datagram(Message.create_value("b", 2, timestamp_ns=1_000_000).encode_cbor(), "10.0.0.2")
    times = [cbor2.loads(frame)["Sample"]["timestamp"] for frame in frames]
    # no restart: another target with a clock of its own
    assert times == [9_000_000_000, 1_000_000]


def test_what_the_script_sends_untimed_has_the_time_of_the_target():
    # verifies REQ_OUTPOST_UNTIMED
    protocol, frames = passthrough()
    outpost = protocol.outpost
    # before the target sent a timestamp: dropped, not at the time of this computer
    outpost.value("pc/load", 0.5)
    assert frames == []
    protocol._datagram(Message.create_value("speed", 1, timestamp_ns=3_000_000_000).encode_cbor(), "10.0.0.1")
    outpost.value("pc/load", 0.5)
    t = cbor2.loads(frames[-1])["Sample"]["timestamp"]
    assert 3_000_000_000 <= t < 4_000_000_000


def test_what_is_sent_untimed_before_the_first_timestamp_of_the_target_warns_once(caplog):
    # verifies REQ_OUTPOST_UNTIMED
    protocol, frames = passthrough()
    for _ in range(3):
        protocol.outpost.value("pc/load", 0.5)
    assert frames == []
    assert [r.getMessage() for r in caplog.records if r.levelname == "WARNING"] == [
        "Dropping what is sent without a timestamp before the first timestamp of the target"
    ]


@pytest.mark.parametrize("mode", ["tcp", "udp"])
async def test_a_listening_passthrough_receives_the_target_and_does_not_connect(mode, monkeypatch):
    # verifies REQ_OUTPOST_SOCKET_LISTEN
    port = free_port()
    message = Message.create_value("speed", 7, timestamp_ns=1_000).encode_cbor()
    loop = asyncio.get_running_loop()
    open_connection, create_endpoint = asyncio.open_connection, loop.create_datagram_endpoint
    endpoints: list[dict] = []

    async def refuse(*args, **kwargs):
        raise AssertionError("connected to the target")

    async def spy(*args, **kwargs):
        endpoints.append(kwargs)
        return await create_endpoint(*args, **kwargs)

    monkeypatch.setattr(asyncio, "open_connection", refuse)
    monkeypatch.setattr(loop, "create_datagram_endpoint", spy)

    async def target_sends() -> None:
        if mode == "udp":
            with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as target:
                target.sendto(message, ("127.0.0.1", port))
            return
        _, writer = await open_connection("127.0.0.1", port)
        writer.write(message)
        writer.close()

    async with Outpost(port=3991) as outpost:
        running = asyncio.create_task(SocketPassthrough(outpost, mode, "127.0.0.1", port, listen=True).run())
        try:
            async with connect(3991) as blip:
                # until the passthrough listens
                for _ in range(50):
                    try:
                        await target_sends()
                        received = await asyncio.wait_for(blip.recv(), 0.2)
                        break
                    except (OSError, asyncio.TimeoutError):
                        pass
        finally:
            running.cancel()
    assert cbor2.loads(received)["Sample"]["value"] == 7
    assert all("remote_addr" not in kwargs for kwargs in endpoints)


async def test_old_names_of_a_target_are_forwarded_unchanged_and_the_metadata_is_kept():
    # verifies REQ_OUTPOST_HELLO, REQ_PROTO_NAMES
    outpost = Outpost(port=3957, path="/ws/test")
    protocol = SocketPassthrough(outpost)
    old_meta = cbor2.dumps({"ValueMetadata": {"path": "speed", "unit": "rpm"}})
    old_value = cbor2.dumps({"Value": {"timestamp": 1_000_000, "path": "speed", "value": 1500}})
    async with outpost:
        async with websockets.connect("ws://127.0.0.1:3957/ws/test?batch=0") as first:
            await asyncio.sleep(0.1)
            await protocol._forward(Reads(old_meta + old_value))
            assert await asyncio.wait_for(first.recv(), 2.0) == old_meta
            assert await asyncio.wait_for(first.recv(), 2.0) == old_value
            async with websockets.connect("ws://127.0.0.1:3957/ws/test?batch=0") as second:
                assert await asyncio.wait_for(second.recv(), 2.0) == old_meta


async def test_a_restart_shifts_the_timestamps_of_an_old_named_value():
    # verifies REQ_CONN_TIMELINE, REQ_OUTPOST_HELLO, REQ_PROTO_NAMES
    protocol, frames = passthrough()
    first = cbor2.dumps({"Value": {"timestamp": 5_000_000_000, "path": "speed", "value": 1}})
    again = cbor2.dumps({"Value": {"timestamp": 1_000_000, "path": "speed", "value": 2}})
    await protocol._forward(Reads(first))
    await protocol._forward(Reads(again))
    values = [cbor2.loads(frame) for frame in frames]
    values = [m for m in values if "Log" not in m]
    assert all("Value" in m for m in values)
    assert values[1]["Value"]["timestamp"] > values[0]["Value"]["timestamp"]


async def test_the_latest_hello_of_a_target_reaches_blips_connecting_later_and_a_new_one_is_forwarded():
    # verifies REQ_OUTPOST_HELLO
    hello1 = Message.create_hello(name="a", clock="boot", sender="sonde 1.2").encode_cbor()
    hello2 = Message.create_hello(name="b", clock="epoch").encode_cbor()
    outpost = Outpost(port=3953)
    passthrough = SocketPassthrough(outpost)
    url = "ws://127.0.0.1:3953/ws/outpost?batch=0"
    async with outpost:
        async with websockets.connect(url) as a:
            await passthrough._forward(Reads(hello1))
            assert await asyncio.wait_for(a.recv(), 2.0) == hello1
            await passthrough._forward(Reads(hello2))
            assert await asyncio.wait_for(a.recv(), 2.0) == hello2
            async with websockets.connect(url) as b:
                assert await asyncio.wait_for(b.recv(), 2.0) == hello2
                await passthrough._forward(Reads(messages()[1]))
                assert await asyncio.wait_for(b.recv(), 2.0) == messages()[1]


def test_the_passthrough_the_replay_and_the_protobuf_link_send_no_hello_of_their_own(tmp_path):
    # verifies REQ_OUTPOST_HELLO
    path = tmp_path / "tiny.blip"
    writer = RecordingWriter(path)
    writer.write(messages()[1])
    writer.close()
    for make in (lambda outpost: SocketPassthrough(outpost), lambda outpost: Replay(outpost, path)):
        outpost = Outpost()
        assert outpost.send_hello is True
        make(outpost)
        assert outpost.send_hello is False
        assert outpost._own_hello() is None
