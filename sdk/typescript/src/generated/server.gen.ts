// Generated from cmdop/crates/tools/tools.schema.json (sha256 87494f6d6f734a2c, cmdop 0.1.87) by exports/sdk/gen/gen.ts. Do not edit.

/** Arguments of `access_get`. No arguments. */
export type AccessGetArgs = Record<string, never>;

/** What `access_get` returns. */
export type AccessGetOut = {
  /** Unix seconds when your access ends; null: when the owner ends it. */
  expires?: number | null;
  /** What you may do. `exec` includes `agent`. */
  grants: string[];
  /** Your page in the owner's Workspace, where the owner changes your access. */
  link?: string | null;
  /** The machines you reach; null: every machine, also ones added later. */
  machines?: ReachedMachine[] | null;
  /** Your name, as the owner sees it. */
  name: string;
  /** What the owner has not given you. */
  not_granted: string[];
  note: string;
};

/** Arguments of `access_reduce`. What `access_reduce` gives up. */
export type AccessReduceArgs = {
  /**
   * Classes to give up, as `access_get` names them in `grants`. Not `read`. Give at least one
   * class or one machine.
   */
  grants?: string[];
  /**
   * Machines (name or id) to stop reaching. If you reach every machine, you then keep today's
   * others and do not reach ones added later.
   */
  machines?: string[];
};

/** What `access_reduce` returns. */
export type AccessReduceOut = {
  /** Unix seconds when your access ends; null: when the owner ends it. */
  expires?: number | null;
  /** What you may do. `exec` includes `agent`. */
  grants: string[];
  /** Your page in the owner's Workspace, where the owner changes your access. */
  link?: string | null;
  /** The machines you reach; null: every machine, also ones added later. */
  machines?: ReachedMachine[] | null;
  /** Your name, as the owner sees it. */
  name: string;
  /** What the owner has not given you. */
  not_granted: string[];
  note: string;
};

/** Arguments of `capabilities_list`. `capabilities_list`'s arguments. */
export type CapabilitiesListArgs = {
  /** Only this machine (name or id). Default: every machine. */
  machine?: string | null;
};

/** What `capabilities_list` returns. */
export type CapabilitiesListOut = CapabilityRow[];

/**
 * Arguments of `capability_call`. `capability_call`'s arguments: which capability, on which machine when the
 * caller holds it on more than one, and its own arguments.
 */
export type CapabilityCallArgs = {
  /** The capability's own arguments, as `capability_describe` shows its input schema. */
  args?: unknown;
  /** Machine name or id. Needed only when the capability is granted on more than one machine. */
  machine?: string | null;
  /** The capability's name, as `capabilities_list` shows it. */
  name: string;
  /**
   * Seconds to wait for the result, 0 to 45. A call that takes longer answers `running` and
   * goes on; `capability_result` gives its result. Default: 45 for an agent; a program that
   * leaves it out waits to the end.
   */
  wait_secs?: number | null;
};

/** What `capability_call` returns. */
export type CapabilityCallOut = unknown;

/** Arguments of `capability_describe`. `capability_describe`'s arguments. */
export type CapabilityDescribeArgs = {
  /** Machine name or id. Needed only when the capability is granted on more than one machine. */
  machine?: string | null;
  /** The capability's name, as `capabilities_list` shows it. */
  name: string;
};

/** What `capability_describe` returns. */
export type CapabilityDescribeOut = {
  description: string;
  /** JSON schema of its arguments. */
  input: unknown;
  /**
   * It runs as a task without a time limit: the call answers `running`, and
   * `capability_result` how it ended. Absent: it does not.
   */
  long?: boolean;
  /** The machine's name. */
  machine: string;
  machine_id: string;
  name: string;
  /**
   * JSON schema of its result; null for one that answers `{stdout, stderr, exit_code}`, or, when
   * `long`, `{state, task, exit_code, signal, text}`.
   */
  output?: unknown;
  /** The risk its owner declared: a label, not a gate. */
  risk: string;
  /**
   * `ready`: it runs. `changed`: its definition is not the one granted, or it changed on the
   * machine; the owner has to confirm it before it runs again.
   */
  state: string;
  timeout_secs: number;
  /** A short line for a person; absent when its owner gave none. */
  title?: string | null;
};

/** Arguments of `capability_result`. `capability_result`'s arguments. */
export type CapabilityResultArgs = {
  /** The `call` of the answer that said `running`. */
  call: string;
  /** Stop the call instead of waiting for it. For programs: no agent is offered it. */
  stop?: boolean | null;
  /** Seconds to wait for the end, 0 to 45 (default 45; more counts as 45). */
  wait_secs?: number | null;
};

/** What `capability_result` returns. */
export type CapabilityResultOut = unknown;

/** Arguments of `docs_read`. */
export type DocsReadArgs = {
  /**
   * The page: `guides/connect`, `/guides/connect`, its docs.cmdop.ai address or the `.md`
   * link a page carries. Absent: the contents, every page with its path and title.
   */
  path?: string | null;
};

/** What `docs_read` returns. */
export type DocsReadOut = string;

/** Arguments of `feedback_send`. `feedback_send`'s arguments. */
export type FeedbackSendArgs = {
  area: Area;
  /**
   * At most 4000 characters, in CMDOP's terms: what you tried (tool, arguments in words),
   * what happened (the error code and message), what you expected or would find easier. No
   * tokens, keys, passwords, personal data or file contents: text that looks like a credential
   * is refused.
   */
  body: string;
  kind: Kind;
  /**
   * The computer it happened on (id or unique name, as `machines_list` shows it): only its
   * operating system is sent.
   */
  machine?: string | null;
  /** One line, at most 120 characters: what is wrong or what would be better. */
  title: string;
  /** The CMDOP tool it is about, by name (`fs_share`), if one. */
  tool?: string | null;
};

/** What `feedback_send` returns. */
export type FeedbackSendOut = {
  /** The report's id at CMDOP; a repeat answers the id of the report it repeats. */
  id: string;
  /** True: the same report came in the last 7 days and was counted on it. */
  repeat: boolean;
};

/** Arguments of `fs_share`. `fs_share`'s arguments. */
export type FsShareArgs = {
  /** How long the link works: `1h`, `1d` (default) or `7d`. */
  expires?: Lifetime;
  /** The computer: its id or unique name, as `machines_list` shows it. */
  machine: string;
  /** The file's absolute path on that computer. Folders are refused. */
  path: string;
};

/** What `fs_share` returns. */
export type FsShareOut = {
  /** When the link stops working, unix seconds. */
  expires_at: number;
  /** The file's name. */
  name: string;
  /** Bytes. */
  size: number;
  /** The media type the link serves. */
  type: string;
  /**
   * The link. It opens the file in the user's browser, signed in to their CMDOP page; give it
   * to them as it is.
   */
  url: string;
};

/** Arguments of `history_search`. */
export type HistorySearchArgs = {
  /** Author or its start: `owner`, `agent:` (every agent), `agent:<name>`. */
  author?: string | null;
  /** What to return. Default: tasks, sessions and calls. */
  kind?: HistoryKind[] | null;
  /** At most this many of each kind, newest first (default 50, at most 200). */
  limit?: number | null;
  /** Only this machine (name or id). */
  machine?: string | null;
  /** Started (sessions: last changed) at or after this time, unix seconds. */
  since?: number | null;
  /** Only this task (its row and the calls that started or named it; no sessions). */
  task?: number | null;
  /**
   * Text, any case. Tasks: the command, the folder or the error (another author's only for an
   * agent granted exec). Sessions: path, id, folder. Calls: the tool name.
   */
  text?: string | null;
  /** Started (sessions: last changed) before this time, unix seconds. */
  until?: number | null;
};

/** What `history_search` returns. */
export type HistorySearchOut = {
  /**
   * Only calls the server could read: calls from a paired client, encrypted end to end, are
   * left out.
   */
  calls?: CallView[] | null;
  /** Absent when `task` was given: a task has no sessions. */
  sessions?: SessionView[] | null;
  tasks?: ShownTask[] | null;
};

/** Arguments of `machine_info`. */
export type MachineInfoArgs = {
  /** The computer: its name or id. Left out: the only one that is online. */
  machine?: string | null;
};

/** What `machine_info` returns. */
export type MachineInfoOut = {
  /** `aarch64`, `x86_64`. */
  arch: string;
  id: string;
  /**
   * The internet address its link comes from: at home the router's, behind a VPN the VPN's, so it
   * is not always one to connect to. Null when `missing.ip` says why.
   */
  ip?: string | null;
  /**
   * What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`); null when it
   * did not say.
   */
  kind?: MachineKind | null;
  /** The name its owner gave it on the page; null when none, and `name` is `own_name`. */
  label?: string | null;
  /** Unix seconds of the last message from the machine. */
  last_seen: number;
  /** How good its link is; null while it is offline and when it was not measured lately. */
  link?: LinkView | null;
  /** Why a part above is null. */
  missing: Missing;
  /** What to call it: the name its owner gave it on the page, else the machine's own. */
  name: string;
  /** `macos`, `linux`, `windows`. */
  os: string;
  /** The name the machine gives itself. */
  own_name: string;
  /** The country its link comes from; null while it is offline and when it is not known. */
  place?: Place | null;
  /** The version of the cmdop program there. */
  program: string;
  /**
   * Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
   * takes calls; for any other, tell the user instead of retrying.
   */
  state: Presence;
  /** What the computer says of itself, as `sys_info` answers; null when `missing.system` says why. */
  system?: SysInfoOut | null;
};

/** Arguments of `machines_list`. No arguments. */
export type MachinesListArgs = Record<string, never>;

/** What `machines_list` returns. */
export type MachinesListOut = MachineRow[];

/** Arguments of `page_link`. */
export type PageLinkArgs = {
  /** One record in it, by the id other tools give: a task's, a preview's, a computer's. */
  id?: string | null;
  /** Only this computer's part of the page, by its id: for activity, previews and the like. */
  machine?: string | null;
  /** The page. */
  page: string;
};

/** What `page_link` returns. */
export type PageLinkOut = {
  /** Give it to the user as it is; it opens when they are signed in. */
  link: string;
};

/** Arguments of `preview_open`. `preview_open`'s argument. */
export type PreviewOpenArgs = {
  /** The preview's name, as `previews_list` shows it. */
  name: string;
};

/** What `preview_open` returns. */
export type PreviewOpenOut = {
  /**
   * Open this preview's sign-out confirmation in the same browser to end its agent session.
   * This regular URL contains no credential. Absent for a public preview.
   */
  end_session_url?: string | null;
  /** Unix time when the private pass stops opening. Absent for a public preview. */
  expires?: number | null;
  /**
   * Navigate here in your own browser. A private pass signs this browser into this preview as
   * the agent. It is secret and permits up to three opens within ten minutes.
   */
  url: string;
};

/** Arguments of `previews_list`. No arguments. */
export type PreviewsListArgs = Record<string, never>;

/** What `previews_list` returns. */
export type PreviewsListOut = PreviewRow[];

/** Arguments of `showtime_guide`. */
export type ShowtimeGuideArgs = {
  /** The language to speak to the user in, e.g. "Russian" or "de". Default: the user's. */
  language?: string | null;
  /** The stage machine's OS (`sys_info` `os`). Default: the notes for every OS. */
  os?: Os | null;
};

/** What `showtime_guide` returns. */
export type ShowtimeGuideOut = string;

/** Arguments of `tasks_list`. */
export type TasksListArgs = {
  /** Only this machine (name or id). Default: all machines. */
  machine?: string | null;
};

/** What `tasks_list` returns. */
export type TasksListOut = {
  /** Other processes on each online machine (`proc_list` there), by who started them. */
  outside: Picture[];
  /** Tasks started through cmdop that still run. */
  tasks: ShownTask[];
};

/** Which part of CMDOP it is about. */
export type Area = "install" | "connect" | "tools" | "files" | "previews" | "window" | "page" | "sdk" | "docs" | "billing" | "other";

export type CallView = {
  author: string;
  id: number;
  machine: string;
  machine_name: string;
  ms?: number | null;
  /**
   * `ok`, an error code, `cancelled` (the caller went away first) or `interrupted` (the
   * server stopped first); none while it runs.
   */
  outcome?: string | null;
  /**
   * The caller was refused (the grant, an OS permission or the app list said no), as opposed
   * to the tool failing.
   */
  refused: boolean;
  /**
   * Sealed end to end: the server never saw its arguments or answer. False for MCP
   * and the page, whose calls pass through the server in clear.
   */
  sealed: boolean;
  started: number;
  /**
   * The task the call started (`task_start`) or named (a plain `task_output` / `task_stop`);
   * none for other tools and for a sealed call that names a task.
   */
  task?: number | null;
  /** The token that made the call: an agent's id on `/api/agents`, or the owner's token. */
  token: number;
  tool: string;
};

/** One capability the caller holds, as `capabilities_list` shows it. */
export type CapabilityRow = {
  description: string;
  /** The machine's name. */
  machine: string;
  machine_id: string;
  name: string;
  /** The risk its owner declared: a label, not a gate. */
  risk: string;
  /**
   * `ready`: it runs. `changed`: its definition is not the one granted, or it changed on the
   * machine; the owner has to confirm it before it runs again.
   */
  state: string;
  /** A short line for a person; absent when its owner gave none. */
  title?: string | null;
};

/** What `history_search` returns. */
export type HistoryKind = "tasks" | "sessions" | "calls";

/** What the report is. */
export type Kind = "problem" | "friction" | "idea" | "docs";

/** A link's lifetime. */
export type Lifetime = "1h" | "1d" | "7d";

/** One measurement of a machine's link, as the server last received it. */
export type LinkView = {
  /** Unix seconds when the server received it. */
  at: number;
  /**
   * Why, beside `fair` and `poor`: `far` (it is always this slow: nothing is wrong), `uneven`,
   * `losing` (pings get no answer) or `slow_now` (slower than it can be). Left out when it is
   * not known, and from an older program.
   */
  cause?: Cause | null;
  /**
   * The connection keeps breaking and comes back, whatever the numbers say; then the grade is
   * `poor` with no cause. Left out otherwise.
   */
  dropping?: boolean;
  /**
   * `measuring`, `good`, `fair` or `poor`; the machine worsens it at once and improves it only
   * after it held.
   */
  grade: Grade;
  /** How much the round trip varies, milliseconds. */
  jitter_ms: number;
  /** Share of the machine's last 20 pings that got no answer in time, 0–100. */
  loss_pct: number;
  /** The fastest round trip since it connected, milliseconds: what the distance alone takes. */
  min_rtt_ms?: number | null;
  /** The smoothed round trip from the machine to this server and back, milliseconds. */
  rtt_ms: number;
  /**
   * How fast the line between the computer and this server is, learned from files and previews
   * that crossed it. Left out until one was large enough to show it: not known, not slow.
   */
  speed?: LinkSpeed | null;
};

/** The kind of computer a machine runs on. */
export type MachineKind = ("laptop" | "desktop") | "container" | "vm" | "server";

/** One row of `machines_list`: the machine as `/api/v1/machines` shows it, and its activity. */
export type MachineRow = {
  /** The last 7 days' counts; absent when the server's store could not count them. */
  activity?: Activity | null;
  arch: string;
  /**
   * Whether a newer CMDOP release than `program` is published. Null when this server cannot
   * say (it does not follow releases, as a self-hosted server may not) or `program` is not a
   * release version.
   */
  behind?: boolean | null;
  /**
   * The machine's key for sealed calls. A client trusts it only with `box_sig`, checked
   * against the machine id it pinned.
   */
  box_key?: string | null;
  box_sig?: string | null;
  /**
   * The commit its program was built from (12 hex digits), as it said on its current or last
   * link since the server started; null from an older program or before it dialled in.
   */
  commit?: string | null;
  /**
   * What runs it when `kind` is `container` (`docker`, `podman`, `lxc`, `kubernetes`), as it
   * said on its last link. Left out when it did not say: an older program, another kind, or it
   * could not tell (containerd alone, systemd-nspawn).
   */
  container_runtime?: ContainerRuntime | null;
  /**
   * Its program had changes not in `commit` (a developer's build). Not required in the
   * document, so a client also reads a row from an older server, which sends none.
   */
  dirty: boolean;
  epoch: number;
  id: string;
  /**
   * What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`), as it said
   * on its last link. Left out when it did not say: an older program, or it could not tell.
   */
  kind?: MachineKind | null;
  /** The name its owner gave it on the page; null when none, and `name` is `own_name`. */
  label?: string | null;
  /** Unix seconds of the last message from the machine. */
  last_seen: number;
  /**
   * How good its link is, as the machine measured its keepalive round trips (machine presence
   * P6). Left out while it is offline, before its first measurement on this link, when the last
   * one is older than three minutes, and from a program that does not measure (before 0.1.32).
   */
  link?: LinkView | null;
  /** What to call it: the name its owner gave it on the page, else the machine's own. */
  name: string;
  /**
   * The newest published CMDOP release this server knows, `0.1.10`; null when it knows none.
   * The same on every row.
   */
  newest_release?: string | null;
  /**
   * It has a live link (it may still be `stale` or `paused`; `state` says whether it can
   * take a call).
   */
  online: boolean;
  os: string;
  /** The name the machine gives itself (`machine.json` `name`), from its last `Hello`. */
  own_name: string;
  /**
   * Whether its owner paused it (no tool runs there), as the machine reported on its live
   * link; null while it is offline, or when its program is too old to report.
   */
  paused?: boolean | null;
  /**
   * Where the edge saw its live link (world map R2); null while offline or when the edge gave
   * no country. Not required: an older server sends none.
   */
  place?: Place | null;
  program: string;
  /** Unix seconds: when the current link came up, or when the machine was last seen. */
  since: number;
  /**
   * Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
   * takes calls; for any other, tell the user instead of retrying.
   */
  state: Presence;
  /**
   * How far that stop has come, as the machine checked it; null while it is not paused, and when
   * it did not say (an older program, or a stop from before its start): then it is plain paused.
   */
  stop?: StopState | null;
  /** Tools the machine runs, as it announced them on its current or last link. */
  tools: string[];
  /**
   * Risk classes a call from the page or MCP may use on this machine: what its own ceiling
   * allows, which no agent's grant can exceed. As the machine reported on its live link; null
   * while it is offline, or when its program is too old to report.
   */
  unpaired_risks?: string[] | null;
};

/** Why a part of the answer is null. A part that is there has no word here. */
export type Missing = {
  ip?: NoIp | null;
  system?: NoSystem | null;
};

/** The operating systems with notes. Windows has none until it has a machine program (V4). */
export type Os = "macos" | "linux";

/** One machine's picture, or why there is none. */
export type Picture = {
  error?: string | null;
  machine: string;
  machine_name: string;
  /** Processes of "the machine itself" (apps, daemons), only counted. */
  others: number;
  procs: ProcView[];
};

/**
 * Where the edge saw a machine. Never "where you are": the edge's country and town of the address
 * it served, which a VPN or a relay moves.
 */
export type Place = {
  /** ISO 3166-1 alpha-2, as the edge gave it. */
  country: string;
  /** Unix seconds. */
  observed_at: number;
  source: PlaceSource;
};

/**
 * Whether a machine can take a call now, the one answer the page, the app, MCP, the SDK and the
 * refusals give (machine-presence V1). It is derived from the time of the machine's last
 * envelope, never from WebSocket control frames, so a proxy that pings cannot keep a gone
 * machine looking alive.
 */
export type Presence = "online" | "stale" | "offline" | "paused";

/**
 * One preview with its share links, as the server tool `previews_list` gives it to an agent
 * (http-gate G5g): a link's note, expiry, state and browsers, never its address or code.
 */
export type PreviewRow = {
  /** Close works now: its machine is online with a program that closes on the owner's word. */
  closable: boolean;
  /**
   * This server's path of its icon (`/api/v1/previews/{id}/icon`, [`icon`], P4), never the
   * app's URL: present while its machine is online and no fresh "no icon" is known. The route
   * may still answer 404.
   */
  icon?: string | null;
  id: number;
  /**
   * The HTTP status of that answer: 500 or more is an app that answers and is broken. Kept in
   * memory: none when it is not known, also after the server started.
   */
  last_answer_status?: number | null;
  /**
   * When its app last answered a check, Unix seconds, to within five minutes; the server checks
   * the open previews of connected computers about every 20 minutes ([`watch`]). None when it
   * was not seen to answer since the preview took its port. A computer that is off is not
   * checked, so an old time alone does not say that the app is stopped: see `response`.
   */
  last_answered_at?: number | null;
  /**
   * When the server last asked its app for an answer, whatever came back, Unix seconds; never
   * before `last_answered_at`. A check that did not reach the app (its computer off, paused or
   * busy) does not count. Kept in memory, except the time of an answer: none means not asked
   * since the server started or since the preview took its port, not that the app is stopped.
   */
  last_checked_at?: number | null;
  /**
   * The gate's last request to it, Unix seconds: exact since the server started, else the
   * start of the last hour with a request in the past week; none when there was none.
   */
  last_request_at?: number | null;
  machine: PreviewMachine;
  name: string;
  /** Unix seconds. */
  opened_at: number;
  port: number;
  /**
   * The last check of whether its app answers ([`response`], P6), while fresh and over the
   * machine's current link; none when unchecked, expired or the link changed since.
   */
  response?: PreviewResponse | null;
  /** Its share links, newest first: the live ones and those that ended within a week. */
  shares: ShareView[];
  /** Browsers signed in now (the owner's, guests' through links, agents'). */
  signed_in: number;
  /** Of `signed_in`, the browsers signed in as an agent (http-gate G5j). */
  signed_in_agents: number;
  /**
   * Where it comes from on its machine: `cmdop expose` or a container's label; none when the
   * machine has not said (an older program, or not announced since the server started).
   */
  source?: PreviewSource | null;
  /** The owner title, observed app title, declared name or host, in that order. */
  title?: string;
  /** A custom title set by the owner, if any. */
  title_override?: string | null;
  /** `https://<name>-<workspace>.<gate zone>`. */
  url: string;
  visibility: Visibility;
};

export type ReachedMachine = {
  id: string;
  name: string;
};

/** A kept vendor session file, or a run of the agent dock (`dock` set), as history shows it. */
export type SessionView = {
  author: string;
  cwd?: string | null;
  /** Set when this row is a dock run, not a vendor file. */
  dock?: DockRunView | null;
  gone: boolean;
  kept: boolean;
  machine: string;
  machine_name: string;
  modified: number;
  path: string;
  session: string;
  size: number;
  vendor: string;
};

/** A task as the caller may see it. */
export type ShownTask = {
  argv?: string[];
  author: string;
  code?: number | null;
  created: number;
  cwd?: string | null;
  ended?: number | null;
  error?: string | null;
  hidden?: string | null;
  id: number;
  machine: string;
  machine_name: string;
  pid?: number | null;
  /**
   * Started by a call from a paired client, encrypted end to end: the server never saw the
   * command, so `argv` is empty.
   */
  sealed: boolean;
  signal?: number | null;
  state: TaskState;
};

export type SysInfoOut = {
  /** `aarch64`, `x86_64`. */
  arch: string;
  /**
   * The commit that program was built from, 12 hex digits. Absent from an older program and
   * from a build made outside git.
   */
  commit?: string | null;
  cpus: number;
  /** That build had changes not in `commit` (a developer's build). */
  dirty?: boolean;
  /** Mounted file systems with their space, in bytes. */
  disks: Disk[];
  home?: string | null;
  hostname: string;
  kernel?: string | null;
  memory_available: number;
  memory_total: number;
  /** `macos`, `linux`, `windows`. */
  os: string;
  /** OS release, for example `15.5` or `Ubuntu 24.04`. */
  os_version?: string | null;
  /** The version of the cmdop program that answered, `0.1.18`. Absent from an older program. */
  program?: string | null;
  /** Seconds since boot. */
  uptime: number;
  /** The user the machine program runs as. */
  user?: string | null;
};

export type Activity = {
  /**
   * Tool calls the server could read made to it since `since`; calls from a paired client,
   * encrypted end to end, are not counted.
   */
  calls: number;
  /** Unix seconds. */
  since: number;
  /** Tasks started on the machine since `since`. */
  tasks: number;
};

/** Why a link is `fair` or `poor`. */
export type Cause = "far" | "uneven" | "losing" | "slow_now" | "unknown";

/** The runtime a container machine runs under. */
export type ContainerRuntime = ("docker" | "podman") | "lxc" | "kubernetes";

export type Disk = {
  available: number;
  mount: string;
  total: number;
};

/**
 * A run of the owner's agent dock on that machine (persistent context S4), from the app's
 * `dock.log`: start, stop and exit only, never keystrokes or output.
 */
export type DockRunView = {
  /** Unix milliseconds; absent while it runs, or when the app quit first (`exit` is `lost`). */
  ended?: number | null;
  /** The exit code, `signal`, or `lost`. */
  exit?: string | null;
  /** Unix milliseconds. */
  started: number;
};

/** The link in one word. `measuring` until the machine has enough round trips to say. */
export type Grade = ("measuring" | "good" | "fair" | "poor") | "unknown";

/**
 * The speed of the line between a computer and its server, learned from transfers that happened
 * anyway. A side that is absent is not known.
 */
export type LinkSpeed = {
  /** Toward the computer. */
  down?: LinkRate | null;
  /** From the computer. */
  up?: LinkRate | null;
};

/** Why the address is not told. */
export type NoIp = "needs_sdk" | "needs_exec" | "needs_network" | "offline" | "paused" | "not_seen";

/** Why the computer did not say its part. */
export type NoSystem = "offline" | "paused" | "denied" | "timed_out" | "failed";

/**
 * Who says where: `edge` (Cloudflare's `CF-IPCountry`), or `server`: the machine linked to the
 * server directly, past the edge, and has the place the server's operator set (`place` and
 * `city` in `server.toml`): "beside the server", not an observation of the machine.
 */
export type PlaceSource = "edge" | "server";

/** A preview's machine. */
export type PreviewMachine = {
  id: string;
  name: string;
  online: boolean;
};

/** One check of a preview's app, as the server saw it. */
export type PreviewResponse = {
  /** When the server saw it, Unix seconds (for `checking` and `not_checked`: when it was asked). */
  checked_at: number;
  /**
   * Not to be shown after this, Unix seconds; always later than `checked_at`. For `checking`
   * and `not_checked`, when to ask again.
   */
  expires_at: number;
  outcome: ResponseOutcome;
  /** The app's HTTP status, for `answers` only. */
  status?: number | null;
};

/** Where a preview comes from on its machine (preview-duplicates D6). */
export type PreviewSource = "expose" | "label";

/** A process cmdop did not start, with who did. */
export type ProcView = {
  argv: string[];
  author: string;
  cwd?: string | null;
  machine: string;
  machine_name: string;
  pid: number;
  started: number;
};

/** One share link, as listed: never its address, which was shown once. */
export type ShareView = {
  /** Browsers signed in through it now. */
  browsers: number;
  created_at: number;
  expires_at: number;
  id: number;
  last_used_at?: number | null;
  note: string;
  revoked_at?: number | null;
  state: ShareState;
};

/** Where a stop stands. */
export type StopState = "stopping" | "stopped" | "not_confirmed";

/** Where a task is in its life. The store keeps it as text (`cmdop-store` writes only these five). */
export type TaskState = "running" | "starting" | "ended" | "failed" | "lost";

/** Who may open a preview. */
export type Visibility = "private" | "public";

/** The speed of the line one way. */
export type LinkRate = {
  /** Unix seconds of the transfer that showed it. */
  at: number;
  /** The line was not the limit when this was seen: it does at least this. */
  at_least: boolean;
  /** Bits a second. A file of `size` bytes takes about `size * 11 / bits_per_s` seconds. */
  bits_per_s: number;
};

/** What a check found. Only `answers` says the app answered; only `app_stopped` says it did not. */
export type ResponseOutcome = "answers" | "app_stopped" | "timeout" | "bad_answer" | "machine_offline" | "machine_paused" | "busy" | "unavailable" | "checking" | "not_checked";

/** Where a share link stands. */
export type ShareState = "live" | "expired" | "revoked";

/** Every tool the server answers itself: its arguments and its result. */
export interface ServerToolMap {
  access_get: { args: AccessGetArgs; out: AccessGetOut };
  access_reduce: { args: AccessReduceArgs; out: AccessReduceOut };
  capabilities_list: { args: CapabilitiesListArgs; out: CapabilitiesListOut };
  capability_call: { args: CapabilityCallArgs; out: CapabilityCallOut };
  capability_describe: { args: CapabilityDescribeArgs; out: CapabilityDescribeOut };
  capability_result: { args: CapabilityResultArgs; out: CapabilityResultOut };
  docs_read: { args: DocsReadArgs; out: DocsReadOut };
  feedback_send: { args: FeedbackSendArgs; out: FeedbackSendOut };
  fs_share: { args: FsShareArgs; out: FsShareOut };
  history_search: { args: HistorySearchArgs; out: HistorySearchOut };
  machine_info: { args: MachineInfoArgs; out: MachineInfoOut };
  machines_list: { args: MachinesListArgs; out: MachinesListOut };
  page_link: { args: PageLinkArgs; out: PageLinkOut };
  preview_open: { args: PreviewOpenArgs; out: PreviewOpenOut };
  previews_list: { args: PreviewsListArgs; out: PreviewsListOut };
  showtime_guide: { args: ShowtimeGuideArgs; out: ShowtimeGuideOut };
  tasks_list: { args: TasksListArgs; out: TasksListOut };
}

export type ServerToolName = keyof ServerToolMap;

/** Title and description of every server tool, as the server lists them. */
export const SERVER_TOOLS = {
  access_get: { title: "Show your access", description: "Your own access: classes, machines, expiry, what is missing. Look here when denied." },
  access_reduce: { title: "Give up access", description: "Give up access when the user asks. Only the owner gives it back." },
  capabilities_list: { title: "List capabilities", description: "Owner functions you may run on online machines: name, machine, risk, `state` (changed: waits for the owner)." },
  capability_call: { title: "Run a capability", description: "Run a capability from capabilities_list by `name` with `args` (see capability_describe)." },
  capability_describe: { title: "Describe a capability", description: "A capability's input and output schemas and time limit." },
  capability_result: { title: "Get a capability's result", description: "The result of a capability that answered `running`, by its `call`. Ask again while it runs." },
  docs_read: { title: "Read the docs", description: "Call before answering how CMDOP works, is set up or is priced: no `path` lists the pages of docs.cmdop.ai; a `path` returns one as Markdown." },
  feedback_send: { title: "Tell CMDOP's developers", description: "Report a problem, friction, idea or wrong docs you hit while using CMDOP to its developers. Read docs_read help/agent-feedback first; never include secrets or file contents." },
  fs_share: { title: "Share a file", description: "A link for the user to one file of a computer, opened on their CMDOP page; audio and video play there. Lasts 1h, 1d (default) or 7d." },
  history_search: { title: "Search history", description: "Past tasks, calls and agent sessions by machine, author, task, time and text. Call arguments: journal_search." },
  machine_info: { title: "Show one machine", description: "One machine: its row and sys_info, offline too." },
  machines_list: { title: "List machines", description: "The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`, `link`. Only online ones take calls." },
  page_link: { title: "Link to Workspace", description: "Link to a Workspace page or record, for the user." },
  preview_open: { title: "Open a preview in your browser", description: "Open a name from previews_list in your own browser. Navigate to the returned URL. A private link signs you in as this agent for that preview. Keep it secret; open within 10 min." },
  previews_list: { title: "List previews", description: "Find previews on machines you can reach. Needs 'Open previews' (http). To test one, pass its name to preview_open." },
  showtime_guide: { title: "Showtime guide", description: "Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines." },
  tasks_list: { title: "List running work", description: "Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search." },
} as const satisfies Record<ServerToolName, { title: string; description: string }>;

export const SERVER_TOOL_NAMES = ["access_get","access_reduce","capabilities_list","capability_call","capability_describe","capability_result","docs_read","feedback_send","fs_share","history_search","machine_info","machines_list","page_link","preview_open","previews_list","showtime_guide","tasks_list"] as const satisfies readonly ServerToolName[];

/** The short forms of the client (`gen/forms.json`, `client_forms`), each with the tool it calls. */
export const SERVER_FORMS = [{"name":"capability","tool":"capability_call"}] as const satisfies readonly { name: string; tool: ServerToolName }[];

/**
 * The server tools as client methods (`cmdop.showtime_guide()`): no machine, never sealed. `capability_call` goes on
 * to a machine, so a client that seals refuses it.
 */
export interface ServerMethods<O> {
  /** Your own access: classes, machines, expiry, what is missing. Look here when denied. */
  access_get(args?: AccessGetArgs, opts?: O): Promise<AccessGetOut>;
  /** Give up access when the user asks. Only the owner gives it back. */
  access_reduce(args?: AccessReduceArgs, opts?: O): Promise<AccessReduceOut>;
  /** Owner functions you may run on online machines: name, machine, risk, `state` (changed: waits for the owner). */
  capabilities_list(args?: CapabilitiesListArgs, opts?: O): Promise<CapabilitiesListOut>;
  /** Run a capability from capabilities_list by `name` with `args` (see capability_describe). */
  capability_call(args: CapabilityCallArgs, opts?: O): Promise<CapabilityCallOut>;
  /** A capability's input and output schemas and time limit. */
  capability_describe(args: CapabilityDescribeArgs, opts?: O): Promise<CapabilityDescribeOut>;
  /** The result of a capability that answered `running`, by its `call`. Ask again while it runs. */
  capability_result(args: CapabilityResultArgs, opts?: O): Promise<CapabilityResultOut>;
  /** Call before answering how CMDOP works, is set up or is priced: no `path` lists the pages of docs.cmdop.ai; a `path` returns one as Markdown. */
  docs_read(args?: DocsReadArgs, opts?: O): Promise<DocsReadOut>;
  /** Report a problem, friction, idea or wrong docs you hit while using CMDOP to its developers. Read docs_read help/agent-feedback first; never include secrets or file contents. */
  feedback_send(args: FeedbackSendArgs, opts?: O): Promise<FeedbackSendOut>;
  /** A link for the user to one file of a computer, opened on their CMDOP page; audio and video play there. Lasts 1h, 1d (default) or 7d. */
  fs_share(args: FsShareArgs, opts?: O): Promise<FsShareOut>;
  /** Past tasks, calls and agent sessions by machine, author, task, time and text. Call arguments: journal_search. */
  history_search(args?: HistorySearchArgs, opts?: O): Promise<HistorySearchOut>;
  /** One machine: its row and sys_info, offline too. */
  machine_info(args?: MachineInfoArgs, opts?: O): Promise<MachineInfoOut>;
  /** The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`, `link`. Only online ones take calls. */
  machines_list(args?: MachinesListArgs, opts?: O): Promise<MachinesListOut>;
  /** Link to a Workspace page or record, for the user. */
  page_link(args: PageLinkArgs, opts?: O): Promise<PageLinkOut>;
  /** Open a name from previews_list in your own browser. Navigate to the returned URL. A private link signs you in as this agent for that preview. Keep it secret; open within 10 min. */
  preview_open(args: PreviewOpenArgs, opts?: O): Promise<PreviewOpenOut>;
  /** Find previews on machines you can reach. Needs 'Open previews' (http). To test one, pass its name to preview_open. */
  previews_list(args?: PreviewsListArgs, opts?: O): Promise<PreviewsListOut>;
  /** Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines. */
  showtime_guide(args?: ShowtimeGuideArgs, opts?: O): Promise<ShowtimeGuideOut>;
  /** Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search. */
  tasks_list(args?: TasksListArgs, opts?: O): Promise<TasksListOut>;
  /** Runs a function the owner of a machine declared and granted to this token; its answer as JSON, also when it takes minutes. `machine`: only when granted on more than one. `deadline`: how long to wait, ten minutes by default; past it, or when you stop waiting, the call is stopped. A function its owner declared `long` is a task without a time limit: past `deadline` it goes on, the answer says `running` with its `call`, and `capability_result` looks again. */
  capability(name: string, args?: Record<string, unknown>, opts?: O & { machine?: string }): Promise<CapabilityCallOut>;
}
