# Generated from cmdop/crates/tools/tools.schema.json (sha256 ec2eb2e78a3adb88, cmdop 0.1.70) by exports/sdk/gen/gen.ts. Do not edit.
# Types by datamodel-code-generator==0.30.2.

from __future__ import annotations

from typing import Any, Literal, TypedDict

from typing_extensions import NotRequired


class AccessGetArgs(TypedDict):
    """
    No arguments.
    """


class AccessReduceArgs(TypedDict):
    """
    What `access_reduce` gives up.
    """

    grants: NotRequired[list[str]]
    """
    Classes to give up, as `access_get` names them in `grants`. Not `read`. Give at least one
    class or one machine.
    """
    machines: NotRequired[list[str]]
    """
    Machines (name or id) to stop reaching. If you reach every machine, you then keep today's
    others and do not reach ones added later.
    """


class CapabilitiesListArgs(TypedDict):
    """
    `capabilities_list`'s arguments.
    """

    machine: NotRequired[str | None]
    """
    Only this machine (name or id). Default: every machine.
    """


class CapabilityCallArgs(TypedDict):
    """
    `capability_call`'s arguments: which capability, on which machine when the
    caller holds it on more than one, and its own arguments.
    """

    args: NotRequired[Any]
    """
    The capability's own arguments, as `capability_describe` shows its input schema.
    """
    machine: NotRequired[str | None]
    """
    Machine name or id. Needed only when the capability is granted on more than one machine.
    """
    name: str
    """
    The capability's name, as `capabilities_list` shows it.
    """
    wait_secs: NotRequired[int | None]
    """
    Seconds to wait for the result, 0 to 45. A call that takes longer answers `running` and
    goes on; `capability_result` gives its result. Default: 45 for an agent; a program that
    leaves it out waits to the end.
    """


class CapabilityDescribeArgs(TypedDict):
    """
    `capability_describe`'s arguments.
    """

    machine: NotRequired[str | None]
    """
    Machine name or id. Needed only when the capability is granted on more than one machine.
    """
    name: str
    """
    The capability's name, as `capabilities_list` shows it.
    """


class CapabilityResultArgs(TypedDict):
    """
    `capability_result`'s arguments.
    """

    call: str
    """
    The `call` of the answer that said `running`.
    """
    stop: NotRequired[bool | None]
    """
    Stop the call instead of waiting for it. For programs: no agent is offered it.
    """
    wait_secs: NotRequired[int | None]
    """
    Seconds to wait for the end, 0 to 45 (default 45; more counts as 45).
    """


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


class MachineInfoArgs(TypedDict):
    machine: NotRequired[str | None]
    """
    The computer: its name or id. Left out: the only one that is online.
    """


class MachinesListArgs(TypedDict):
    """
    No arguments.
    """


class PageLinkArgs(TypedDict):
    id: NotRequired[str | None]
    """
    One record in it, by the id other tools give: a task's, a preview's, a computer's.
    """
    machine: NotRequired[str | None]
    """
    Only this computer's part of the page, by its id: for activity, previews and the like.
    """
    page: str
    """
    The page.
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

