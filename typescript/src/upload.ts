/** Bounded local-file upload for Node.js. The generated tools own the wire contract. */

import { CmdopError, type Machine } from "./client.ts";
import type { FsUploadBeginOut, FsUploadChunkOut, FsUploadCommitOut, FsUploadStatusOut } from "./generated/tools.gen.ts";

// Local memory budget; a smaller receiver limit always wins.
const BLOCK_BYTES = 1024 * 1024;
// Compiled preflight budget for this helper; the receiver still enforces its own limit.
const FILE_MAX_BYTES = 256 * BLOCK_BYTES;
type UploadOut = FsUploadBeginOut | FsUploadChunkOut | FsUploadCommitOut | FsUploadStatusOut;

/** Metadata only. "prepared" is local; "committed" requires a verified receiver receipt. */
export interface UploadProgress {
  readonly transfer: string;
  readonly path: string;
  readonly size: number;
  readonly sha256: string;
  readonly offset: number;
  readonly state: "prepared" | UploadOut["state"];
}

export interface UploadOptions {
  /** Save and reuse this 32-character lowercase hex id with the same caller, machine, source and destination. */
  transfer?: string;
  mkdirs?: boolean;
  /** Receives metadata, never file bytes. The first event runs before begin. */
  onProgress?: (progress: UploadProgress) => void;
  /** Per-call deadline in milliseconds, 30 seconds by default. */
  deadline?: number;
  signal?: AbortSignal;
}

/** The upload stopped. last is observed metadata, not proof a timed-out mutation did nothing. */
export class UploadError extends Error {
  readonly transfer: string;
  readonly last?: UploadProgress;

  constructor(message: string, transfer: string, last?: UploadProgress, cause?: unknown) {
    super(message, cause === undefined ? undefined : { cause });
    this.name = "UploadError";
    this.transfer = transfer;
    this.last = last;
  }
}

function uncertain(error: unknown): boolean {
  // Definitive refusals cannot become success of a previous transfer with the same id.
  return !(error instanceof CmdopError) || error.details?.upload_outcome === "unknown"
    || ["timed_out", "cancelled", "failed", "offline"].includes(error.code);
}

/**
 * Create a remote file from a local regular file using at most 1 MiB per chunk.
 *
 * Requires Node.js, an upload-capable machine and write authority. Destination must be
 * absolute and must not exist. The file is read twice, never loaded whole. Files above
 * this helper's compiled 256 MiB budget are refused before hashing. Save transfer,
 * or the first progress event, before begin so another process can resume explicitly.
 * A lost chunk/commit answer triggers status; this helper never replays those mutations.
 * Node builtins load only when this helper is called.
 */
export async function uploadFile(
  machine: Machine,
  sourcePath: string,
  destinationPath: string,
  options: UploadOptions = {},
): Promise<FsUploadCommitOut> {
  const { open } = await import("node:fs/promises");
  const { createHash, randomBytes } = await import("node:crypto");
  const { posix, win32 } = await import("node:path");
  const absolute = (path: string) => posix.isAbsolute(path) || win32.isAbsolute(path);
  const transfer = options.transfer ?? randomBytes(16).toString("hex");
  if (!/^[0-9a-f]{32}$/.test(transfer)) throw new TypeError("transfer must be 32 lowercase hexadecimal characters");
  if (!absolute(destinationPath)) throw new TypeError("upload destination must be an absolute path on the machine");
  const deadline = options.deadline ?? 30_000;
  if (!Number.isFinite(deadline) || deadline <= 0) throw new TypeError("upload deadline must be positive and finite");
  const callOptions = { deadline, signal: options.signal };
  let last: UploadProgress | undefined;
  let boundPath: string | undefined;
  let size = 0;
  let sha256 = "";
  const fail = (message: string, cause?: unknown) => new UploadError(message, transfer, last, cause);
  const checkAbort = () => {
    if (options.signal?.aborted) throw fail("upload stopped by its caller; inspect status before resuming", options.signal.reason);
  };
  const emit = () => {
    if (last) options.onProgress?.(last);
  };

  function accept(out: UploadOut): UploadOut {
    if (!out || (out.transfer !== transfer || out.size !== size || out.sha256 !== sha256)) {
      throw fail("receiver upload identity does not match the source");
    }
    if (typeof out.path !== "string" || !absolute(out.path) || (boundPath !== undefined && out.path !== boundPath)) {
      throw fail("receiver upload destination changed");
    }
    if (!Number.isSafeInteger(out.offset) || out.offset < 0 || out.offset > size
      || !Number.isSafeInteger(out.chunk_max_bytes) || out.chunk_max_bytes <= 0) {
      throw fail("receiver returned invalid upload limits or offset");
    }
    if (out.state === "committed") {
      const receipt = out.receipt;
      if (!receipt || receipt.path !== out.path || receipt.size !== size || receipt.sha256 !== sha256
        || receipt.created !== true || out.offset !== size) {
        throw fail("receiver commit receipt does not match the source");
      }
    } else if (out.receipt != null) {
      throw fail("receiver returned a receipt for an uncommitted upload");
    }
    if (!["uploading", "committed", "aborted", "expired"].includes(out.state)) {
      throw fail("receiver returned an unknown upload state");
    }
    boundPath = out.path;
    last = Object.freeze({ transfer, path: out.path, size, sha256, offset: out.offset, state: out.state });
    if (out.state === "aborted" || out.state === "expired") throw fail("upload is " + out.state + "; begin a new authorized transfer");
    return out;
  }

  async function call(operation: "begin" | "chunk" | "commit", mutate: () => Promise<UploadOut>, expected?: number): Promise<UploadOut> {
    checkAbort();
    try {
      return await mutate();
    } catch (error) {
      if (error instanceof CmdopError) {
        const details = error.details ?? {};
        if ("transfer" in details && details.transfer !== transfer) throw fail("receiver error names a different transfer", error);
        if (details.upload_outcome === "unknown" && (details.transfer !== transfer || details.action !== "status")) {
          throw fail("receiver returned an invalid upload recovery marker", error);
        }
      }
      if (!uncertain(error)) throw fail("upload was refused; inspect the original error before resuming", error);
      let out: UploadOut;
      try {
        // A cancelled mutation still needs observation; its aborted signal must not cancel status.
        out = accept(await machine.fs_upload_status({ transfer }, { deadline }));
      } catch (statusError) {
        if (statusError instanceof UploadError) throw statusError;
        throw fail("upload outcome is unknown; query status with this transfer id", statusError);
      }
      if (out.state === "committed" && operation !== "begin") return out;
      checkAbort();
      if (operation === "begin") {
        // Status cannot prove how the requested absolute path resolved. Idempotent begin
        // rechecks that binding only after status confirmed the existing transfer.
        try {
          return await mutate();
        } catch (bindingError) {
          throw fail("upload destination binding is unconfirmed; retain this transfer id", bindingError);
        }
      }
      if (operation === "chunk" && out.offset === expected) return out;
      throw fail("upload outcome is not confirmed; resume with this transfer id after checking status", error);
    }
  }

  checkAbort();
  let file: Awaited<ReturnType<typeof open>> | undefined;
  try {
    file = await open(sourcePath, "r");
    const source = file;
    const initial = await source.stat({ bigint: true });
    if (!initial.isFile()) throw fail("upload source must be a regular file");
    size = Number(initial.size);
    if (!Number.isSafeInteger(size) || size < 0) throw fail("upload source size cannot be represented safely");
    if (size > FILE_MAX_BYTES) throw fail("upload source exceeds this helper's 256 MiB file budget");
    const signature = (info: typeof initial) => [info.dev, info.ino, info.size, info.mtimeNs, info.ctimeNs].join(":");
    const unchanged = async () => {
      if (signature(await source.stat({ bigint: true })) !== signature(initial)) {
        throw fail("upload source changed; keep the original file before resuming");
      }
    };
    const buffer = Buffer.alloc(BLOCK_BYTES);
    const digest = createHash("sha256");
    let position = 0;
    while (position < size) {
      checkAbort();
      const { bytesRead } = await source.read(buffer, 0, Math.min(BLOCK_BYTES, size - position), position);
      if (bytesRead === 0) throw fail("upload source changed while it was being read");
      digest.update(buffer.subarray(0, bytesRead));
      position += bytesRead;
    }
    await unchanged();
    sha256 = digest.digest("hex");
    last = Object.freeze({ transfer, path: destinationPath, size, sha256, offset: 0, state: "prepared" });
    emit();
    const begin = () => machine.fs_upload_begin(
      { transfer, path: destinationPath, size, sha256, mkdirs: options.mkdirs ?? false },
      callOptions,
    );
    let out = accept(await call("begin", begin));
    emit();
    while (out.state !== "committed" && out.offset < size) {
      checkAbort();
      await unchanged();
      const length = Math.min(BLOCK_BYTES, out.chunk_max_bytes, size - out.offset);
      let read = 0;
      while (read < length) {
        const { bytesRead } = await source.read(buffer, read, length - read, out.offset + read);
        if (bytesRead === 0) throw fail("upload source changed while it was being read");
        read += bytesRead;
      }
      await unchanged();
      const data = buffer.subarray(0, length);
      const args = { transfer, offset: out.offset, data: data.toString("base64"), sha256: createHash("sha256").update(data).digest("hex") };
      const end = out.offset + length;
      out = accept(await call("chunk", () => machine.fs_upload_chunk(args, callOptions), end));
      if (out.state !== "committed" && out.offset !== end) {
        throw fail("receiver offset differs from the acknowledged chunk; inspect status before resuming");
      }
      emit();
    }
    if (out.state !== "committed") {
      await unchanged();
      out = accept(await call("commit", () => machine.fs_upload_commit({ transfer }, callOptions)));
      emit();
    }
    if (out.state !== "committed") throw fail("commit was not confirmed; inspect status before resuming");
    return out;
  } catch (error) {
    if (error instanceof UploadError) throw error;
    throw fail("upload stopped locally; retain this transfer id and inspect the original error", error);
  } finally {
    await file?.close();
  }
}
