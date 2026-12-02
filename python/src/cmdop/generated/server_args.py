# Generated from cmdop/crates/tools/tools.schema.json (sha256 4cc20d0581dab654, cmdop 0.1.32) by exports/sdk/gen/gen.ts. Do not edit.
# Types by datamodel-code-generator==0.30.2.

from __future__ import annotations

from typing import Literal, TypedDict

from typing_extensions import NotRequired


class DocsReadArgs(TypedDict):
    path: NotRequired[str | None]
    """
    The page: `guides/connect`, `/guides/connect`, its docs.cmdop.ai address or the `.md`
    link a page carries. Absent: the contents, every page with its path and title.
    """


class FeedbackSendArgs(TypedDict):
    """
    `feedback_send`'s arguments.
    """

    area: Literal[
        "install",
        "connect",
        "tools",
        "files",
        "previews",
        "window",
        "page",
        "sdk",
        "docs",
        "billing",
        "other",
    ]
    """
    Which part of CMDOP it is about.
    `install`: Installing or updating CMDOP on a computer.
    `connect`: Connecting an agent or a computer, signing in, tokens and permissions.
    `tools`: A tool's behaviour, arguments or result.
    `files`: Files: reading, writing, uploading, sharing.
    `previews`: Previews of apps running on a computer.
    `window`: The desktop app.
    `page`: The owner's web page.
    `sdk`: The SDK.
    `docs`: docs.cmdop.ai.
    `billing`: Plans and billing.
    `other`: Anything else about CMDOP.
    """
    body: str
    """
    At most 4000 characters, in CMDOP's terms: what you tried (tool, arguments in words),
    what happened (the error code and message), what you expected or would find easier. No
    tokens, keys, passwords, personal data or file contents: text that looks like a credential
    is refused.
    """
    kind: Literal["problem", "friction", "idea", "docs"]
    """
    What the report is.
    `problem`: Something did not work as documented: an error, a wrong result, a hang.
    `friction`: It worked, but took more steps, retries or guessing than it should.
    `idea`: Something CMDOP could do, or do better.
    `docs`: The docs were wrong, missing or unclear.
    """
    machine: NotRequired[str | None]
    """
    The computer it happened on (id or unique name, as `machines_list` shows it): only its
    operating system is sent.
    """
    title: str
    """
    One line, at most 120 characters: what is wrong or what would be better.
    """
    tool: NotRequired[str | None]
    """
    The CMDOP tool it is about, by name (`fs_share`), if one.
    """


class FsShareArgs(TypedDict):
    """
    `fs_share`'s arguments.
    """

    expires: NotRequired[Literal["1h", "1d", "7d"]]
    """
    How long the link works: `1h`, `1d` (default) or `7d`.
    """
    machine: str
    """
    The computer: its id or unique name, as `machines_list` shows it.
    """
    path: str
    """
    The file's absolute path on that computer. Folders are refused.
    """


class HistorySearchArgs(TypedDict):
    author: NotRequired[str | None]
    """
    Author or its start: `owner`, `agent:` (every agent), `agent:<name>`.
    """
    kind: NotRequired[list[Literal["tasks", "sessions", "calls"]]]
    """
    What to return. Default: tasks, sessions and calls.
    """
    limit: NotRequired[int | None]
    """
    At most this many of each kind, newest first (default 50, at most 200).
    """
    machine: NotRequired[str | None]
    """
    Only this machine (name or id).
    """
    since: NotRequired[int | None]
    """
    Started (sessions: last changed) at or after this time, unix seconds.
    """
    task: NotRequired[int | None]
    """
    Only this task (its row and the calls that started or named it; no sessions).
    """
    text: NotRequired[str | None]
    """
    Text, any case. Tasks: the command, the folder or the error (another author's only for an
    agent granted exec). Sessions: path, id, folder. Calls: the tool name.
    """
    until: NotRequired[int | None]
    """
    Started (sessions: last changed) before this time, unix seconds.
    """


class MachinesListArgs(TypedDict):
    """
    No arguments.
    """


class PreviewOpenArgs(TypedDict):
    """
    `preview_open`'s argument.
    """

    name: str
    """
    The preview's name, as `previews_list` shows it.
    """


class PreviewsListArgs(TypedDict):
    """
    No arguments.
    """


class ShowtimeGuideArgs(TypedDict):
    language: NotRequired[str | None]
    """
    The language to speak to the user in, e.g. "Russian" or "de". Default: the user's.
    """
    os: NotRequired[Literal["macos", "linux"] | None]
    """
    The stage machine's OS (`sys_info` `os`). Default: the notes for every OS.
    """


class TasksListArgs(TypedDict):
    machine: NotRequired[str | None]
    """
    Only this machine (name or id). Default: all machines.
    """

