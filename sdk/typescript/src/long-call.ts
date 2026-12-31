/**
 * A capability that takes minutes, as one call with one answer. No proxy and few clients keep a silent request open that
 * long, so the server is asked to hand the call over after 45 seconds (`wait_secs`), and `capability_result` is asked
 * for its result until it ends. Nothing is started twice: only the look for a result is repeated.
 *
 * A capability that its owner declared `long` runs as a task without a time limit. Past the deadline it goes on, so the
 * answer is then the server's `{ state: "running", call, task, … }` and no error; `capability_result` looks again.
 */

import type { Carrier } from "./carriers/carrier.ts";
import type { Answer } from "./generated/call.gen.ts";
import type { ServerToolName } from "./generated/server.gen.ts";

/** How long a caller waits who names no deadline: as long as a capability may take. */
export const LONG_DEADLINE_MS = 600_000;
/** The longest one request waits, the server's own bound. */
const WAIT_SECS = 45;
/** What a request may take beyond its wait before it counts as lost. */
const SLACK_MS = 15_000;
/** Looks for a result that may be lost on the way, one after the other, and the pause between them. */
const TRIES = 3;
const PAUSE_MS = 1_000;

export interface LongCallOptions {
  deadline?: number | undefined;
  signal?: AbortSignal | undefined;
}

/** A server from before the hand-over refuses the argument by this text, before it runs anything. */
const isOlder = (a: Answer): boolean => "error" in a && a.error.code === "bad_args" && a.error.message.includes("unknown field `wait_secs`");

/** The answer of a run that is a task: it names the task. */
const isTask = (a: Answer): boolean => "ok" in a && typeof (a.ok as { task?: unknown } | null)?.task === "number";

const pause = (ms: number, signal: AbortSignal | undefined): Promise<void> =>
  new Promise((resolve) => {
    const done = () => {
      clearTimeout(timer);
      signal?.removeEventListener("abort", done);
      resolve();
    };
    const timer = setTimeout(done, ms);
    signal?.addEventListener("abort", done, { once: true });
  });

/** Runs `tool` with `args` and answers when it has ended. The deadline goes with the call: past it the server stops it. */
export async function longCall(carrier: Carrier, tool: ServerToolName, args: Record<string, unknown>, o: LongCallOptions): Promise<Answer> {
  const deadline = Math.max(0, Math.round(o.deadline ?? LONG_DEADLINE_MS));
  const end = Date.now() + deadline;
  const wait = () => Math.min(WAIT_SECS, Math.max(0, Math.ceil((end - Date.now()) / 1000)));
  const opts = o.signal ? { signal: o.signal } : {};

  let a = await carrier.call({ tool, args: { ...args, wait_secs: wait() }, deadline_ms: deadline }, opts);
  if (isOlder(a)) return carrier.call({ tool, args, deadline_ms: deadline }, opts);
  let lost = 0;
  while ("ok" in a && a.running) {
    const call = a.running;
    if (Date.now() >= end && isTask(a)) return a;
    if (Date.now() >= end) return { error: { code: "timed_out", message: `no result within ${deadline} ms` } };
    const wait_secs = wait();
    try {
      a = await carrier.call({ tool: "capability_result", args: { call, wait_secs }, deadline_ms: wait_secs * 1000 + SLACK_MS }, opts);
      lost = 0;
    } catch (e) {
      if (o.signal?.aborted) {
        // The caller stopped waiting, so the call is stopped too. Best effort: it ends at its deadline anyway.
        void carrier.call({ tool: "capability_result", args: { call, wait_secs: 0, stop: true } }, {}).catch(() => {});
        throw e;
      }
      lost += 1;
      if (lost >= TRIES) throw e;
      await pause(PAUSE_MS, o.signal);
    }
  }
  return a;
}
