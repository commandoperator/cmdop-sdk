/** HTTP + NDJSON: the existing call, stream and machine-list carrier.
 * Observe response identity before reading its body. Do not add fields
 * to wire answers or automatically log request/response contents.
 */
import type { Answer, StreamLine } from "../generated/call.gen.ts";
import { CarrierError, type CallOptions, type Carrier, type MachineRow } from "./carrier.ts";
import { HttpAttempt, type DiagnosticReason } from "./diagnostics.ts";
import { readNdjson } from "./ndjson.ts";
import { VERSION } from "../version.ts";

export interface HttpOptions {
  /** The workspace's base URL, or a local server's. */
  url: string;
  token: string;
  /** For tests and other runtimes; the global `fetch` by default. */
  fetch?: typeof fetch;
}

function isAnswer(v: unknown): v is Answer {
  return typeof v === "object" && v !== null && !Array.isArray(v) && ("ok" in v || "error" in v || "sealed" in v);
}

function isRow(v: unknown): v is MachineRow {
  const r = v as Partial<MachineRow> | null;
  return typeof r === "object" && r !== null && typeof r.id === "string" && typeof r.name === "string" && typeof r.online === "boolean";
}

function fail(attempt: HttpAttempt, reason: DiagnosticReason, message: string): CarrierError {
  return new CarrierError("http", message, attempt.receipt(reason));
}

export function httpCarrier(opts: HttpOptions): Carrier {
  const base = opts.url.replace(/\/+$/, "");
  const doFetch = opts.fetch ?? fetch;
  const headers = {
    authorization: `Bearer ${opts.token}`,
    "content-type": "application/json",
    "x-cmdop": "1",
    "x-cmdop-client": `node/${VERSION}`,
  };

  async function request(attempt: HttpAttempt, method: string, path: string, body: unknown, o: CallOptions): Promise<Response> {
    if (o.signal?.aborted) {
      throw new CarrierError("http", "the caller stopped the attempt before fetch", attempt.receipt("cancelled", "not_started"));
    }
    try {
      const res = await doFetch(`${base}${path}`, {
        method,
        headers,
        ...(body === undefined ? {} : { body: JSON.stringify(body) }),
        ...(o.signal ? { signal: o.signal } : {}),
      });
      attempt.observe(res);
      return res;
    } catch {
      // A fetch failure is not evidence that the request never left.
      throw fail(attempt, o.signal?.aborted ? "cancelled" : "transport_failed", "the HTTP attempt did not return a complete response");
    }
  }

  async function jsonOf(res: Response, attempt: HttpAttempt, o: CallOptions): Promise<unknown> {
    try {
      return await res.json();
    } catch (e) {
      const reason = o.signal?.aborted ? "cancelled" : e instanceof SyntaxError ? "response_invalid" : "transport_failed";
      throw fail(attempt, reason, `server answered ${res.status} without complete JSON`);
    }
  }

  async function answerOf(res: Response, attempt: HttpAttempt, o: CallOptions): Promise<Answer> {
    const body = await jsonOf(res, attempt, o);
    if (!isAnswer(body)) throw fail(attempt, "response_invalid", `server answered ${res.status} without a call answer`);
    return attempt.answer(body);
  }

  return {
    name: "http",
    async call(req, o) {
      const attempt = new HttpAttempt("call");
      return answerOf(await request(attempt, "POST", "/api/v1/call", req, o), attempt, o);
    },
    async *stream(req, o) {
      const attempt = new HttpAttempt("stream");
      const res = await request(attempt, "POST", "/api/v1/call/stream", req, o);
      if (!res.ok || !res.body) {
        yield await answerOf(res, attempt, o);
        return;
      }
      const lines: StreamLine[] = [];
      let wake: (() => void) | undefined;
      let done = false;
      let failure: CarrierError | undefined;
      void readNdjson<StreamLine>(res.body, (l) => {
        if (typeof l !== "object" || l === null || Array.isArray(l)) {
          throw fail(attempt, "stream_invalid", "a stream line is not an object");
        }
        lines.push(isAnswer(l) ? attempt.answer(l) : l);
        wake?.();
      })
        .catch((e: unknown) => {
          failure = e instanceof CarrierError ? e : fail(attempt,
            o.signal?.aborted ? "cancelled" : e instanceof SyntaxError ? "stream_invalid" : "transport_failed",
            "the stream did not return a complete answer");
        })
        .finally(() => {
          done = true;
          wake?.();
        });
      for (;;) {
        const next = lines.shift();
        if (next !== undefined) {
          yield next;
          if (isAnswer(next)) return;
          continue;
        }
        if (done) break;
        await new Promise<void>((r) => (wake = r));
        wake = undefined;
      }
      if (failure !== undefined) throw failure;
      throw fail(attempt, "stream_incomplete", "the stream ended without an answer");
    },
    async machines(o) {
      const attempt = new HttpAttempt("machines");
      const res = await request(attempt, "GET", "/api/v1/machines", undefined, o);
      const body = await jsonOf(res, attempt, o);
      if (isAnswer(body)) return attempt.answer(body);
      if (!res.ok || !Array.isArray(body) || !body.every(isRow)) throw fail(attempt, "response_invalid", `server answered ${res.status} without a machine list`);
      return attempt.answer({ ok: body as MachineRow[] });
    },
    async close() {},
  };
}
