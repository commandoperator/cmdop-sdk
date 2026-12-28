# Generated from cmdop/crates/tools/tools.schema.json (sha256 f7345132ed5adad8, cmdop 0.1.77) by exports/sdk/gen/gen.ts. Do not edit.
# Types by datamodel-code-generator==0.30.2.

from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, Field, RootModel


class AgentCancelOut(BaseModel):
    stopping: bool
    """
    The run was asked to stop; `task_output` shows when it has.
    """
    task: int = Field(..., ge=0)


class AgentPromptOut(BaseModel):
    agent: str
    """
    The agent that answered.
    """
    error: str | None = None
    """
    Why there is no answer, when `state` is `failed`.
    """
    link: str | None = None
    """
    The page of `task` in the owner's Workspace, for the user; the server adds it.
    """
    note: str | None = None
    """
    Something about the run that the user should know.
    """
    reason: Literal["signed_out"] | str | None = None
    """
    The kind of failure, when the agent's own output names one.
    """
    session: str | None = None
    """
    Pass it back as `session` to continue.
    """
    state: Literal["running", "done", "failed", "stopped", "paused"] | str = Field(
        ..., title="RunState"
    )
    """
    How a run stands when `agent_prompt` returns.
    `running`: Still going after `wait_secs`.
    `done`: Answered.
    `failed`: The program ended without an answer; `error` says why.
    `stopped`: Stopped by `agent_cancel`, `task_stop` or the deadline.
    `paused`: The owner paused the machine.
    """
    task: int = Field(..., ge=0)
    """
    The run's task: `task_output` reads it, `agent_cancel` stops it.
    """
    text: str | None = None
    """
    The agent's final answer.
    """
    tier: Literal["text_only", "read_only"] | str = Field(..., title="Tier")
    """
    The tier the run had.
    """


class Geometry(BaseModel):
    """
    How an image's pixels map to the screen. Coordinates an agent sends are pixels of the image
    of the same `display`.
    """

    display: int = Field(..., ge=0)
    image_h: int = Field(..., ge=0)
    image_w: int = Field(..., ge=0)
    origin_x: int
    """
    The image's top-left corner, in screen points of the display.
    """
    origin_y: int
    scale: float
    """
    Screen points one image pixel covers (above 1 when the image was shrunk).
    """


class Image(BaseModel):
    """
    A picture. `data` is base64 of the encoded bytes.
    """

    data: str
    """
    Base64 of the encoded image.
    """
    format: str
    """
    `png` (the only one now).
    """
    height: int = Field(..., ge=0)
    width: int = Field(..., ge=0)


class Observation(BaseModel):
    """
    The state after an action, as asked with `observe`.
    """

    geometry: Geometry | None = None
    image: Image | None = None
    ui: str | None = None


class AppOpenOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class ControlReleaseOut(BaseModel):
    released: bool
    """
    A lease was held and is given back.
    """


class DiskCleaned(BaseModel):
    files: int = Field(..., ge=0)
    """
    Files removed: caches deleted, sessions moved to the Trash, the files of removed worktrees.
    """
    freed_bytes: int = Field(..., ge=0)
    left: str | None = None
    """
    Why the whole target was left, when it was: its program is running, or the open files
    could not be checked.
    """
    skipped: int = Field(..., ge=0)
    """
    Files left because they changed since the count, a program holds them open, or they could
    not be removed; a worktree git refused to remove counts as one.
    """
    target: str
    """
    `agent:<id>`, `cache:<id>` or `worktrees:<id>`.
    """


class DiskCleanOut(BaseModel):
    dry_run: bool
    freed_bytes: int = Field(..., ge=0)
    """
    Bytes removed, or that would be on a dry run.
    """
    targets: list[DiskCleaned]
    truncated: bool
    """
    The walk stopped at its limit: run it again to go further.
    """


class DiskItem(BaseModel):
    bytes: int = Field(..., ge=0)
    """
    Bytes on disk (blocks, a hard-linked file once).
    """
    class_: Literal["cache", "regenerable", "feature", "user-data", "secret"] | str = (
        Field(..., alias="class", title="DiskClass")
    )
    """
    What removing an item costs.
    `cache`: Rebuilt by the agent itself.
    `regenerable`: Rebuilt by a command, at a cost.
    `feature`: Costs resume, history or rewind: only old files count, the newest are kept.
    `user-data`: Kept: measured only.
    `secret`: Credentials: kept, measured only.
    """
    cleanable_bytes: int = Field(..., ge=0)
    """
    What a clean would free: old enough, not among the newest kept, not protected; 0
    for `user-data` and `secret`. Links are not followed and other volumes are not entered.
    """
    cleanable_files: int = Field(..., ge=0)
    files: int = Field(..., ge=0)
    path: str


class DiskTarget(BaseModel):
    bytes: int = Field(..., ge=0)
    cleanable_bytes: int = Field(..., ge=0)
    items: list[DiskItem]
    """
    The items found on this machine; one that does not exist is left out.
    """
    label: str
    """
    The agent's or the tool's name.
    """
    target: str
    """
    `agent:<id>`, `cache:<id>` or `worktrees:<id>`.
    """


class DiskUsageOut(BaseModel):
    bytes: int = Field(..., ge=0)
    """
    Bytes on disk of every item measured.
    """
    cleanable_bytes: int = Field(..., ge=0)
    """
    Of those, what a clean would free.
    """
    targets: list[DiskTarget]
    truncated: bool
    """
    The walk stopped at its limit of files or time: the numbers are a lower bound.
    """


class PermissionMissing(BaseModel):
    """
    A permission macOS refused a command for. Only a person at that computer can give it.
    """

    holder: str
    """
    Who needs it: `machine`, the program that runs commands (not the CMDOP app), or `starter`,
    the app that program was started from.
    """
    human_action: str
    """
    What to tell the person.
    """
    permission: str
    """
    `accessibility`, `automation`, `screen` or `full_disk`.
    """
    program: str | None = None
    """
    The file of `machine`.
    """
    requires_human: bool
    """
    Always true.
    """
    retry: str
    """
    `after_human`: not before the person has done it.
    """


class ExecRunOut(BaseModel):
    cancelled: bool
    """
    Stopped because the call was cancelled.
    """
    duration_ms: int = Field(..., ge=0)
    exit_code: int | None = None
    """
    Exit code; absent when the command was ended by a signal.
    """
    link: str | None = None
    """
    The page of `task` in the owner's Workspace, for the user; the server adds it.
    """
    permission_missing: PermissionMissing | None = None
    """
    macOS refused the command for a missing permission. Absent when that is not certain.
    """
    running: bool | None = None
    """
    Still running after `wait_secs`: it goes on as `task`; `task_output` reads the rest and,
    once it has ended, its exit code. Absent when the command has ended.
    """
    signal: int | None = None
    """
    The signal that ended it (Unix).
    """
    stderr: str
    """
    The end of standard error, at most 64 KiB.
    """
    stderr_file: str | None = None
    """
    When stderr was longer than 64 KiB: a file on the machine with all of it (up to 100 MiB),
    readable with `fs_read`.
    """
    stdout: str
    """
    The end of standard output, at most 64 KiB, as text (invalid UTF-8 replaced).
    """
    stdout_file: str | None = None
    """
    When stdout was longer than 64 KiB: a file on the machine with all of it (up to 100 MiB),
    readable with `fs_read`.
    """
    task: int | None = Field(None, ge=0)
    """
    The task it goes on as, when `running`.
    """
    timed_out: bool
    """
    Stopped because it ran longer than `timeout_secs`.
    """
    truncated: bool
    """
    Not all output is here. Either it was longer, and the whole of it is in the files below, or
    something the command started still held it open 4 s after the command ended.
    """


class FsDeleteOut(BaseModel):
    path: str
    trashed_to: str | None = None
    """
    Where it went in the trash; absent when removed for good.
    """


class FsEditOut(BaseModel):
    path: str
    replaced: int = Field(..., ge=0)
    """
    Occurrences replaced.
    """
    sha256: str
    """
    SHA-256 of the new content.
    """
    size: int = Field(..., ge=0)


class FsReadOut(BaseModel):
    data: str
    encoding: Literal["utf8", "base64"] | str = Field(..., title="Encoding")
    """
    `utf8` when `data` is the text itself, `base64` when the bytes are not valid UTF-8.
    """
    next_offset: int | None = Field(None, ge=0)
    """
    With `truncated`: the `offset` that reads on, with no gap and no repeat. Absent from an older
    machine.
    """
    offset: int = Field(..., ge=0)
    path: str
    """
    The file, resolved to an absolute path.
    """
    size: int = Field(..., ge=0)
    """
    The file's whole size in bytes.
    """
    truncated: bool
    """
    The file goes on after what was returned; read on from `next_offset`.
    """


class SearchMatch(BaseModel):
    kind: Literal["file", "dir", "symlink", "other"] | str = Field(
        ..., title="EntryKind"
    )
    line: int | None = Field(None, ge=0)
    """
    With `content`: the first matching line's number, from 1.
    """
    path: str
    """
    Absolute path.
    """
    size: int = Field(..., ge=0)
    text: str | None = None
    """
    With `content`: that line, cut to 300 characters.
    """


class FsSearchOut(BaseModel):
    matches: list[SearchMatch]
    root: str
    """
    The root, resolved to an absolute path.
    """
    scanned: int = Field(..., ge=0)
    """
    Files looked at.
    """
    truncated: bool
    """
    Stopped early: the limit, the time cap (20 s) or the file count cap was reached.
    """


class FsStatOut(BaseModel):
    created: int | None = Field(None, ge=0)
    """
    Unix seconds, where the file system keeps it.
    """
    kind: Literal["file", "dir", "symlink", "other"] | str = Field(
        ..., title="EntryKind"
    )
    link_target: str | None = None
    """
    When `path` itself is a symlink: where it points.
    """
    mode: str | None = None
    """
    Permission bits in octal, for example `644`.
    """
    modified: int | None = Field(None, ge=0)
    """
    Unix seconds.
    """
    path: str
    """
    Resolved absolute path (symlinks followed).
    """
    sha256: str | None = None
    """
    Lower-case hex when `hash` was asked: files up to 64 MiB on program 0.1.16,
    or 256 MiB from program 0.1.18.
    """
    size: int = Field(..., ge=0)
    """
    Bytes; 0 for folders.
    """
    writable: bool
    """
    Whether the user the machine program runs as may write it.
    """


class FsWriteOut(BaseModel):
    created: bool
    """
    The file did not exist before.
    """
    path: str
    """
    The file, as an absolute path.
    """
    sha256: str
    """
    SHA-256 of the new content.
    """
    size: int = Field(..., ge=0)
    """
    Bytes written.
    """


class FsUploadAbortOut(BaseModel):
    """
    Progress or a terminal receipt, without file bytes or source credentials.
    """

    chunk_max_bytes: int = Field(..., ge=0)
    """
    Maximum decoded bytes in a chunk.
    """
    expires_at: int = Field(..., ge=0)
    """
    Fixed expiry as Unix seconds.
    """
    expires_in_secs: int | None = Field(None, ge=0)
    """
    Seconds until `expires_at`, beside `needs_secs`.
    """
    needs_secs: int | None = Field(None, ge=0)
    """
    About how many seconds the rest takes at the speed this connection has shown. When it is more
    than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    speed is not known.
    """
    offset: int = Field(..., ge=0)
    """
    Durable confirmed byte offset. Only continue from this value.
    """
    path: str
    """
    Bound canonical absolute destination.
    """
    receipt: FsWriteOut | None = None
    """
    Present only after verified publication.
    """
    sha256: str
    """
    Expected whole-file SHA-256; a committed receipt confirms verification.
    """
    size: int = Field(..., ge=0)
    """
    Expected whole-file decoded bytes.
    """
    state: Literal["uploading", "committed", "aborted", "expired"] | str = Field(
        ..., title="UploadState"
    )
    """
    Current durable state.
    """
    transfer: str
    """
    Client-generated upload id.
    """


class FsUploadBeginOut(BaseModel):
    """
    Progress or a terminal receipt, without file bytes or source credentials.
    """

    chunk_max_bytes: int = Field(..., ge=0)
    """
    Maximum decoded bytes in a chunk.
    """
    expires_at: int = Field(..., ge=0)
    """
    Fixed expiry as Unix seconds.
    """
    expires_in_secs: int | None = Field(None, ge=0)
    """
    Seconds until `expires_at`, beside `needs_secs`.
    """
    needs_secs: int | None = Field(None, ge=0)
    """
    About how many seconds the rest takes at the speed this connection has shown. When it is more
    than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    speed is not known.
    """
    offset: int = Field(..., ge=0)
    """
    Durable confirmed byte offset. Only continue from this value.
    """
    path: str
    """
    Bound canonical absolute destination.
    """
    receipt: FsWriteOut | None = None
    """
    Present only after verified publication.
    """
    sha256: str
    """
    Expected whole-file SHA-256; a committed receipt confirms verification.
    """
    size: int = Field(..., ge=0)
    """
    Expected whole-file decoded bytes.
    """
    state: Literal["uploading", "committed", "aborted", "expired"] | str = Field(
        ..., title="UploadState"
    )
    """
    Current durable state.
    """
    transfer: str
    """
    Client-generated upload id.
    """


class FsUploadChunkOut(BaseModel):
    """
    Progress or a terminal receipt, without file bytes or source credentials.
    """

    chunk_max_bytes: int = Field(..., ge=0)
    """
    Maximum decoded bytes in a chunk.
    """
    expires_at: int = Field(..., ge=0)
    """
    Fixed expiry as Unix seconds.
    """
    expires_in_secs: int | None = Field(None, ge=0)
    """
    Seconds until `expires_at`, beside `needs_secs`.
    """
    needs_secs: int | None = Field(None, ge=0)
    """
    About how many seconds the rest takes at the speed this connection has shown. When it is more
    than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    speed is not known.
    """
    offset: int = Field(..., ge=0)
    """
    Durable confirmed byte offset. Only continue from this value.
    """
    path: str
    """
    Bound canonical absolute destination.
    """
    receipt: FsWriteOut | None = None
    """
    Present only after verified publication.
    """
    sha256: str
    """
    Expected whole-file SHA-256; a committed receipt confirms verification.
    """
    size: int = Field(..., ge=0)
    """
    Expected whole-file decoded bytes.
    """
    state: Literal["uploading", "committed", "aborted", "expired"] | str = Field(
        ..., title="UploadState"
    )
    """
    Current durable state.
    """
    transfer: str
    """
    Client-generated upload id.
    """


class FsUploadCommitOut(BaseModel):
    """
    Progress or a terminal receipt, without file bytes or source credentials.
    """

    chunk_max_bytes: int = Field(..., ge=0)
    """
    Maximum decoded bytes in a chunk.
    """
    expires_at: int = Field(..., ge=0)
    """
    Fixed expiry as Unix seconds.
    """
    expires_in_secs: int | None = Field(None, ge=0)
    """
    Seconds until `expires_at`, beside `needs_secs`.
    """
    needs_secs: int | None = Field(None, ge=0)
    """
    About how many seconds the rest takes at the speed this connection has shown. When it is more
    than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    speed is not known.
    """
    offset: int = Field(..., ge=0)
    """
    Durable confirmed byte offset. Only continue from this value.
    """
    path: str
    """
    Bound canonical absolute destination.
    """
    receipt: FsWriteOut | None = None
    """
    Present only after verified publication.
    """
    sha256: str
    """
    Expected whole-file SHA-256; a committed receipt confirms verification.
    """
    size: int = Field(..., ge=0)
    """
    Expected whole-file decoded bytes.
    """
    state: Literal["uploading", "committed", "aborted", "expired"] | str = Field(
        ..., title="UploadState"
    )
    """
    Current durable state.
    """
    transfer: str
    """
    Client-generated upload id.
    """


class FsUploadStatusOut(BaseModel):
    """
    Progress or a terminal receipt, without file bytes or source credentials.
    """

    chunk_max_bytes: int = Field(..., ge=0)
    """
    Maximum decoded bytes in a chunk.
    """
    expires_at: int = Field(..., ge=0)
    """
    Fixed expiry as Unix seconds.
    """
    expires_in_secs: int | None = Field(None, ge=0)
    """
    Seconds until `expires_at`, beside `needs_secs`.
    """
    needs_secs: int | None = Field(None, ge=0)
    """
    About how many seconds the rest takes at the speed this connection has shown. When it is more
    than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    speed is not known.
    """
    offset: int = Field(..., ge=0)
    """
    Durable confirmed byte offset. Only continue from this value.
    """
    path: str
    """
    Bound canonical absolute destination.
    """
    receipt: FsWriteOut | None = None
    """
    Present only after verified publication.
    """
    sha256: str
    """
    Expected whole-file SHA-256; a committed receipt confirms verification.
    """
    size: int = Field(..., ge=0)
    """
    Expected whole-file decoded bytes.
    """
    state: Literal["uploading", "committed", "aborted", "expired"] | str = Field(
        ..., title="UploadState"
    )
    """
    Current durable state.
    """
    transfer: str
    """
    Client-generated upload id.
    """


class JournalSearchOut(BaseModel):
    events: list
    """
    Journal lines, oldest first; `t` is unix milliseconds. `call` lines: `tool`, `author`,
    `task`, `sealed`, `args` as the journal keeps them (paths, command lines and flags in clear,
    other values as length and hash), `outcome`, `ms`. `task` lines: `event` `start` (`pid`,
    `argv`, `cwd`) or `end` (`code`, `signal`), with the `author` of their `task_start` when it
    is still in the journal. `hidden` names what this caller may not see.
    """
    more: bool
    """
    The answer stopped at its limit or size: older matching lines may exist.
    """


class KeyPressOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class PersonAskOut(BaseModel):
    answer: str | None = None
    """
    The `id` of the option picked; null unless `outcome` is `answered`. A choice on the screen
    about this question only: no permission for anything.
    """
    ask: str | None = None
    """
    While `waiting`: call again with this alone to wait on.
    """
    label: str | None = None
    """
    The words on that button.
    """
    note: str | None = None
    """
    What happened and what to do, unless it is `answered` or `shown`.
    """
    outcome: Literal["answered", "closed", "timeout", "shown", "waiting"] | str = Field(
        ..., title="PersonOutcome"
    )
    """
    How it stands.
    `answered`: The person picked an option.
    `closed`: The person chose "Not now". Do not ask again at once.
    `timeout`: Nobody answered within 5 minutes.
    `shown`: Words without a question are on the screen now.
    `waiting`: The question is still on the screen: see `note`.
    """


class PointerClickOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class PointerDragOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class PointerMoveOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class PointerScrollOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class ProcKillOut(BaseModel):
    exited: bool
    """
    The process was gone within `wait_secs`.
    """
    pid: int = Field(..., ge=0)
    signal: Literal["term", "int", "hup", "kill"] | str = Field(..., title="KillSignal")


class Proc(BaseModel):
    argv: list[str]
    """
    Program and arguments, each cut to a sane length.
    """
    author: str
    """
    `agent:claude-code`, `agent:codex`, or `user` (started from a shell, not by an agent).
    """
    cwd: str | None = None
    pid: int = Field(..., ge=0)
    ppid: int | None = Field(None, ge=0)
    started: int = Field(..., ge=0)
    """
    Unix seconds.
    """


class ProcListOut(BaseModel):
    others: int = Field(..., ge=0)
    """
    The user's other processes, not listed (system helpers, or over the list's cap).
    """
    procs: list[Proc]


class ScreenCaptureOut(BaseModel):
    audit_id: str
    """
    Id of the audit line (and of the saved copy) on the machine.
    """
    geometry: Geometry
    image: Image


class DisplayInfo(BaseModel):
    height: int = Field(..., ge=0)
    id: int = Field(..., ge=0)
    name: str | None = None
    primary: bool
    scale: float
    """
    Physical pixels per point (2.0 on a Retina display).
    """
    width: int = Field(..., ge=0)
    """
    Size in screen points.
    """
    x: int
    y: int


class Permissions(BaseModel):
    accessibility: str
    screen_capture: str
    """
    `granted`, `denied`, `unknown` or `not_needed`.
    """


class Point(BaseModel):
    """
    A point in image pixels.
    """

    x: int
    y: int


class ScreenInfoOut(BaseModel):
    backend: str
    """
    Which backend runs here: `x11`, `macos`.
    """
    control_paused: bool
    """
    The owner paused control on this machine.
    """
    cursor: Point | None = None
    displays: list[DisplayInfo]
    frontmost_app: str | None = None
    locked: bool
    """
    The screen is locked or asleep: captures and input will fail with `screen_locked`.
    """
    permissions: Permissions


class Disk(BaseModel):
    available: int = Field(..., ge=0)
    mount: str
    total: int = Field(..., ge=0)


class SysInfoOut(BaseModel):
    arch: str
    """
    `aarch64`, `x86_64`.
    """
    commit: str | None = None
    """
    The commit that program was built from, 12 hex digits. Absent from an older program and
    from a build made outside git.
    """
    cpus: int = Field(..., ge=0)
    dirty: bool | None = None
    """
    That build had changes not in `commit` (a developer's build).
    """
    disks: list[Disk]
    """
    Mounted file systems with their space, in bytes.
    """
    home: str | None = None
    hostname: str
    kernel: str | None = None
    memory_available: int = Field(..., ge=0)
    memory_total: int = Field(..., ge=0)
    os: str
    """
    `macos`, `linux`, `windows`.
    """
    os_version: str | None = None
    """
    OS release, for example `15.5` or `Ubuntu 24.04`.
    """
    program: str | None = None
    """
    The version of the cmdop program that answered, `0.1.18`. Absent from an older program.
    """
    uptime: int = Field(..., ge=0)
    """
    Seconds since boot.
    """
    user: str | None = None
    """
    The user the machine program runs as.
    """


class CgroupCpuObservation(BaseModel):
    interval_usec: int = Field(..., ge=0)
    period_usec: int = Field(..., ge=0)
    quota_usec: int = Field(..., ge=0)
    usage_usec_delta: int = Field(..., ge=0)


class CgroupMemoryObservation(BaseModel):
    headroom_bytes: int = Field(..., ge=0)
    """
    Remaining charge headroom under the observed limits, not free/reclaimable RAM.
    """
    limit_bytes: int = Field(..., ge=0)


class CpuObservation(BaseModel):
    interval_ms: int = Field(..., ge=0)
    """
    Monotonic elapsed time between the two successful reads, in milliseconds.
    """
    percent: int = Field(..., ge=0, le=255)
    """
    Rounded 0–100 percentage spent executing, excluding idle, I/O wait and steal.
    """


class MemoryObservation(BaseModel):
    available_bytes: int = Field(..., ge=0)
    total_bytes: int = Field(..., ge=0)


class SysMetricsOut(BaseModel):
    observed_at_ms: int = Field(..., ge=0)
    """
    Unix milliseconds when the observation request completed.
    """
    visible_cgroup_cpu: CgroupCpuObservation | None = None
    """
    Raw charged CPU-time delta and local quota, only for a qualified visible
    cgroup-v2 root. This is not a host percentage or effective ancestor entitlement.
    """
    visible_cgroup_memory: CgroupMemoryObservation | None = None
    """
    Current process's cgroup memory limits across the visible hierarchy, if known.
    Neither a host memory reading nor a guarantee of all hidden ancestor limits.
    """
    visible_system_cpu: CpuObservation | None = None
    """
    CPU execution percentage across the visible system, not the caller's cgroup quota.
    Absent if a valid counter delta could not be established.
    """
    visible_system_memory: MemoryObservation | None = None
    """
    Visible system memory, as reported by the OS/library; not container entitlement.
    """


class TaskOutputOut(BaseModel):
    exit_code: int | None = None
    """
    Once the task has ended: its exit code, absent when a signal ended it.
    """
    permission_missing: PermissionMissing | None = None
    """
    As in `exec_run`, once the task has ended.
    """
    running: bool
    """
    False once the task has ended.
    """
    signal: int | None = None
    """
    Once the task has ended: the signal that ended it (Unix).
    """
    task: int = Field(..., ge=0)
    text: str
    """
    The terminal's screen and recent scrollback as text, terminal codes applied.
    """
    truncated: bool | None = None
    """
    The beginning is missing: `lines` cut it, or the machine no longer keeps it. Absent when
    not known (an older machine, or lost output).
    """


class TaskStartOut(BaseModel):
    link: str | None = None
    """
    The page of this task in the owner's Workspace, for the user; the server adds it.
    """
    pid: int = Field(..., ge=0)
    task: int = Field(..., ge=0)
    """
    The task's id: pass it to `task_output` and `task_stop`.
    """


class TaskStopOut(BaseModel):
    stopping: bool
    """
    The stop was sent; the ending arrives a moment later (`tasks_list`, `history_search`).
    """
    task: int = Field(..., ge=0)


class TextTypeOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class UiActOut(BaseModel):
    """
    What every input tool answers. `dispatched` means the event reached the OS, not that the app
    did what the agent hoped: look (`observe`, or a capture) to know.
    """

    audit_id: str
    """
    Id of the audit line on the machine.
    """
    dispatched: bool
    foreground_changed: bool
    """
    The frontmost app or window changed because of the action.
    """
    observation: Observation | None = None
    settled_ms: int = Field(..., ge=0)
    """
    How long the screen took to go quiet after the action, in milliseconds.
    """


class UiSnapshotOut(BaseModel):
    elements: int = Field(..., ge=0)
    snapshot: str
    """
    Valid until the next snapshot; element ids belong to it.
    """
    text: str
    """
    The tree as indented text, one element per line: `[id] role "name" value (state)`.
    """
    truncated: str | None = None
    """
    `depth`, `max_elements` or `time` when a limit cut the tree; absent when complete.
    """
    window: int | None = Field(None, ge=0)


class UiWaitOut(BaseModel):
    met: bool
    """
    The condition held before the timeout.
    """
    waited_ms: int = Field(..., ge=0)


class WindowInfo(BaseModel):
    app: str
    consent: str
    """
    What `control` may do here: `allowed`, `ask` (not on the owner's list) or `denied`.
    """
    display: int | None = Field(None, ge=0)
    focused: bool
    h: int = Field(..., ge=0)
    id: int = Field(..., ge=0)
    on_screen: bool
    title: str
    w: int = Field(..., ge=0)
    x: int
    """
    Bounds in screen points.
    """
    y: int


class WindowListOut(BaseModel):
    truncated: bool
    windows: list[WindowInfo]


class AgentRow(BaseModel):
    busy: bool
    """
    A run of it is going on; another prompt answers `busy` until it ends.
    """
    id: str
    """
    Catalog id: pass it as `agent`.
    """
    installed: bool
    """
    Its program is installed on this machine.
    """
    name: str
    """
    The product name.
    """
    protocol: Literal["headless_json", "acp", "pty_only"] | str = Field(
        ..., title="Protocol"
    )
    """
    How the machine talks to an agent program (the manifest's `bridge.protocol`).
    `headless_json`: The prompt on standard input, an event stream of JSON lines back, with a session id.
    `acp`: The Agent Client Protocol. Not driven yet.
    `pty_only`: A terminal only: no events, sessions or resume. Not driven yet.
    """
    resume: bool
    """
    A run can be continued by passing back its `session`.
    """
    sign_in: Literal["ok", "signed_out", "unknown"] | str | None = Field(
        "unknown", title="SignIn"
    )
    """
    Its sign-in as the last run of it showed.
    """
    tier: Literal["text_only", "read_only"] | str = Field(..., title="Tier")
    """
    The most a prompt to it may do here.
    """


class AgentListOut(BaseModel):
    agents: list[AgentRow]
    """
    The agents this machine's owner lets be prompted, in catalog order.
    """
    default: str | None = None
    """
    The agent a prompt without `agent` goes to; absent when none is installed.
    """


class AgentSession(BaseModel):
    agent: str
    archived: bool | None = None
    """
    The person archived it in the agent's own list.
    """
    branch: str | None = None
    """
    The git branch it worked on.
    """
    cwd: str | None = None
    """
    The folder it ran in, when known.
    """
    group: str | None = None
    """
    The project or section the agent's own list puts it in.
    """
    name: str | None = None
    """
    The name the person gave it, at most 80 characters. This, `title`, `group` and `branch` are
    the person's own text: present only for a caller with the `agent` class.
    """
    program: Literal["cli", "desktop", "exec"] | str | None = None
    """
    Where it was started.
    """
    session: str
    """
    Pass it as `session` to `agent_prompt`.
    """
    title: str | None = None
    """
    The title the agent made for it, at most 80 characters.
    """
    updated: int = Field(..., ge=0)
    """
    Last activity, unix seconds.
    """


class AgentSessionsOut(BaseModel):
    sessions: list[AgentSession]


class Entry(BaseModel):
    kind: Literal["file", "dir", "symlink", "other"] | str = Field(
        ..., title="EntryKind"
    )
    modified: int | None = Field(None, ge=0)
    """
    Unix seconds.
    """
    name: str
    size: int = Field(..., ge=0)
    """
    Bytes; 0 for folders.
    """


class FsListOut(BaseModel):
    entries: list[Entry]
    path: str
    """
    The folder, resolved to an absolute path.
    """
    truncated: bool
    """
    More entries exist than were returned.
    """

