// Generated from cmdop/crates/tools/tools.schema.json (sha256 f7345132ed5adad8, cmdop 0.1.79) by exports/sdk/gen/gen.ts. Do not edit.

/** Every tool under its group (`box.fs.read` is `fs_read`), and the short forms of `gen/forms.json`. */

import type { Run } from "../client.ts";
import type { Screenshot } from "../screen.ts";
import type { ServerToolMap, ServerToolName } from "./server.gen.ts";
import type { ToolMap, ToolName } from "./tools.gen.ts";

/** Group, then method, then the tool it calls. */
export const GROUPS = {
  agent: { cancel: "agent_cancel", list: "agent_list", prompt: "agent_prompt", sessions: "agent_sessions" },
  app: { open: "app_open" },
  control: { release: "control_release" },
  disk: { clean: "disk_clean", usage: "disk_usage" },
  exec: { run: "exec_run" },
  fs: { delete: "fs_delete", edit: "fs_edit", list: "fs_list", read: "fs_read", search: "fs_search", stat: "fs_stat", upload_abort: "fs_upload_abort", upload_begin: "fs_upload_begin", upload_chunk: "fs_upload_chunk", upload_commit: "fs_upload_commit", upload_status: "fs_upload_status", write: "fs_write" },
  journal: { search: "journal_search" },
  key: { press: "key_press" },
  person: { ask: "person_ask" },
  pointer: { click: "pointer_click", drag: "pointer_drag", move: "pointer_move", scroll: "pointer_scroll" },
  proc: { kill: "proc_kill", list: "proc_list" },
  screen: { capture: "screen_capture", info: "screen_info" },
  sys: { info: "sys_info", metrics: "sys_metrics" },
  task: { output: "task_output", start: "task_start", stop: "task_stop" },
  text: { type: "text_type" },
  ui: { act: "ui_act", snapshot: "ui_snapshot", wait: "ui_wait" },
  window: { list: "window_list" },
} as const satisfies Record<string, Record<string, ToolName>>;

export type GroupName = keyof typeof GROUPS;

type ToolOf<G extends GroupName, M extends keyof (typeof GROUPS)[G]> = (typeof GROUPS)[G][M] & ToolName;

/** One tool as a method. A tool that must have no argument is called without any: `box.sys.info()`. */
export type Method<N extends ToolName, O> = {} extends ToolMap[N]["args"]
  ? (args?: ToolMap[N]["args"], opts?: O) => Promise<ToolMap[N]["out"]>
  : (args: ToolMap[N]["args"], opts?: O) => Promise<ToolMap[N]["out"]>;

/** The methods of every group; `O` is the per-call options type. */
export type Groups<O> = {
  readonly [G in GroupName]: {
    readonly [M in keyof (typeof GROUPS)[G]]: Method<ToolOf<G, M>, O>;
  };
};

/** How a short form is called: its tool, the positional arguments in order, whether it streams, its decoder. */
export interface FormSpec {
  readonly name: string;
  readonly tool: ToolName;
  readonly positional: readonly string[];
  readonly stream: boolean;
  readonly result: "raw" | "screenshot";
}

export const FORMS = [
  { name: "run", tool: "exec_run", positional: ["command"], stream: false, result: "raw" },
  { name: "stream", tool: "exec_run", positional: ["command"], stream: true, result: "raw" },
  { name: "screenshot", tool: "screen_capture", positional: [], stream: false, result: "screenshot" },
] as const satisfies readonly FormSpec[];

/** The short forms that ask the server about the machine, each with the tool it calls. */
export const MACHINE_FORMS = [{"name":"info","tool":"machine_info"}] as const satisfies readonly { name: string; tool: ServerToolName }[];

/** The short forms as methods; `O` is the per-call options type. */
export type Forms<O> = {
  /** `exec_run` with a shell command line. */
  run(command: string, args?: Omit<ToolMap["exec_run"]["args"], "command" | "argv">, opts?: O): Promise<ToolMap["exec_run"]["out"]>;
  /** `exec_run` with its output as it comes. Breaking out of the loop or cancelling stops the command. */
  stream(command: string, args?: Omit<ToolMap["exec_run"]["args"], "command" | "argv">, opts?: O): Run<ToolMap["exec_run"]["out"]>;
  /** `screen_capture` with the picture decoded. Needs the `screen` grant and `screen` in the machine's ceiling. */
  screenshot(args?: ToolMap["screen_capture"]["args"], opts?: O): Promise<Screenshot>;
  /** Everything about this machine in one call: its name, state, place and `ip`, and in `system` what `sys_info` answers. A machine that is offline is an answer too: the part that is not there is null, and `missing` says why. */
  info(opts?: O): Promise<ServerToolMap["machine_info"]["out"]>;
};
