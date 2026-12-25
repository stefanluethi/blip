"""Tests for sending to blip clients that do not keep up."""

import asyncio
import logging
import struct
from typing import List

import cbor2
import websockets

from blip_outpost.proto import Message
from blip_outpost.server import OutpostServer

# large enough to fill the socket buffers of a client that does not read, uncompressed
MESSAGE_SIZE = 128 * 1024
MESSAGES = 400


async def no_actions(path: str, args: object) -> None:
    raise AssertionError("no invocations expected")


def message(index: int) -> bytes:
    # not a CBOR map, so not taken for actions or their results
    return b"\x00" + struct.pack(">I", index) + bytes(MESSAGE_SIZE)


def index(message: bytes) -> int:
    return struct.unpack(">I", message[1:5])[0]


async def serve(port: int, max_queued: int) -> OutpostServer:
    server = OutpostServer(no_actions, max_queued=max_queued)
    await server.start("127.0.0.1", port, "/ws/test")
    return server


def connect(port: int, query: str = "", **kwargs):
    return websockets.connect(f"ws://127.0.0.1:{port}/ws/test{query}", compression=None, max_size=None, **kwargs)


async def receive_until(ws, last: int) -> List[int]:
    """The indices of the messages received up to the one of `last`."""
    received = []
    while not received or received[-1] != last:
        received.append(index(await asyncio.wait_for(ws.recv(), timeout=5.0)))
    return received


async def broadcast_all(server: OutpostServer) -> None:
    for i in range(MESSAGES):
        server.broadcast(message(i))
        # lets the senders run, as a protocol receiving from a target would
        await asyncio.sleep(0)


async def test_a_client_that_does_not_read_does_not_block_the_others():
    # verifies REQ_OUTPOST_QUEUE
    server = await serve(3979, max_queued=MESSAGES)
    try:
        async with connect(3979, max_queue=1) as stalled, connect(3979) as reading:
            await asyncio.sleep(0.05)
            reader = asyncio.create_task(receive_until(reading, MESSAGES - 1))
            await asyncio.wait_for(broadcast_all(server), timeout=10.0)
            assert await reader == list(range(MESSAGES))

            # the messages for the stalled client wait in its queue, none were dropped
            (client,) = [c for c in server.connected_clients if c.websocket.remote_address[1] == stalled.local_address[1]]
            assert client.queue.qsize() > 0
            assert client.dropped == 0
            # and arrive in order once it reads
            assert await receive_until(stalled, MESSAGES - 1) == list(range(MESSAGES))
    finally:
        await server.stop()


async def test_messages_go_together_unless_a_client_asks_for_one_per_frame():
    # verifies REQ_OUTPOST_FRAMES
    from blip_outpost.proto import Message

    server = await serve(3977, max_queued=MESSAGES)
    messages = [Message.create_value("a", index, index).encode_cbor() for index in range(50)]
    try:
        async with connect(3977) as batched, websockets.connect(
            "ws://127.0.0.1:3977/ws/test?batch=0"
        ) as single:
            await asyncio.sleep(0.05)
            # queued at once, before the senders run
            for message in messages:
                server.broadcast(message)
            frames = [await asyncio.wait_for(single.recv(), timeout=2.0) for _ in messages]
            assert frames == messages
            joined = b""
            while len(joined) < len(b"".join(messages)):
                joined += await asyncio.wait_for(batched.recv(), timeout=2.0)
            assert joined == b"".join(messages)
    finally:
        await server.stop()


async def test_messages_for_a_client_that_does_not_keep_up_are_dropped(caplog):
    # verifies REQ_OUTPOST_QUEUE
    caplog.set_level(logging.WARNING, logger="blip_outpost.server")
    server = await serve(3978, max_queued=4)
    try:
        async with connect(3978, max_queue=1) as stalled:
            await asyncio.sleep(0.05)
            await asyncio.wait_for(broadcast_all(server), timeout=10.0)
            (client,) = server.connected_clients
            assert client.dropped > 0
            full = [r for r in caplog.records if "does not keep up" in r.getMessage()]
            assert len(full) == 1

            # once it reads again, it gets the messages before and after the gap in order
            reader = asyncio.create_task(receive_until(stalled, MESSAGES))
            while client.queue.qsize() >= 4:
                await asyncio.sleep(0.01)
            server.broadcast(message(MESSAGES))
            received = await reader
            assert received == sorted(received)
            assert len(received) < MESSAGES
            assert any("Dropped" in r.getMessage() for r in caplog.records)
    finally:
        await server.stop()


async def test_metadata_actions_and_results_are_not_dropped_for_a_full_queue():
    # verifies REQ_OUTPOST_QUEUE
    server = await serve(3987, max_queued=4)
    frames = [Message.create_metadata(f"trace{i}", "V").encode_cbor() for i in range(10)]
    frames.append(Message.create_actions([]).encode_cbor())
    changed = Message.create_metadata("trace0", "A").encode_cbor()
    result = Message.create_action_result(1, None).encode_cbor()
    samples = [Message.create_value("trace0", i, i).encode_cbor() for i in range(10)]
    try:
        for frame in frames:
            server.broadcast(frame)
        async with connect(3987, "?batch=0") as ws:
            assert [await asyncio.wait_for(ws.recv(), 2.0) for _ in frames] == frames
            # at once, before the sender runs: the queue is full of samples
            for sample in samples:
                server.broadcast(sample)
            server.broadcast(changed)
            (client,) = server.connected_clients
            client.enqueue(result)
            assert [await asyncio.wait_for(ws.recv(), 2.0) for _ in range(6)] == [*samples[:4], changed, result]
    finally:
        await server.stop()


async def test_connections_and_their_ends_are_logged(caplog):
    caplog.set_level(logging.INFO, logger="blip_outpost.server")
    server = await serve(3987, max_queued=4)
    try:
        async with connect(3987) as ws:
            address = ws.local_address
        await asyncio.sleep(0.1)
        assert [r.getMessage() for r in caplog.records] == [
            f"blip connected from {address}", f"blip {address} disconnected",
        ]
    finally:
        await server.stop()


async def test_the_metadata_of_each_path_is_kept_under_either_name():
    # verifies REQ_PROTO_NAMES
    server = await serve(3980, max_queued=10)
    frames = [
        cbor2.dumps({"ValueMetadata": {"path": "a", "unit": "V"}}),
        cbor2.dumps({"TraceMetadata": {"path": "b", "unit": "A"}}),
        cbor2.dumps({"TraceMetadata": {"path": "a", "unit": "mV"}}),
    ]
    try:
        for frame in frames:
            server.broadcast(frame)
        async with connect(3980, "?batch=0") as ws:
            received = [await asyncio.wait_for(ws.recv(), timeout=2.0) for _ in range(2)]
            assert received == [frames[1], frames[2]]
            try:
                extra = await asyncio.wait_for(ws.recv(), timeout=0.2)
            except asyncio.TimeoutError:
                extra = None
            assert extra is None
    finally:
        await server.stop()


async def test_a_client_gets_the_hello_before_the_cached_messages():
    # verifies REQ_OUTPOST_HELLO
    own = Message.create_hello(name="x").encode_cbor()
    target_hello = Message.create_hello(name="target", clock="boot").encode_cbor()
    metadata = Message.create_metadata("a", "V").encode_cbor()
    server = OutpostServer(no_actions, hello=lambda: own)
    await server.start("127.0.0.1", 3981, "/ws/test")
    try:
        server.broadcast(metadata)
        async with connect(3981, "?batch=0") as ws:
            assert [await asyncio.wait_for(ws.recv(), 2.0) for _ in range(2)] == [own, metadata]
            server.broadcast(target_hello)
            assert await asyncio.wait_for(ws.recv(), 2.0) == target_hello
        async with connect(3981, "?batch=0") as ws:
            assert [await asyncio.wait_for(ws.recv(), 2.0) for _ in range(2)] == [target_hello, metadata]
    finally:
        await server.stop()
