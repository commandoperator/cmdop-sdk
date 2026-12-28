# Generated from cmdop/crates/tools/tools.schema.json (sha256 deffaef9c4a928c4, cmdop 0.1.72) by exports/sdk/gen/gen.ts. Do not edit.
# Types by datamodel-code-generator==0.30.2.

from __future__ import annotations

from typing import Literal, TypedDict

from typing_extensions import NotRequired


class Activity(TypedDict):
    calls: int
    """
    Tool calls the server could read made to it since `since`; calls from a paired client,
    encrypted end to end, are not counted.
    """
    since: int
    """
    Unix seconds.
    """
    tasks: int
    """
    Tasks started on the machine since `since`.
    """


class LinkRate(TypedDict):
    """
    The speed of the line one way.
    """

    at: int
    """
    Unix seconds of the transfer that showed it.
    """
    at_least: bool
    """
    The line was not the limit when this was seen: it does at least this.
    """
    bits_per_s: int
    """
    Bits a second. A file of `size` bytes takes about `size * 11 / bits_per_s` seconds.
    """


class LinkSpeed(TypedDict):
    """
    The speed of the line between a computer and its server, learned from transfers that happened
    anyway. A side that is absent is not known.
    """

    down: NotRequired[LinkRate | None]
    """
    Toward the computer.
    """
    up: NotRequired[LinkRate | None]
    """
    From the computer.
    """


class LinkView(TypedDict):
    """
    One measurement of a machine's link, as the server last received it.
    """

    at: int
    """
    Unix seconds when the server received it.
    """
    cause: NotRequired[
        Literal["far", "uneven", "losing", "slow_now", "unknown"] | str | None
    ]
    """
    Why, beside `fair` and `poor`: `far` (it is always this slow: nothing is wrong), `uneven`,
    `losing` (pings get no answer) or `slow_now` (slower than it can be). Left out when it is
    not known, and from an older program.
    """
    dropping: NotRequired[bool]
    """
    The connection keeps breaking and comes back, whatever the numbers say; then the grade is
    `poor` with no cause. Left out otherwise.
    """
    grade: Literal["measuring", "good", "fair", "poor", "unknown"] | str
    """
    `measuring`, `good`, `fair` or `poor`; the machine worsens it at once and improves it only
    after it held.
    """
    jitter_ms: int
    """
    How much the round trip varies, milliseconds.
    """
    loss_pct: int
    """
    Share of the machine's last 20 pings that got no answer in time, 0–100.
    """
    min_rtt_ms: NotRequired[int | None]
    """
    The fastest round trip since it connected, milliseconds: what the distance alone takes.
    """
    rtt_ms: int
    """
    The smoothed round trip from the machine to this server and back, milliseconds.
    """
    speed: NotRequired[LinkSpeed | None]
    """
    How fast the line between the computer and this server is, learned from files and previews
    that crossed it. Left out until one was large enough to show it: not known, not slow.
    """


class Place(TypedDict):
    """
    Where the edge saw a machine. Never "where you are": the edge's country and town of the address
    it served, which a VPN or a relay moves.
    """

    country: str
    """
    ISO 3166-1 alpha-2, as the edge gave it.
    """
    observed_at: int
    """
    Unix seconds.
    """
    source: Literal["edge", "server"] | str
    """
    Who says where: `edge` (Cloudflare's `CF-IPCountry`), or `server`: the machine linked to the
    server directly, past the edge, and has the place the server's operator set (`place` and
    `city` in `server.toml`): "beside the server", not an observation of the machine.
    """


class MachineRow(TypedDict):
    """
    One row of `machines_list`: the machine as `/api/v1/machines` shows it, and its activity.
    """

    activity: NotRequired[Activity | None]
    """
    The last 7 days' counts; absent when the server's store could not count them.
    """
    arch: str
    behind: NotRequired[bool | None]
    """
    Whether a newer CMDOP release than `program` is published. Null when this server cannot
    say (it does not follow releases, as a self-hosted server may not) or `program` is not a
    release version.
    """
    box_key: NotRequired[str | None]
    """
    The machine's key for sealed calls. A client trusts it only with `box_sig`, checked
    against the machine id it pinned.
    """
    box_sig: NotRequired[str | None]
    commit: NotRequired[str | None]
    """
    The commit its program was built from (12 hex digits), as it said on its current or last
    link since the server started; null from an older program or before it dialled in.
    """
    container_runtime: NotRequired[
        Literal["docker", "podman", "lxc", "kubernetes"] | str | None
    ]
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
    epoch: int
    id: str
    kind: NotRequired[
        Literal["laptop", "desktop", "container", "vm", "server"] | str | None
    ]
    """
    What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`), as it said
    on its last link. Left out when it did not say: an older program, or it could not tell.
    """
    label: NotRequired[str | None]
    """
    The name its owner gave it on the page; null when none, and `name` is `own_name`.
    """
    last_seen: int
    """
    Unix seconds of the last message from the machine.
    """
    link: NotRequired[LinkView | None]
    """
    How good its link is, as the machine measured its keepalive round trips (machine presence
    P6). Left out while it is offline, before its first measurement on this link, when the last
    one is older than three minutes, and from a program that does not measure (before 0.1.32).
    """
    name: str
    """
    What to call it: the name its owner gave it on the page, else the machine's own.
    """
    newest_release: NotRequired[str | None]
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
    paused: NotRequired[bool | None]
    """
    Whether its owner paused it (no tool runs there), as the machine reported on its live
    link; null while it is offline, or when its program is too old to report.
    """
    place: NotRequired[Place | None]
    """
    Where the edge saw its live link (world map R2); null while offline or when the edge gave
    no country. Not required: an older server sends none.
    """
    program: str
    since: int
    """
    Unix seconds: when the current link came up, or when the machine was last seen.
    """
    state: Literal["online", "stale", "offline", "paused"] | str
    """
    Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
    takes calls; for any other, tell the user instead of retrying.
    """
    stop: NotRequired[Literal["stopping", "stopped", "not_confirmed"] | str | None]
    """
    How far that stop has come, as the machine checked it; null while it is not paused, and when
    it did not say (an older program, or a stop from before its start): then it is plain paused.
    """
    tools: list[str]
    """
    Tools the machine runs, as it announced them on its current or last link.
    """
    unpaired_risks: NotRequired[list[str] | None]
    """
    Risk classes a call from the page or MCP may use on this machine: what its own ceiling
    allows, which no agent's grant can exceed. As the machine reported on its live link; null
    while it is offline, or when its program is too old to report.
    """

