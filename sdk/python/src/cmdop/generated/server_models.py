# Generated from cmdop/crates/tools/tools.schema.json (sha256 87494f6d6f734a2c, cmdop 0.1.87) by exports/sdk/gen/gen.ts. Do not edit.
# Types by datamodel-code-generator==0.30.2.

from __future__ import annotations

from typing import Any, Literal

from pydantic import BaseModel, Field, RootModel


class ReachedMachine(BaseModel):
    id: str
    name: str


class AccessGetOut(BaseModel):
    """
    The calling agent's own access.
    """

    expires: int | None = Field(None, ge=0)
    """
    Unix seconds when your access ends; null: when the owner ends it.
    """
    grants: list[str]
    """
    What you may do. `exec` includes `agent`.
    """
    link: str | None = None
    """
    Your page in the owner's Workspace, where the owner changes your access.
    """
    machines: list[ReachedMachine] | None = None
    """
    The machines you reach; null: every machine, also ones added later.
    """
    name: str
    """
    Your name, as the owner sees it.
    """
    not_granted: list[str]
    """
    What the owner has not given you.
    """
    note: str


class AccessReduceOut(BaseModel):
    """
    The calling agent's own access.
    """

    expires: int | None = Field(None, ge=0)
    """
    Unix seconds when your access ends; null: when the owner ends it.
    """
    grants: list[str]
    """
    What you may do. `exec` includes `agent`.
    """
    link: str | None = None
    """
    Your page in the owner's Workspace, where the owner changes your access.
    """
    machines: list[ReachedMachine] | None = None
    """
    The machines you reach; null: every machine, also ones added later.
    """
    name: str
    """
    Your name, as the owner sees it.
    """
    not_granted: list[str]
    """
    What the owner has not given you.
    """
    note: str


class CapabilityRow(BaseModel):
    """
    One capability the caller holds, as `capabilities_list` shows it.
    """

    description: str
    machine: str
    """
    The machine's name.
    """
    machine_id: str
    name: str
    risk: str
    """
    The risk its owner declared: a label, not a gate.
    """
    state: str
    """
    `ready`: it runs. `changed`: its definition is not the one granted, or it changed on the
    machine; the owner has to confirm it before it runs again.
    """
    title: str | None = None
    """
    A short line for a person; absent when its owner gave none.
    """


class CapabilityDescribeOut(BaseModel):
    """
    One capability with its schemas, as `capability_describe` shows it.
    """

    description: str
    input: Any
    """
    JSON schema of its arguments.
    """
    long: bool | None = None
    """
    It runs as a task without a time limit: the call answers `running`, and
    `capability_result` how it ended. Absent: it does not.
    """
    machine: str
    """
    The machine's name.
    """
    machine_id: str
    name: str
    output: Any | None = None
    """
    JSON schema of its result; null for one that answers `{stdout, stderr, exit_code}`, or, when
    `long`, `{state, task, exit_code, signal, text}`.
    """
    risk: str
    """
    The risk its owner declared: a label, not a gate.
    """
    state: str
    """
    `ready`: it runs. `changed`: its definition is not the one granted, or it changed on the
    machine; the owner has to confirm it before it runs again.
    """
    timeout_secs: int = Field(..., ge=0)
    title: str | None = None
    """
    A short line for a person; absent when its owner gave none.
    """


class FeedbackSendOut(BaseModel):
    """
    `feedback_send`'s result.
    """

    id: str
    """
    The report's id at CMDOP; a repeat answers the id of the report it repeats.
    """
    repeat: bool
    """
    True: the same report came in the last 7 days and was counted on it.
    """


class FsShareOut(BaseModel):
    """
    `fs_share`'s result.
    """

    expires_at: int = Field(..., ge=0)
    """
    When the link stops working, unix seconds.
    """
    name: str
    """
    The file's name.
    """
    size: int = Field(..., ge=0)
    """
    Bytes.
    """
    type: str
    """
    The media type the link serves.
    """
    url: str
    """
    The link. It opens the file in the user's browser, signed in to their CMDOP page; give it
    to them as it is.
    """


class CallView(BaseModel):
    author: str
    id: int
    machine: str
    machine_name: str
    ms: int | None = Field(None, ge=0)
    outcome: str | None = None
    """
    `ok`, an error code, `cancelled` (the caller went away first) or `interrupted` (the
    server stopped first); none while it runs.
    """
    refused: bool
    """
    The caller was refused (the grant, an OS permission or the app list said no), as opposed
    to the tool failing.
    """
    sealed: bool
    """
    Sealed end to end: the server never saw its arguments or answer. False for MCP
    and the page, whose calls pass through the server in clear.
    """
    started: int = Field(..., ge=0)
    task: int | None = None
    """
    The task the call started (`task_start`) or named (a plain `task_output` / `task_stop`);
    none for other tools and for a sealed call that names a task.
    """
    token: int
    """
    The token that made the call: an agent's id on `/api/agents`, or the owner's token.
    """
    tool: str


class DockRunView(BaseModel):
    """
    A run of the owner's agent dock on that machine (persistent context S4), from the app's
    `dock.log`: start, stop and exit only, never keystrokes or output.
    """

    ended: int | None = Field(None, ge=0)
    """
    Unix milliseconds; absent while it runs, or when the app quit first (`exit` is `lost`).
    """
    exit: str | None = None
    """
    The exit code, `signal`, or `lost`.
    """
    started: int = Field(..., ge=0)
    """
    Unix milliseconds.
    """


class SessionView(BaseModel):
    """
    A kept vendor session file, or a run of the agent dock (`dock` set), as history shows it.
    """

    author: str
    cwd: str | None = None
    dock: DockRunView | None = None
    """
    Set when this row is a dock run, not a vendor file.
    """
    gone: bool
    kept: bool
    machine: str
    machine_name: str
    modified: int = Field(..., ge=0)
    path: str
    session: str
    size: int = Field(..., ge=0)
    vendor: str


class Disk(BaseModel):
    available: int = Field(..., ge=0)
    mount: str
    total: int = Field(..., ge=0)


class LinkRate(BaseModel):
    """
    The speed of the line one way.
    """

    at: int = Field(..., ge=0)
    """
    Unix seconds of the transfer that showed it.
    """
    at_least: bool
    """
    The line was not the limit when this was seen: it does at least this.
    """
    bits_per_s: int = Field(..., ge=0)
    """
    Bits a second. A file of `size` bytes takes about `size * 11 / bits_per_s` seconds.
    """


class LinkSpeed(BaseModel):
    """
    The speed of the line between a computer and its server, learned from transfers that happened
    anyway. A side that is absent is not known.
    """

    down: LinkRate | None = None
    """
    Toward the computer.
    """
    up: LinkRate | None = None
    """
    From the computer.
    """


class LinkView(BaseModel):
    """
    One measurement of a machine's link, as the server last received it.
    """

    at: int = Field(..., ge=0)
    """
    Unix seconds when the server received it.
    """
    cause: Literal["far", "uneven", "losing", "slow_now", "unknown"] | str | None = None
    """
    Why, beside `fair` and `poor`: `far` (it is always this slow: nothing is wrong), `uneven`,
    `losing` (pings get no answer) or `slow_now` (slower than it can be). Left out when it is
    not known, and from an older program.
    """
    dropping: bool | None = None
    """
    The connection keeps breaking and comes back, whatever the numbers say; then the grade is
    `poor` with no cause. Left out otherwise.
    """
    grade: Literal["measuring", "good", "fair", "poor", "unknown"] | str = Field(
        ..., title="Grade"
    )
    """
    `measuring`, `good`, `fair` or `poor`; the machine worsens it at once and improves it only
    after it held.
    """
    jitter_ms: int = Field(..., ge=0)
    """
    How much the round trip varies, milliseconds.
    """
    loss_pct: int = Field(..., ge=0, le=255)
    """
    Share of the machine's last 20 pings that got no answer in time, 0–100.
    """
    min_rtt_ms: int | None = Field(None, ge=0)
    """
    The fastest round trip since it connected, milliseconds: what the distance alone takes.
    """
    rtt_ms: int = Field(..., ge=0)
    """
    The smoothed round trip from the machine to this server and back, milliseconds.
    """
    speed: LinkSpeed | None = None
    """
    How fast the line between the computer and this server is, learned from files and previews
    that crossed it. Left out until one was large enough to show it: not known, not slow.
    """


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


class Activity(BaseModel):
    calls: int = Field(..., ge=0)
    """
    Tool calls the server could read made to it since `since`; calls from a paired client,
    encrypted end to end, are not counted.
    """
    since: int = Field(..., ge=0)
    """
    Unix seconds.
    """
    tasks: int = Field(..., ge=0)
    """
    Tasks started on the machine since `since`.
    """


class PageLinkOut(BaseModel):
    link: str
    """
    Give it to the user as it is; it opens when they are signed in.
    """


class PreviewOpenOut(BaseModel):
    """
    What `preview_open` returns (http-gate G5j).
    """

    end_session_url: str | None = None
    """
    Open this preview's sign-out confirmation in the same browser to end its agent session.
    This regular URL contains no credential. Absent for a public preview.
    """
    expires: int | None = Field(None, ge=0)
    """
    Unix time when the private pass stops opening. Absent for a public preview.
    """
    url: str
    """
    Navigate here in your own browser. A private pass signs this browser into this preview as
    the agent. It is secret and permits up to three opens within ten minutes.
    """


class PreviewMachine(BaseModel):
    """
    A preview's machine.
    """

    id: str
    name: str
    online: bool


class ShareView(BaseModel):
    """
    One share link, as listed: never its address, which was shown once.
    """

    browsers: int = Field(..., ge=0)
    """
    Browsers signed in through it now.
    """
    created_at: int = Field(..., ge=0)
    expires_at: int = Field(..., ge=0)
    id: int
    last_used_at: int | None = Field(None, ge=0)
    note: str
    revoked_at: int | None = Field(None, ge=0)
    state: Literal["live", "expired", "revoked"] | str = Field(..., title="ShareState")
    """
    Where a share link stands.
    """


class ProcView(BaseModel):
    """
    A process cmdop did not start, with who did.
    """

    argv: list[str]
    author: str
    cwd: str | None = None
    machine: str
    machine_name: str
    pid: int = Field(..., ge=0)
    started: int = Field(..., ge=0)


class ShownTask(BaseModel):
    """
    A task as the caller may see it.
    """

    argv: list[str] | None = None
    author: str
    code: int | None = None
    created: int = Field(..., ge=0)
    cwd: str | None = None
    ended: int | None = Field(None, ge=0)
    error: str | None = None
    hidden: str | None = None
    id: int
    machine: str
    machine_name: str
    pid: int | None = None
    sealed: bool
    """
    Started by a call from a paired client, encrypted end to end: the server never saw the
    command, so `argv` is empty.
    """
    signal: int | None = None
    state: Literal["running", "starting", "ended", "failed", "lost"] | str = Field(
        ..., title="TaskState"
    )
    """
    Where a task is in its life. The store keeps it as text (`cmdop-store` writes only these five).
    `starting`: Recorded; the machine has not said it started.
    `ended`: Exited: `code` or `signal` says how.
    `failed`: Did not start: `error` says why.
    `lost`: The machine went away while it ran; it may come back as `running`.
    """


class HistorySearchOut(BaseModel):
    """
    What `history_search` returns: each kind asked for, and only those.
    """

    calls: list[CallView] | None = None
    """
    Only calls the server could read: calls from a paired client, encrypted end to end, are
    left out.
    """
    sessions: list[SessionView] | None = None
    """
    Absent when `task` was given: a task has no sessions.
    """
    tasks: list[ShownTask] | None = None


class Missing(BaseModel):
    """
    Why a part of the answer is null. A part that is there has no word here.
    """

    ip: (
        Literal[
            "needs_sdk", "needs_exec", "needs_network", "offline", "paused", "not_seen"
        ]
        | str
        | None
    ) = None
    system: (
        Literal["offline", "paused", "denied", "timed_out", "failed"] | str | None
    ) = None


class Place(BaseModel):
    """
    Where the edge saw a machine. Never "where you are": the edge's country and town of the address
    it served, which a VPN or a relay moves.
    """

    country: str
    """
    ISO 3166-1 alpha-2, as the edge gave it.
    """
    observed_at: int = Field(..., ge=0)
    """
    Unix seconds.
    """
    source: Literal["edge", "server"] | str = Field(..., title="PlaceSource")
    """
    Who says where: `edge` (Cloudflare's `CF-IPCountry`), or `server`: the machine linked to the
    server directly, past the edge, and has the place the server's operator set (`place` and
    `city` in `server.toml`): "beside the server", not an observation of the machine.
    """


class MachineInfoOut(BaseModel):
    """
    What `machine_info` returns.
    """

    arch: str
    """
    `aarch64`, `x86_64`.
    """
    id: str
    ip: str | None = None
    """
    The internet address its link comes from: at home the router's, behind a VPN the VPN's, so it
    is not always one to connect to. Null when `missing.ip` says why.
    """
    kind: Literal["laptop", "desktop", "container", "vm", "server"] | str | None = None
    """
    What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`); null when it
    did not say.
    """
    label: str | None = None
    """
    The name its owner gave it on the page; null when none, and `name` is `own_name`.
    """
    last_seen: int = Field(..., ge=0)
    """
    Unix seconds of the last message from the machine.
    """
    link: LinkView | None = None
    """
    How good its link is; null while it is offline and when it was not measured lately.
    """
    missing: Missing
    """
    Why a part above is null.
    """
    name: str
    """
    What to call it: the name its owner gave it on the page, else the machine's own.
    """
    os: str
    """
    `macos`, `linux`, `windows`.
    """
    own_name: str
    """
    The name the machine gives itself.
    """
    place: Place | None = None
    """
    The country its link comes from; null while it is offline and when it is not known.
    """
    program: str
    """
    The version of the cmdop program there.
    """
    state: Literal["online", "stale", "offline", "paused"] | str = Field(
        ..., title="Presence"
    )
    """
    Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
    takes calls; for any other, tell the user instead of retrying.
    """
    system: SysInfoOut | None = None
    """
    What the computer says of itself, as `sys_info` answers; null when `missing.system` says why.
    """


class MachineRow(BaseModel):
    """
    One row of `machines_list`: the machine as `/api/v1/machines` shows it, and its activity.
    """

    activity: Activity | None = None
    """
    The last 7 days' counts; absent when the server's store could not count them.
    """
    arch: str
    behind: bool | None = None
    """
    Whether a newer CMDOP release than `program` is published. Null when this server cannot
    say (it does not follow releases, as a self-hosted server may not) or `program` is not a
    release version.
    """
    box_key: str | None = None
    """
    The machine's key for sealed calls. A client trusts it only with `box_sig`, checked
    against the machine id it pinned.
    """
    box_sig: str | None = None
    commit: str | None = None
    """
    The commit its program was built from (12 hex digits), as it said on its current or last
    link since the server started; null from an older program or before it dialled in.
    """
    container_runtime: Literal["docker", "podman", "lxc", "kubernetes"] | str | None = (
        None
    )
    """
    What runs it when `kind` is `container` (`docker`, `podman`, `lxc`, `kubernetes`), as it
    said on its last link. Left out when it did not say: an older program, another kind, or it
    could not tell (containerd alone, systemd-nspawn).
    """
    dirty: bool
    """
    Its program had changes not in `commit` (a developer's build). Not required in the
    document, so a client also reads a row from an older server, which sends none.
    """
    epoch: int = Field(..., ge=0)
    id: str
    kind: Literal["laptop", "desktop", "container", "vm", "server"] | str | None = None
    """
    What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`), as it said
    on its last link. Left out when it did not say: an older program, or it could not tell.
    """
    label: str | None = None
    """
    The name its owner gave it on the page; null when none, and `name` is `own_name`.
    """
    last_seen: int = Field(..., ge=0)
    """
    Unix seconds of the last message from the machine.
    """
    link: LinkView | None = None
    """
    How good its link is, as the machine measured its keepalive round trips (machine presence
    P6). Left out while it is offline, before its first measurement on this link, when the last
    one is older than three minutes, and from a program that does not measure (before 0.1.32).
    """
    name: str
    """
    What to call it: the name its owner gave it on the page, else the machine's own.
    """
    newest_release: str | None = None
    """
    The newest published CMDOP release this server knows, `0.1.10`; null when it knows none.
    The same on every row.
    """
    online: bool
    """
    It has a live link (it may still be `stale` or `paused`; `state` says whether it can
    take a call).
    """
    os: str
    own_name: str
    """
    The name the machine gives itself (`machine.json` `name`), from its last `Hello`.
    """
    paused: bool | None = None
    """
    Whether its owner paused it (no tool runs there), as the machine reported on its live
    link; null while it is offline, or when its program is too old to report.
    """
    place: Place | None = None
    """
    Where the edge saw its live link (world map R2); null while offline or when the edge gave
    no country. Not required: an older server sends none.
    """
    program: str
    since: int = Field(..., ge=0)
    """
    Unix seconds: when the current link came up, or when the machine was last seen.
    """
    state: Literal["online", "stale", "offline", "paused"] | str = Field(
        ..., title="Presence"
    )
    """
    Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
    takes calls; for any other, tell the user instead of retrying.
    """
    stop: Literal["stopping", "stopped", "not_confirmed"] | str | None = None
    """
    How far that stop has come, as the machine checked it; null while it is not paused, and when
    it did not say (an older program, or a stop from before its start): then it is plain paused.
    """
    tools: list[str]
    """
    Tools the machine runs, as it announced them on its current or last link.
    """
    unpaired_risks: list[str] | None = None
    """
    Risk classes a call from the page or MCP may use on this machine: what its own ceiling
    allows, which no agent's grant can exceed. As the machine reported on its live link; null
    while it is offline, or when its program is too old to report.
    """


class PreviewResponse(BaseModel):
    """
    One check of a preview's app, as the server saw it.
    """

    checked_at: int = Field(..., ge=0)
    """
    When the server saw it, Unix seconds (for `checking` and `not_checked`: when it was asked).
    """
    expires_at: int = Field(..., ge=0)
    """
    Not to be shown after this, Unix seconds; always later than `checked_at`. For `checking`
    and `not_checked`, when to ask again.
    """
    outcome: (
        Literal[
            "answers",
            "app_stopped",
            "timeout",
            "bad_answer",
            "machine_offline",
            "machine_paused",
            "busy",
            "unavailable",
            "checking",
            "not_checked",
        ]
        | str
    ) = Field(..., title="ResponseOutcome")
    """
    What a check found. Only `answers` says the app answered; only `app_stopped` says it did not.
    `answers`: The app answered `HEAD /` through the gate, with `status`. Any status: a 404 or a 500 is an
    app that answers, not a healthy one.
    `app_stopped`: The machine answered and nothing listens on the preview's port.
    `timeout`: No answer head within the check's 10 s: the app or the link is slow. Not a stopped app.
    `bad_answer`: The app's answer broke a limit of the gate.
    `machine_offline`: The machine has no live link that carries previews.
    `machine_paused`: The machine's owner paused it.
    `busy`: The machine's link had no free place for the check.
    `unavailable`: The check did not finish (the link ended, the open failed, the machine dropped the name):
    nothing is known of the app.
    `checking`: A check of this preview is running now; ask again shortly.
    `not_checked`: Not checked: a bound of this server held (see the module doc); ask again after `expires_at`.
    """
    status: int | None = Field(None, ge=0, le=65535)
    """
    The app's HTTP status, for `answers` only.
    """


class PreviewRow(BaseModel):
    """
    One preview with its share links, as the server tool `previews_list` gives it to an agent
    (http-gate G5g): a link's note, expiry, state and browsers, never its address or code.
    """

    closable: bool
    """
    Close works now: its machine is online with a program that closes on the owner's word.
    """
    icon: str | None = None
    """
    This server's path of its icon (`/api/v1/previews/{id}/icon`, [`icon`], P4), never the
    app's URL: present while its machine is online and no fresh "no icon" is known. The route
    may still answer 404.
    """
    id: int
    last_answer_status: int | None = Field(None, ge=0, le=65535)
    """
    The HTTP status of that answer: 500 or more is an app that answers and is broken. Kept in
    memory: none when it is not known, also after the server started.
    """
    last_answered_at: int | None = Field(None, ge=0)
    """
    When its app last answered a check, Unix seconds, to within five minutes; the server checks
    the open previews of connected computers about every 20 minutes ([`watch`]). None when it
    was not seen to answer since the preview took its port. A computer that is off is not
    checked, so an old time alone does not say that the app is stopped: see `response`.
    """
    last_checked_at: int | None = Field(None, ge=0)
    """
    When the server last asked its app for an answer, whatever came back, Unix seconds; never
    before `last_answered_at`. A check that did not reach the app (its computer off, paused or
    busy) does not count. Kept in memory, except the time of an answer: none means not asked
    since the server started or since the preview took its port, not that the app is stopped.
    """
    last_request_at: int | None = Field(None, ge=0)
    """
    The gate's last request to it, Unix seconds: exact since the server started, else the
    start of the last hour with a request in the past week; none when there was none.
    """
    machine: PreviewMachine
    name: str
    opened_at: int = Field(..., ge=0)
    """
    Unix seconds.
    """
    port: int = Field(..., ge=0, le=65535)
    response: PreviewResponse | None = None
    """
    The last check of whether its app answers ([`response`], P6), while fresh and over the
    machine's current link; none when unchecked, expired or the link changed since.
    """
    shares: list[ShareView]
    """
    Its share links, newest first: the live ones and those that ended within a week.
    """
    signed_in: int = Field(..., ge=0)
    """
    Browsers signed in now (the owner's, guests' through links, agents').
    """
    signed_in_agents: int = Field(..., ge=0)
    """
    Of `signed_in`, the browsers signed in as an agent (http-gate G5j).
    """
    source: Literal["expose", "label"] | str | None = None
    """
    Where it comes from on its machine: `cmdop expose` or a container's label; none when the
    machine has not said (an older program, or not announced since the server started).
    """
    title: str | None = ""
    """
    The owner title, observed app title, declared name or host, in that order.
    """
    title_override: str | None = None
    """
    A custom title set by the owner, if any.
    """
    url: str
    """
    `https://<name>-<workspace>.<gate zone>`.
    """
    visibility: Literal["private", "public"] | str = Field(..., title="Visibility")
    """
    Who may open a preview.
    `private`: Sign-in, or a share link.
    `public`: Anyone.
    """


class Picture(BaseModel):
    """
    One machine's picture, or why there is none.
    """

    error: str | None = None
    machine: str
    machine_name: str
    others: int = Field(..., ge=0)
    """
    Processes of "the machine itself" (apps, daemons), only counted.
    """
    procs: list[ProcView]


class TasksListOut(BaseModel):
    """
    What `tasks_list` returns.
    """

    outside: list[Picture]
    """
    Other processes on each online machine (`proc_list` there), by who started them.
    """
    tasks: list[ShownTask]
    """
    Tasks started through cmdop that still run.
    """

