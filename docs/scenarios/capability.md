# Run only what the owner approved

Call one named function without access to commands or files.

[TypeScript](../../examples/typescript/capability.ts) · [Python](../../examples/python/capability.py) · [Go](../../examples/go/capability/main.go) · [Rust](../../examples/rust/capability.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx capability.ts
python capability.py
go run ./capability
cargo run --bin capability
```

## What you see

```text
latest_backup on box: When the last backup ended, and its size (ready)
```

Run one, here in Python:

```sh
python capability.py latest_backup '{"disk":"photos"}'
```

```text
{"ended":"2026-12-26T22:10:00Z","gigabytes":412}
```

## Access

The token needs that one function, and nothing else: no commands, no files.

## How it works

The owner of a computer approves a function there: a program of theirs, or a tool of a local MCP server, with a name and the
arguments it takes. A token can be given that one function alone. So your program can read the latest backup without being
able to run anything else.

When the program behind the function changes, calls are refused with `capability_changed` until the owner approves it again.
That is the point of it: do not retry.

## Go on

- `capability_describe` has the schema of the arguments and of the answer.
- [How to add a function](../commands-and-tasks.md).
