// Generated from cmdop/crates/tools/tools.schema.json (sha256 4cc20d0581dab654, cmdop 0.1.32) by exports/sdk/gen/gen.ts. Do not edit.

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

/** Arguments of `machines_list`. No arguments. */
export type MachinesListArgs = Record<string, never>;

/** What `machines_list` returns. */
export type MachinesListOut = MachineRow[];

/** Arguments of `preview_open`. `preview_open`'s argument. */
export type PreviewOpenArgs = {
  /** The preview's name, as `previews_list` shows it. */
  name: string;
};

/** What `preview_open` returns. */
export type PreviewOpenOut = {
  /** When the link stops opening (unix seconds); absent for a public preview's own address. */
  expires?: number | null;
  /**
   * Open it in your own browser. A private preview's link is one-time: it signs that browser
   * in to this preview as you, works up to 3 times within 10 minutes, and is a secret.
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

/** What `history_search` returns. */
export type HistoryKind = "tasks" | "sessions" | "calls";

/** What the report is. */
export type Kind = "problem" | "friction" | "idea" | "docs";

/** A link's lifetime. */
export type Lifetime = "1h" | "1d" | "7d";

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
  program: string;
  /** Unix seconds: when the current link came up, or when the machine was last seen. */
  since: number;
  /**
   * Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
   * takes calls; for any other, tell the user instead of retrying.
   */
  state: Presence;
  /** Tools the machine runs, as it announced them on its current or last link. */
  tools: string[];
  /**
   * Risk classes a call from the page or MCP may use on this machine: what its own ceiling
   * allows, which no agent's grant can exceed. As the machine reported on its live link; null
   * while it is offline, or when its program is too old to report.
   */
  unpaired_risks?: string[] | null;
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
 * One preview with its share links, as the server tool `previews_list` gives it to an agent
 * (http-gate G5g): a link's note, expiry, state and browsers, never its address or code.
 */
export type PreviewRow = {
  /** Close works now: its machine is online with a program that closes on the owner's word. */
  closable: boolean;
  id: number;
  machine: PreviewMachine;
  name: string;
  /** Unix seconds. */
  opened_at: number;
  port: number;
  /** Its share links, newest first: the live ones and those that ended within a week. */
  shares: ShareView[];
  /** Browsers signed in now (the owner's, guests' through links, agents'). */
  signed_in: number;
  /** Of `signed_in`, the browsers signed in as an agent (http-gate G5j). */
  signed_in_agents: number;
  /** `https://<name>-<address>.<gate zone>`. */
  url: string;
  visibility: Visibility;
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

/** One measurement of a machine's link, as the server last received it. */
export type LinkView = {
  /** Unix seconds when the server received it. */
  at: number;
  /**
   * `measuring`, `good`, `fair` or `poor`; the machine worsens it at once and improves it only
   * after it held.
   */
  grade: Grade;
  /** How much the round trip varies, milliseconds. */
  jitter_ms: number;
  /** Share of the machine's last 20 pings that got no answer in time, 0–100. */
  loss_pct: number;
  /** The smoothed round trip from the machine to this server and back, milliseconds. */
  rtt_ms: number;
};

/** The kind of computer a machine runs on. */
export type MachineKind = ("laptop" | "desktop") | "container" | "vm" | "server";

/**
 * Whether a machine can take a call now, the one answer the page, the app, MCP, the SDK and the
 * refusals give (machine-presence V1). It is derived from the time of the machine's last
 * envelope, never from WebSocket control frames, so a proxy that pings cannot keep a gone
 * machine looking alive.
 */
export type Presence = "online" | "stale" | "offline" | "paused";

/** A preview's machine. */
export type PreviewMachine = {
  id: string;
  name: string;
  online: boolean;
};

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

/** Where a task is in its life. The store keeps it as text (`cmdop-store` writes only these five). */
export type TaskState = "running" | "starting" | "ended" | "failed" | "lost";

/** Who may open a preview. */
export type Visibility = "private" | "public";

/** The link in one word. `measuring` until the machine has enough round trips to say. */
export type Grade = ("measuring" | "good" | "fair" | "poor") | "unknown";

/** Where a share link stands. */
export type ShareState = "live" | "expired" | "revoked";

/** Every tool the server answers itself: its arguments and its result. */
export interface ServerToolMap {
  docs_read: { args: DocsReadArgs; out: DocsReadOut };
  feedback_send: { args: FeedbackSendArgs; out: FeedbackSendOut };
  fs_share: { args: FsShareArgs; out: FsShareOut };
  history_search: { args: HistorySearchArgs; out: HistorySearchOut };
  machines_list: { args: MachinesListArgs; out: MachinesListOut };
  preview_open: { args: PreviewOpenArgs; out: PreviewOpenOut };
  previews_list: { args: PreviewsListArgs; out: PreviewsListOut };
  showtime_guide: { args: ShowtimeGuideArgs; out: ShowtimeGuideOut };
  tasks_list: { args: TasksListArgs; out: TasksListOut };
}

export type ServerToolName = keyof ServerToolMap;

/** Title and description of every server tool, as the server lists them. */
export const SERVER_TOOLS = {
  docs_read: { title: "Read the docs", description: "Call before answering how CMDOP works, is set up or is priced: no `path` lists the pages of docs.cmdop.ai; a `path` returns one as Markdown." },
  feedback_send: { title: "Tell CMDOP's developers", description: "Report a problem, friction, idea or wrong docs you hit while using CMDOP to its developers. Read docs_read help/agent-feedback first; never include secrets or file contents." },
  fs_share: { title: "Share a file", description: "A link for the user to one file of a computer, opened on their CMDOP page; audio and video play there. Lasts 1h, 1d (default) or 7d." },
  history_search: { title: "Search history", description: "Past tasks, calls and agent sessions by machine, author, task, time and text, newest first. Call arguments: journal_search." },
  machines_list: { title: "List machines", description: "The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`. Only online ones take calls." },
  preview_open: { title: "Open a preview in your browser", description: "Needs http. A secret 10-minute link to see a preview in your own browser." },
  previews_list: { title: "List previews", description: "Needs http. Previews: address, port, visibility, share links (never the link)." },
  showtime_guide: { title: "Showtime guide", description: "Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines." },
  tasks_list: { title: "List running work", description: "Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search." },
} as const satisfies Record<ServerToolName, { title: string; description: string }>;

export const SERVER_TOOL_NAMES = ["docs_read","feedback_send","fs_share","history_search","machines_list","preview_open","previews_list","showtime_guide","tasks_list"] as const satisfies readonly ServerToolName[];

/** The server tools as client methods (`cmdop.showtime_guide()`): no machine, never sealed. */
export interface ServerMethods<O> {
  /** Call before answering how CMDOP works, is set up or is priced: no `path` lists the pages of docs.cmdop.ai; a `path` returns one as Markdown. */
  docs_read(args?: DocsReadArgs, opts?: O): Promise<DocsReadOut>;
  /** Report a problem, friction, idea or wrong docs you hit while using CMDOP to its developers. Read docs_read help/agent-feedback first; never include secrets or file contents. */
  feedback_send(args: FeedbackSendArgs, opts?: O): Promise<FeedbackSendOut>;
  /** A link for the user to one file of a computer, opened on their CMDOP page; audio and video play there. Lasts 1h, 1d (default) or 7d. */
  fs_share(args: FsShareArgs, opts?: O): Promise<FsShareOut>;
  /** Past tasks, calls and agent sessions by machine, author, task, time and text, newest first. Call arguments: journal_search. */
  history_search(args?: HistorySearchArgs, opts?: O): Promise<HistorySearchOut>;
  /** The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`. Only online ones take calls. */
  machines_list(args?: MachinesListArgs, opts?: O): Promise<MachinesListOut>;
  /** Needs http. A secret 10-minute link to see a preview in your own browser. */
  preview_open(args: PreviewOpenArgs, opts?: O): Promise<PreviewOpenOut>;
  /** Needs http. Previews: address, port, visibility, share links (never the link). */
  previews_list(args?: PreviewsListArgs, opts?: O): Promise<PreviewsListOut>;
  /** Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines. */
  showtime_guide(args?: ShowtimeGuideArgs, opts?: O): Promise<ShowtimeGuideOut>;
  /** Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search. */
  tasks_list(args?: TasksListArgs, opts?: O): Promise<TasksListOut>;
}
