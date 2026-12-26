"""Bounded local-file uploads through the generated machine tools.

The receiver owns offsets and publication. A lost answer is reconciled with status; chunks
and commits are never replayed by this helper. Keep the transfer id to resume explicitly.
"""

from __future__ import annotations

import asyncio
import base64
import hashlib
import math
import os
import re
import secrets
import stat
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from pathlib import PurePosixPath, PureWindowsPath
from typing import BinaryIO, TypeVar

from ._async import AsyncMachine
from ._client import Machine
from ._errors import CmdopError
from .generated.args import FsUploadChunkArgs
from .generated.models import FsUploadBeginOut, FsUploadChunkOut, FsUploadCommitOut, FsUploadStatusOut

# A local memory budget, further reduced by the receiver's advertised limit.
_BLOCK_BYTES = 1024 * 1024
# Compiled preflight budget for this helper; the receiver still enforces its own limit.
_FILE_MAX_BYTES = 256 * _BLOCK_BYTES
_Out = FsUploadBeginOut | FsUploadChunkOut | FsUploadCommitOut | FsUploadStatusOut
T = TypeVar("T")


@dataclass(frozen=True)
class UploadProgress:
    """Metadata only. 'prepared' is local; 'committed' requires a verified receiver receipt."""

    transfer: str
    path: str
    size: int
    sha256: str
    offset: int
    state: str


class UploadError(Exception):
    """Upload stopped. Reuse transfer with the same caller, machine, source and destination.

    last is the last validated metadata, not a claim that a timed-out operation did nothing.
    The original exception is available through Python's exception chaining.
    """

    __module__ = "cmdop"

    def __init__(self, message: str, transfer: str, last: UploadProgress | None = None) -> None:
        super().__init__(message)
        self.transfer = transfer
        self.last = last


def _absolute(path: str) -> bool:
    # The destination belongs to the remote OS, which may differ from the SDK host.
    return PurePosixPath(path).is_absolute() or PureWindowsPath(path).is_absolute()


def _identity(transfer: str | None, path: str) -> str:
    value = transfer if transfer is not None else secrets.token_hex(16)
    if re.fullmatch(r"[0-9a-f]{32}", value) is None:
        raise ValueError("transfer must be 32 lowercase hexadecimal characters")
    if not _absolute(path):
        raise ValueError("upload destination must be an absolute path on the machine")
    return value


def _uncertain(error: Exception, upload: _Upload) -> bool:
    # A definitive refusal must not be mistaken for success of an older transfer.
    if isinstance(error, CmdopError):
        details = error.details or {}
        if "transfer" in details and details["transfer"] != upload.transfer:
            raise upload.error("receiver error names a different transfer") from error
        if details.get("upload_outcome") == "unknown":
            if details.get("transfer") != upload.transfer or details.get("action") != "status":
                raise upload.error("receiver returned an invalid upload recovery marker") from error
            return True
        return error.code in {"timed_out", "cancelled", "failed", "offline"}
    return True


class _Upload:
    def __init__(self, transfer: str, path: str, progress: Callable[[UploadProgress], None] | None) -> None:
        self.transfer = transfer
        self.path = path
        self.progress = progress
        self.file: BinaryIO | None = None
        self.signature: tuple[int, int, int, int, int] | None = None
        self.size = 0
        self.sha256 = ""
        self.bound_path: str | None = None
        self.last: UploadProgress | None = None
        self.out: _Out | None = None

    def error(self, message: str) -> UploadError:
        return UploadError(message, self.transfer, self.last)

    def prepare(self, source: str | os.PathLike[str]) -> None:
        self.file = open(source, "rb")
        info = os.fstat(self.file.fileno())
        if not stat.S_ISREG(info.st_mode):
            raise self.error("upload source must be a regular file")
        self.size = info.st_size
        if self.size > _FILE_MAX_BYTES:
            raise self.error("upload source exceeds this helper's 256 MiB file budget")
        self.signature = (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns)
        digest = hashlib.sha256()
        remaining = self.size
        while remaining:
            data = self.file.read(min(_BLOCK_BYTES, remaining))
            if not data:
                raise self.error("upload source changed while it was being read")
            digest.update(data)
            remaining -= len(data)
        self.unchanged()
        self.sha256 = digest.hexdigest()
        self.last = UploadProgress(self.transfer, self.path, self.size, self.sha256, 0, "prepared")

    def unchanged(self) -> None:
        if self.file is None:
            raise self.error("upload source is closed")
        info = os.fstat(self.file.fileno())
        if (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns) != self.signature:
            raise self.error("upload source changed; keep the original file before resuming")

    def emit(self) -> None:
        if self.progress is not None and self.last is not None:
            self.progress(self.last)

    def accept(self, out: _Out) -> _Out:
        if (out.transfer, out.size, out.sha256) != (self.transfer, self.size, self.sha256):
            raise self.error("receiver upload identity does not match the source")
        if not _absolute(out.path) or (self.bound_path is not None and out.path != self.bound_path):
            raise self.error("receiver upload destination changed")
        if not 0 <= out.offset <= self.size or out.chunk_max_bytes <= 0:
            raise self.error("receiver returned invalid upload limits or offset")
        if out.state == "committed":
            receipt = out.receipt
            if (
                receipt is None
                or (receipt.path, receipt.size, receipt.sha256) != (out.path, self.size, self.sha256)
                or not receipt.created
                or out.offset != self.size
            ):
                raise self.error("receiver commit receipt does not match the source")
        elif out.receipt is not None:
            raise self.error("receiver returned a receipt for an uncommitted upload")
        self.bound_path = out.path
        self.out = out
        self.last = UploadProgress(out.transfer, out.path, out.size, out.sha256, out.offset, out.state)
        if out.state in {"aborted", "expired"}:
            raise self.error("upload is " + out.state + "; begin a new authorized transfer")
        if out.state not in {"uploading", "committed"}:
            raise self.error("receiver returned an unknown upload state")
        return out

    def chunk(self, out: _Out) -> tuple[FsUploadChunkArgs, int]:
        self.unchanged()
        if self.file is None:
            raise self.error("upload source is closed")
        length = min(_BLOCK_BYTES, out.chunk_max_bytes, self.size - out.offset)
        self.file.seek(out.offset)
        data = self.file.read(length)
        if len(data) != length:
            raise self.error("upload source changed while it was being read")
        self.unchanged()
        return {
            "transfer": self.transfer,
            "offset": out.offset,
            "data": base64.b64encode(data).decode("ascii"),
            "sha256": hashlib.sha256(data).hexdigest(),
        }, out.offset + length

    def advanced(self, out: _Out, expected: int) -> None:
        if out.state != "committed" and out.offset != expected:
            raise self.error("receiver offset differs from the acknowledged chunk; inspect status before resuming")

    def finish(self, out: _Out) -> FsUploadCommitOut:
        self.accept(out)
        if out.state != "committed":
            raise self.error("commit was not confirmed; inspect status before resuming")
        return FsUploadCommitOut.model_validate(out.model_dump())

    def close(self) -> None:
        if self.file is not None:
            self.file.close()
            self.file = None


def _recover(out: _Out, upload: _Upload, operation: str, expected: int | None) -> _Out:
    upload.accept(out)
    if operation == "begin" or out.state == "committed" or (operation == "chunk" and out.offset == expected):
        return out
    raise upload.error("upload outcome is not confirmed; resume with this transfer id after checking status")


def _call(
    upload: _Upload,
    mutate: Callable[[], _Out],
    status: Callable[[], FsUploadStatusOut],
    operation: str,
    expected: int | None = None,
) -> _Out:
    try:
        return mutate()
    except Exception as error:
        if not _uncertain(error, upload):
            raise upload.error("upload was refused; inspect the original error before resuming") from error
        try:
            out = _recover(status(), upload, operation, expected)
        except UploadError:
            raise
        except Exception as status_error:
            raise upload.error("upload outcome is unknown; query status with this transfer id") from status_error
        if operation != "begin":
            return out
        # Status cannot prove how a caller's absolute path resolved. Idempotent begin
        # rechecks the original binding, only after the receiver confirmed this id exists.
        try:
            return mutate()
        except Exception as binding_error:
            raise upload.error("upload destination binding is unconfirmed; retain this transfer id") from binding_error


async def _call_async(
    upload: _Upload,
    mutate: Callable[[], Awaitable[_Out]],
    status: Callable[[], Awaitable[FsUploadStatusOut]],
    operation: str,
    expected: int | None = None,
) -> _Out:
    try:
        return await mutate()
    except Exception as error:
        if not _uncertain(error, upload):
            raise upload.error("upload was refused; inspect the original error before resuming") from error
        try:
            out = _recover(await status(), upload, operation, expected)
        except UploadError:
            raise
        except Exception as status_error:
            raise upload.error("upload outcome is unknown; query status with this transfer id") from status_error
        if operation != "begin":
            return out
        try:
            return await mutate()
        except Exception as binding_error:
            raise upload.error("upload destination binding is unconfirmed; retain this transfer id") from binding_error


async def _disk(work: Callable[[], T]) -> T:
    # Wait for an in-flight file operation before finally closes its descriptor.
    task = asyncio.create_task(asyncio.to_thread(work))
    try:
        return await asyncio.shield(task)
    except asyncio.CancelledError:
        try:
            await task
        finally:
            raise


def upload_file(
    machine: Machine,
    source: str | os.PathLike[str],
    path: str,
    *,
    transfer: str | None = None,
    mkdirs: bool = False,
    progress: Callable[[UploadProgress], None] | None = None,
    deadline: float = 30.0,
) -> FsUploadCommitOut:
    """Create a remote file from a local regular file, with at most 1 MiB per chunk.

    Requires an upload-capable machine and write authority. The destination must be
    absolute and must not already exist. The source is read twice without loading it
    whole. Files above this helper's compiled 256 MiB budget are refused before hashing.
    Save transfer (or progress.transfer) before begin to resume after a process
    interruption. Reuse it only with the same caller, machine, source and destination.
    deadline is per call, in seconds. No payload bytes are included in progress.
    """
    if not math.isfinite(deadline) or deadline <= 0:
        raise ValueError("upload deadline must be positive and finite")
    upload = _Upload(_identity(transfer, path), path, progress)
    try:
        upload.prepare(source)
        upload.emit()
        status = lambda: machine.fs_upload_status(transfer=upload.transfer, deadline=deadline)

        def begin() -> FsUploadBeginOut:
            return machine.fs_upload_begin(
                transfer=upload.transfer, path=path, size=upload.size, sha256=upload.sha256, mkdirs=mkdirs, deadline=deadline
            )

        out = upload.accept(_call(upload, begin, status, "begin"))
        upload.emit()
        while out.state != "committed" and out.offset < upload.size:
            args, end = upload.chunk(out)
            out = upload.accept(_call(upload, lambda: machine.fs_upload_chunk(**args, deadline=deadline), status, "chunk", end))
            upload.advanced(out, end)
            upload.emit()
        if out.state != "committed":
            upload.unchanged()
            out = upload.accept(_call(upload, lambda: machine.fs_upload_commit(transfer=upload.transfer, deadline=deadline), status, "commit"))
            upload.emit()
        return upload.finish(out)
    except UploadError:
        raise
    except Exception as error:
        raise upload.error("upload stopped locally; retain this transfer id and inspect the original error") from error
    finally:
        upload.close()


async def upload_file_async(
    machine: AsyncMachine,
    source: str | os.PathLike[str],
    path: str,
    *,
    transfer: str | None = None,
    mkdirs: bool = False,
    progress: Callable[[UploadProgress], None] | None = None,
    deadline: float = 30.0,
) -> FsUploadCommitOut:
    """upload_file for AsyncMachine. File reads/hashing run off the event loop.

    Cancellation preserves asyncio.CancelledError and attempts one status read. Keep
    the supplied transfer id or the first progress event to inspect/resume afterwards.
    Progress callbacks are synchronous and run on the event-loop thread.
    """
    if not math.isfinite(deadline) or deadline <= 0:
        raise ValueError("upload deadline must be positive and finite")
    upload = _Upload(_identity(transfer, path), path, progress)
    started = False
    try:
        await _disk(lambda: upload.prepare(source))
        upload.emit()

        async def status() -> FsUploadStatusOut:
            return await machine.fs_upload_status(transfer=upload.transfer, deadline=deadline)

        async def begin() -> FsUploadBeginOut:
            return await machine.fs_upload_begin(
                transfer=upload.transfer, path=path, size=upload.size, sha256=upload.sha256, mkdirs=mkdirs, deadline=deadline
            )

        started = True
        out = upload.accept(await _call_async(upload, begin, status, "begin"))
        upload.emit()
        while out.state != "committed" and out.offset < upload.size:
            args, end = await _disk(lambda: upload.chunk(out))
            out = upload.accept(await _call_async(upload, lambda: machine.fs_upload_chunk(**args, deadline=deadline), status, "chunk", end))
            upload.advanced(out, end)
            upload.emit()
        if out.state != "committed":
            await _disk(upload.unchanged)
            out = upload.accept(await _call_async(upload, lambda: machine.fs_upload_commit(transfer=upload.transfer, deadline=deadline), status, "commit"))
            upload.emit()
        return upload.finish(out)
    except asyncio.CancelledError:
        if started:
            try:
                upload.accept(await asyncio.shield(machine.fs_upload_status(transfer=upload.transfer, deadline=deadline)))
            except Exception:
                # Cancellation remains cancellation; a failed observation is not evidence
                # that the last mutation failed. The retained id is the recovery handle.
                pass
        raise
    except UploadError:
        raise
    except Exception as error:
        raise upload.error("upload stopped locally; retain this transfer id and inspect the original error") from error
    finally:
        await _disk(upload.close)
