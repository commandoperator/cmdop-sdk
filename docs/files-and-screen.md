# Files and screenshots

File tools act on the selected machine; the upload helpers send a file from the computer where your program runs, and
the screenshot helpers return decoded image bytes to it.

**In short:** Use `box.fs.read` with `read` access and `box.screenshot()` with `screen` access.
Uploads use a local source file, the SDK upload helper and `write` access.

## Read a file

Replace the example path with an existing non-sensitive file on the selected machine.
Requires the `read` risk class.

```ts
const file = await box.fs.read({ path: "/tmp/notes.txt" });
console.log(file.encoding, file.truncated, file.data);
```

```python
file = box.fs.read(path="/tmp/notes.txt")
print(file.encoding, file.truncated, file.data)
```

`encoding` distinguishes UTF-8 text from base64 bytes. If `truncated` is true, pass the answer's
`next_offset` as the next `offset` until it is absent; do not treat a partial read as the complete file. The [fs_read](https://docs.cmdop.ai/reference/tools/fs_read)
reference owns limits and argument details. Reads of credential paths can be refused.

To find a file first, on one computer or on all of them: [Which computer has that file?](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/files.md).

## Change a file

`box.fs.write` and `box.fs.edit` require `write` access. Read the tool reference before writing:
a write can replace existing data. Use the documented precondition fields when available.
Deletion is a separate tool with its own risk class.

## Give the user a file as a link

`fs_share` turns one regular file of a computer into a link the user opens on their CMDOP page, where
audio and video play with seeking and other types download. It needs `read` access to that computer; it is a server
tool, so it is called on the client with the computer named.

```ts
const shared = await client.fs_share({ machine: "laptop", path: "/tmp/talk.m4a", expires: "1d" });
console.log(shared.url, shared.name, shared.size, shared.expires_at);
```

```python
shared = client.fs_share(machine="laptop", path="/tmp/talk.m4a", expires="1d")
print(shared.url, shared.name, shared.size, shared.expires_at)
```

The link lasts `1h`, `1d` (default) or `7d` and asks the owner to sign in, so give it to them as it is.
Folders are refused. The [fs_share](https://docs.cmdop.ai/reference/tools/fs_share) reference owns the limits; the
example [One page about all your computers, as a link](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/fleet.md) runs it end to end in four languages.

## Upload a local file

Use `cmdop.upload_file` in Python, `uploadFile` in TypeScript, `box.UploadFile` in [Go](go.md#upload-a-file)
or `upload_file` in [Rust](rust.md#upload-a-file) to create a file up to **256 MiB** on one named machine.
The shortest whole program in four languages: [Put one file on several computers](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/send-file.md).
What follows is for large files, which must survive a broken connection.

The TypeScript helper requires **Node.js**; it reads a local
filesystem path and is not a browser upload API. Python also provides `upload_file_async`.

The source must already be a readable regular file in the runtime running the SDK.
Choose an absolute destination path in a folder the machine allows. Uploads create a new file:
an existing destination is refused. `mkdirs` defaults to `false`; pass `true` only when you
intend to create missing parent folders. The original `fs_write` tool retains its 8 MiB limit.

Every upload operation, including status and abort, requires the current `write` grant and
the machine's ceiling. Resume with the same authenticated client and machine used to begin
the upload. A transfer identifier does not grant access or restore revoked access.

### Before the first call

Configure `CMDOP_URL` and `CMDOP_TOKEN` as in [authentication](authentication.md).
Replace `<machine>` and `/<destination-folder>/export.zip` with the selected machine and an
unused destination path. Both examples read `./export.zip` on the computer running the SDK.

Generate a fresh transfer identifier and save it before making the first upload call. The
examples create `upload-id.txt` exclusively, so running the same example again stops before
starting another transfer. Keep this file for recovery; use the saved identifier when resuming.

### TypeScript in Node.js

Requires an online machine and the `write` risk class.

```ts
import { randomBytes } from "node:crypto";
import { closeSync, fsyncSync, openSync, writeFileSync } from "node:fs";
import { connect, uploadFile } from "@cmdop/sdk";

const transfer = randomBytes(16).toString("hex");
const checkpoint = openSync("./upload-id.txt", "wx", 0o600);
try {
  writeFileSync(checkpoint, transfer + "\n");
  fsyncSync(checkpoint);
} finally {
  closeSync(checkpoint);
}

const client = connect();
try {
  const result = await uploadFile(
    client.machine("<machine>"),
    "./export.zip",
    "/<destination-folder>/export.zip",
    { transfer },
  );
  if (!result.receipt) throw new Error("No committed file receipt.");
  console.log("committed");
} finally {
  await client.close();
}
```

### Python

Requires an online machine and the `write` risk class.

```python
import os
import secrets

import cmdop

transfer = secrets.token_hex(16)
with open("./upload-id.txt", "x", encoding="utf-8") as checkpoint:
    checkpoint.write(transfer + "\n")
    checkpoint.flush()
    os.fsync(checkpoint.fileno())

with cmdop.connect() as client:
    result = cmdop.upload_file(
        client.machine("<machine>"),
        "./export.zip",
        "/<destination-folder>/export.zip",
        transfer=transfer,
    )
    if result.receipt is None:
        raise RuntimeError("No committed file receipt.")
    print("committed")
```

Both examples print this only after receiving a verified file receipt:

```text
committed
```

The receipt contains the destination `path`, decoded byte `size`, whole-file `sha256` and
`created: true`. The helper checks the returned receipt against the source file. Keep the
receipt with your transfer identifier if you need an application record of the result.

### Progress and bounds

Python accepts a `progress` callback; TypeScript accepts `onProgress`. Each callback receives
metadata: `transfer`, `path`, `size`, `sha256`, `offset` and `state`. The initial
`prepared` state is local preparation, before the upload begins; it does not mean the
destination exists. Progress contains no file bytes.

The helpers compute the source hash and then send chunks of at most **1 MiB**. They use the
machine's confirmed offset and check source metadata for changes while reading. The machine
verifies the whole-file SHA-256 before creating the destination. Generate
and send binary data in code; do not paste base64 file contents into a prompt.

Each machine allows at most **four active uploads**, reserving at most **512 MiB** in total.
An upload expires **15 minutes after begin**; progress does not extend this deadline. Finish
within that period or recover the outcome before choosing a new transfer. A full upload allocation or
unfinished cleanup can temporarily reduce available capacity.

### Recover after a disconnect or cancellation

Keep the saved transfer identifier, source file, destination path, machine and authenticated
client. The helpers do not automatically abandon the transfer or start another one when an
answer is uncertain.

First inspect [fs_upload_status](https://docs.cmdop.ai/reference/tools/fs_upload_status) with the original identifier.
The generated SDK methods are `box.fs_upload_status({ transfer })` in TypeScript and
`box.fs_upload_status(transfer=transfer)` in Python.

| State | Next action |
|---|---|
| `uploading` | Resume the helper with the same source, destination and `transfer`. Continue only from the machine-confirmed `offset`. |
| `committed` | Keep the verified receipt. The destination was created; do not start a replacement upload. |
| `aborted` or `expired` | This transfer cannot continue. Check any uncertain earlier outcome before choosing a fresh identifier and destination. |

A lost reply can follow a completed chunk or a completed commit. The helpers make a bounded
status check and continue only when the returned state confirms the next action. If the
status cannot establish the outcome, stop and retain the identifier for a later check.

`UploadError` carries the transfer identifier and last known
metadata. Python asynchronous cancellation remains `asyncio.CancelledError`; recover using
the identifier saved before the call. A TypeScript `AbortSignal` stops further upload work,
but a status check can still confirm a commit that already completed. Cancelling the client
does not undo a destination that has been created.

Use [fs_upload_abort](https://docs.cmdop.ai/reference/tools/fs_upload_abort) only when you intend to discard an
unfinished transfer. Aborting a committed transfer returns its receipt and leaves the
destination file in place.

The machine retains at most **128 terminal receipts**. A missing status may mean the receipt
was evicted or belongs to another caller; it is not proof that no file was created. Inspect
the destination and compare its size and SHA-256 before deciding to try again. If your grant
does not permit that read, ask the owner to verify it.

### Files originating in ChatGPT

An image displayed in ChatGPT or a `file_...` identifier does not itself provide a local file
for these helpers. Obtain the original bytes through a supported attachment or file download
available to that client, then make the resulting file accessible to the runtime running the
SDK. These helpers do not resolve ChatGPT file references or locate images from other
conversations.

The upload tools are [begin](https://docs.cmdop.ai/reference/tools/fs_upload_begin),
[chunk](https://docs.cmdop.ai/reference/tools/fs_upload_chunk), [status](https://docs.cmdop.ai/reference/tools/fs_upload_status),
[commit](https://docs.cmdop.ai/reference/tools/fs_upload_commit) and [abort](https://docs.cmdop.ai/reference/tools/fs_upload_abort).
Their reference pages own the argument and result fields.

## Capture a screen

Requires `screen` access and the machine's OS screen-capture permission.
TypeScript `await box.screenshot()` returns decoded `image.bytes` and `image.mime`;
Python `box.screenshot()` returns `image.data` and `image.mime`; [Go](go.md#any-tool) and
[Rust](rust.md#any-tool) have it too. All include geometry.
The whole program in four languages: [All your screens on one page](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/screen-wall.md).
See [screen_capture](https://docs.cmdop.ai/reference/tools/screen_capture) for the requested capture region.

Screenshots may contain private information. On
[permission_missing](https://docs.cmdop.ai/reference/errors/permission_missing), follow the supplied human action on
the machine before retrying. Enabling a risk class cannot grant an OS permission.

[SDK](README.md) · [Errors and cancellation](errors-and-cancellation.md)
