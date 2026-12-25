"""Recording files of blip: a header and the CBOR messages as sent in WebSocket frames,
one after another as a CBOR sequence (RFC 8742), compressed with gzip.

blip opens these files, and saves the messages it received in the same format. Since
version 2, a text string between the messages names the connection of blip the messages
after it were received from. The outpost writes version 3, without connection names. Messages
may have the old names Value and ValueMetadata (protocol versions before 3, kept as
received), which blip reads as Sample and TraceMetadata."""

import asyncio
import collections
import contextlib
import gzip
import io
import logging
import threading
import zlib
from pathlib import Path
from typing import Deque, Iterator, List, Union

import cbor2

logger = logging.getLogger("blip_outpost.recording")

FORMAT = "blip recording"
# The version written, of the messages of one connection.
VERSION = 3
# The newest version read.
READ_VERSION = 3

# The written messages are flushed this often, so a file is readable up to about
# this long before the outpost stopped, also if it was killed.
FLUSH_INTERVAL_SEC = 1.0


def header() -> bytes:
    """The first item of a recording file."""
    return cbor2.dumps({"format": FORMAT, "version": VERSION})


class RecordingWriter:
    """Writes the messages sent to blip to a recording file. An error while writing, e.g.
    of a full disk, is logged and ends the recording, not what goes to blip.

    The event loop only collects the messages: compressing them there would hold up what
    goes to blip while a thread sends without a pause, as each piece compressed lets that
    thread run."""

    def __init__(self, path: Union[str, Path]) -> None:
        self.path = Path(path)
        self._file = gzip.open(self.path, "wb", compresslevel=2)
        self._file.write(header())
        # the messages since the last flush, and those a flush has yet to write
        self._collected: List[bytes] = []
        self._pieces: Deque[List[bytes]] = collections.deque()
        self._writing = threading.Lock()
        self.messages = 0
        logger.info(f"Recording to {self.path}")

    def write(self, frame: bytes) -> None:
        """Appends the message of a binary WebSocket frame."""
        if not self._file.closed:
            self._collected.append(frame)
            self.messages += 1

    async def flush_regularly(self) -> None:
        """Flushes the file until cancelled or finished, also when no more is written."""
        while not self._file.closed:
            self._hand_over()
            await asyncio.to_thread(self._flush)
            await asyncio.sleep(FLUSH_INTERVAL_SEC)

    def close(self) -> None:
        """Finishes the file, does nothing if it is finished."""
        self._hand_over()
        # waits for a flush under way
        self._flush()
        if self._file.closed:
            return
        try:
            self._file.close()
            logger.info(f"Recorded {self.messages} messages to {self.path}")
        except OSError as e:
            self._give_up(e)

    def _hand_over(self) -> None:
        collected, self._collected = self._collected, []
        self._pieces.append(collected)

    def _flush(self) -> None:
        """Writes the pieces handed over, in any thread."""
        with self._writing:
            try:
                while self._pieces and not self._file.closed:
                    self._file.write(b"".join(self._pieces.popleft()))
                    self._file.flush()
            except OSError as e:
                self._give_up(e)

    def _give_up(self, error: OSError) -> None:
        logger.error(f"Recording to {self.path} stopped: {error}")
        with contextlib.suppress(OSError):
            self._file.close()


def _decompress(data: bytes, path: Union[str, Path]) -> bytes:
    """The contents of the gzip members in `data`, up to where it is cut off or damaged."""
    chunks = []
    # 31 for a gzip header
    decompressor = zlib.decompressobj(wbits=31)
    try:
        # in pieces: an error loses the output of its piece only, and the rest of the file
        # is not copied for each member
        for start in range(0, len(data), 4096):
            piece = data[start : start + 4096]
            while piece:
                if decompressor.eof:
                    decompressor = zlib.decompressobj(wbits=31)
                chunks.append(decompressor.decompress(piece))
                piece = decompressor.unused_data
        if not decompressor.eof:
            logger.warning(f"{path} is cut off")
    except zlib.error as e:
        logger.warning(f"{path} is damaged: {e}")
    return b"".join(chunks)


def read_frames(path: Union[str, Path]) -> Iterator[bytes]:
    """The messages of a recording file as their CBOR items, byte for byte as recorded.
    Also reads uncompressed files. A file cut off in the middle of a message ends with
    the message before. The messages of all connections of a recording by blip are read
    one after another, without the names of their connections."""
    data = Path(path).read_bytes()
    if data.startswith(b"\x1f\x8b"):
        data = _decompress(data, path)

    stream = io.BytesIO(data)
    decoder = cbor2.CBORDecoder(stream)
    try:
        first = decoder.decode()
    except (cbor2.CBORDecodeError, EOFError):
        first = None  # e.g. an empty file, of a script killed right after its start
    if not isinstance(first, dict) or first.get("format") != FORMAT:
        raise ValueError(f"{path} is not a blip recording")
    if first.get("version", 0) > READ_VERSION:
        raise ValueError(
            f"{path} has version {first['version']}, the outpost reads up to {READ_VERSION}"
        )

    start = stream.tell()
    while start < len(data):
        try:
            item = decoder.decode()
        except (cbor2.CBORDecodeError, EOFError) as e:
            logger.warning(f"{path} ends with a message that cannot be read: {e}")
            return
        end = stream.tell()
        # messages are maps, a text string names the connection of the messages after it
        if not isinstance(item, str):
            yield data[start:end]
        start = end
