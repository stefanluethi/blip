"""Passes through the messages of a target that speaks the blip protocol itself, over
TCP or UDP, e.g. firmware using sonde."""

import asyncio
import logging
import socket
from contextlib import suppress
from functools import partial
from typing import Dict, Optional

import cbor2

from blip_outpost.actions import ActionError
from blip_outpost.outpost import Outpost
from blip_outpost.proto import block_span, frames_of, retime, split_stream
from blip_outpost.timing import TargetClock

logger = logging.getLogger(__name__)

# Seconds before connecting again after an error
RETRY_DELAY_SEC = 3.0
# Bytes of an incomplete message kept at most, so a damaged length does not make the
# outpost wait for data forever
MAX_PENDING_BYTES = 16 * 1024 * 1024


def _probe(writer: asyncio.StreamWriter) -> None:
    """Has the system end the connection of `writer` after some 8 s without an answer: a
    target that lost its power or network does not close it."""
    sock = writer.get_extra_info("socket")
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_KEEPALIVE, 1)
    options = {
        # macOS calls the first TCP_KEEPALIVE; the default is two hours
        "TCP_KEEPIDLE": 5,
        "TCP_KEEPALIVE": 5,
        "TCP_KEEPINTVL": 1,
        "TCP_KEEPCNT": 3,
        # ms: Linux does not probe while an action it sent is not acknowledged
        "TCP_USER_TIMEOUT": 8000,
    }
    for name, value in options.items():
        if hasattr(socket, name):
            sock.setsockopt(socket.IPPROTO_TCP, getattr(socket, name), value)


class SocketPassthrough:
    """Passes the messages a target sends over TCP or UDP to the blips of `outpost`
    unchanged, and forwards their invocations to the target as Invoke requests. The
    target announces its actions itself, an invocation succeeds once it is forwarded.
    The ActionResult messages of the target are dropped by the outpost, which answered
    already. When the target restarts and its timestamps start over, they are shifted
    to follow the ones before, see `TargetClock`; a new TCP connection may be a restart.
    Each host has a clock of its own, so that targets sending at once do not take each
    other's times for restarts; what the script sends without a timestamp has the time
    of the target that sent last.

    The target sends its messages as a CBOR sequence (RFC 8742), any number at once;
    over TCP they may be split anywhere, a UDP datagram holds complete messages. With
    `listen`, the passthrough waits for the target at `host` and `port` instead of
    connecting to it."""

    def __init__(
        self,
        outpost: Outpost,
        mode: str = "tcp",
        host: str = "127.0.0.1",
        port: int = 9000,
        listen: bool = False,
    ) -> None:
        self.mode = mode.lower()
        if self.mode not in ("tcp", "udp"):
            raise ValueError(f"unknown mode '{mode}', expected tcp or udp")
        self.outpost = outpost
        self.host = host
        self.port = port
        self.listen = listen

        self.writer: Optional[asyncio.StreamWriter] = None
        self._udp_transport: Optional[asyncio.DatagramTransport] = None
        # while listening over UDP, where the last datagram came from
        self._udp_peer: Optional[tuple] = None
        self._next_id = 0
        # the time of each host the target sends from, and of the one that sent last
        self._clocks: Dict[str, TargetClock] = {}
        self._latest: Optional[TargetClock] = None
        outpost.on_invoke = self.invoke
        outpost.send_hello = False
        outpost.target_time = self._target_time

    async def run(self) -> None:
        """Passes the messages through until cancelled, connecting again after errors."""
        try:
            if self.mode == "udp":
                await self._udp()
            elif self.listen:
                server = await asyncio.start_server(self._handle_tcp_client, self.host, self.port)
                logger.info(f"TCP server listening on {self.host}:{self.port}")
                async with server:
                    await server.serve_forever()
            else:
                await self._tcp_client_loop()
        finally:
            if self.writer:
                self.writer.close()
            if self._udp_transport:
                self._udp_transport.close()
            logger.info("Socket passthrough stopped.")

    async def _tcp_client_loop(self) -> None:
        """Connect as TCP client and forward data."""
        while True:
            try:
                logger.info(f"Connecting to TCP server {self.host}:{self.port}...")
                reader, self.writer = await asyncio.open_connection(self.host, self.port)
                _probe(self.writer)
                logger.info(f"Connected to TCP server {self.host}:{self.port}")
                await self._forward(reader, self.host)
                logger.warning("TCP server closed connection.")
            # any error, so the outpost keeps serving blip; cancelling is no Exception
            except Exception as e:
                logger.error(f"TCP client error: {e}. Reconnecting in {RETRY_DELAY_SEC:.0f} seconds...")
            self.writer = None
            await asyncio.sleep(RETRY_DELAY_SEC)

    async def _handle_tcp_client(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        """Handle incoming TCP client connection when running in listen mode."""
        self.writer = writer
        peer = writer.get_extra_info('peername')
        logger.info(f"Accepted TCP connection from {peer}")
        try:
            _probe(writer)
            await self._forward(reader, str(peer[0]) if peer else "")
        except Exception as e:
            logger.error(f"Error handling TCP client {peer}: {e}")
        finally:
            # the target may have connected again before this connection ended
            if self.writer is writer:
                self.writer = None
            writer.close()
            # raises the error that ended the connection again
            with suppress(OSError):
                await writer.wait_closed()

    def clock(self, host: str) -> TargetClock:
        """The time of the target at `host`."""
        clock = self._clocks.get(host)
        if clock is None:
            clock = self._clocks[host] = TargetClock.reporting_to(self.outpost)
        return clock

    def _target_time(self) -> Optional[int]:
        return self._latest.now() if self._latest is not None else None

    def _send(self, frames: list, clock: TargetClock) -> None:
        self._latest = clock
        for frame in frames:
            self.outpost._send_frame(retime(frame, partial(clock.map, span=block_span(frame))))

    async def _forward(self, reader: asyncio.StreamReader, host: str = "") -> None:
        """Sends each complete message of the TCP stream from `host` to blip, keeping the
        start of an incomplete one until the rest arrives."""
        clock = self.clock(host)
        clock.restart()
        pending, damaged = b"", False
        while True:
            # all that arrived: an incomplete message is decoded again with each read
            data = await reader.read(1 << 20)
            if not data:
                if pending:
                    logger.warning(f"Dropping {len(pending)} bytes of an incomplete message at the end of the stream")
                return
            frames, pending, damaged = split_stream(pending + data, damaged)
            if len(pending) > MAX_PENDING_BYTES:
                logger.error(f"Dropping {len(pending)} bytes of a message that does not end: {pending[:32].hex()}")
                pending, damaged = b"", True
            self._send(frames, clock)

    async def _udp(self) -> None:
        """Sets up the UDP endpoint, retrying while that fails."""
        passthrough = self

        class UDPProtocol(asyncio.DatagramProtocol):
            def datagram_received(self, data: bytes, addr: tuple[str, int]) -> None:
                if passthrough.listen:
                    passthrough._udp_peer = addr
                passthrough._datagram(data, str(addr[0]))

        loop = asyncio.get_running_loop()
        while True:
            try:
                if self.listen:
                    transport, _ = await loop.create_datagram_endpoint(
                        UDPProtocol, local_addr=(self.host, self.port)
                    )
                    logger.info(f"UDP listener active on {self.host}:{self.port}")
                else:
                    transport, _ = await loop.create_datagram_endpoint(
                        UDPProtocol, remote_addr=(self.host, self.port)
                    )
                    logger.info(f"UDP socket bound to remote {self.host}:{self.port}")
                break
            except Exception as e:
                logger.error(f"UDP error: {e}. Retrying in {RETRY_DELAY_SEC:.0f} seconds...")
                await asyncio.sleep(RETRY_DELAY_SEC)
        self._udp_transport = transport
        await asyncio.Event().wait()

    def _datagram(self, data: bytes, host: str) -> None:
        """Sends the messages of a datagram from `host` to blip."""
        self._send(frames_of(data), self.clock(host))

    async def invoke(self, path: str, args: dict) -> None:
        """Forwards the invocation to the target as an Invoke request."""
        self._next_id = (self._next_id + 1) % (1 << 32)
        request = cbor2.dumps({"Invoke": {"id": self._next_id, "path": path, "args": args}})
        if self.mode == "tcp" and self.writer:
            self.writer.write(request)
            await self.writer.drain()
        elif self.mode == "udp" and self._udp_transport and (self._udp_peer or not self.listen):
            self._udp_transport.sendto(request, self._udp_peer)
        else:
            raise ActionError("not connected to the target")
