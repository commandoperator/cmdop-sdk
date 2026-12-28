// Small per-attempt observation; not a wire field or execution receipt.
import { ERROR_CODES, type ErrorCode } from "../generated/call.gen.ts";

export type Operation = "call" | "stream" | "machines";
export type DiagnosticReason = "contract_answer" | "contract_error" | "transport_failed" |
  "transport_timeout" | "response_invalid" | "stream_invalid" | "stream_incomplete" | "cancelled";

/** Safe to select for an incident report; not evidence that remote work ran or did not run. */
export interface AttemptDiagnostic {
  readonly schema: 1;
  readonly origin: "sdk_http";
  readonly operation: Operation;
  readonly observed_utc: string;
  readonly reason: DiagnosticReason;
  readonly request_id: string | null;
  readonly http_status: number | null;
  readonly code: ErrorCode | null;
  readonly effect: "unknown" | "not_started";
}

function requestId(value: string | null): string | null {
  return value !== null && /^(?:[A-Za-z0-9_-]{22}|local-[1-9][0-9]{0,19})$/.test(value) ? value : null;
}

// Weak identity keys: parallel calls cannot overwrite each other's receipt.
// Never read a similarly named field from a received JSON payload.
const observations = new WeakMap<object, AttemptDiagnostic>();

export function observed<T extends object>(answer: T, receipt: AttemptDiagnostic): T {
  observations.set(answer, receipt);
  return answer;
}

export function diagnosticOf(answer: object, code: string): AttemptDiagnostic | undefined {
  const receipt = observations.get(answer);
  const known = ERROR_CODES.find((value) => value === code) ?? null;
  return receipt === undefined ? undefined : Object.freeze({
    ...receipt, observed_utc: new Date().toISOString(), reason: "contract_error", code: known,
  });
}

export function inheritObservation<T extends object>(original: object, opened: T): T {
  const receipt = observations.get(original);
  return receipt === undefined ? opened : observed(opened, receipt);
}

export class HttpAttempt {
  private request_id: string | null = null;
  private status: number | null = null;
  readonly operation: Operation;

  constructor(operation: Operation) {
    this.operation = operation;
  }

  observe(response: Response): void {
    this.request_id = requestId(response.headers.get("x-request-id"));
    this.status = response.status;
  }

  receipt(reason: DiagnosticReason, effect: AttemptDiagnostic["effect"] = "unknown"): AttemptDiagnostic {
    return Object.freeze({
      schema: 1, origin: "sdk_http", operation: this.operation,
      observed_utc: new Date().toISOString(), reason, request_id: this.request_id,
      http_status: this.status, code: null, effect,
    });
  }

  answer<T extends object>(value: T): T {
    return observed(value, this.receipt("contract_answer"));
  }
}
