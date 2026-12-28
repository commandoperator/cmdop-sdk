# What did my agents do today?

One timeline over all computers: who ran what, and what was refused.

[TypeScript](../../examples/typescript/activity.ts) · [Python](../../examples/python/activity.py) · [Go](../../examples/go/activity/main.go) · [Rust](../../examples/rust/activity.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx activity.ts 24
python activity.py 24
go run ./activity 24
cargo run --bin activity -- 24
```

## What you see

```text
05:40  studio  agent:claude-code  fs_delete  refused
05:45  studio  agent:claude-code  fs_read  ok
06:00  box  agent:codex  $ make release  exit 0
06:45  box  agent:claude-code  exec_run  ok
07:00  box  agent:codex  $ npm run watch  running
5 entries in 24 hours (UTC), 1 still running
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there

## How it works

Two questions to the server, none to the computers: what was called and started since then, and what still runs. The
program puts calls and tasks in one order. "Refused" is a call that the token or the computer did not allow; a failed one
shows its error. It takes the last hundred calls and the last hundred tasks; `limit` allows two hundred.

It shows commands as they were typed, so mind where you print it. Calls that were encrypted end to end are not in the
history: the server never saw them.

## Go on

- `author` narrows it to one agent (`agent:claude-code`), `machine` to one computer, `text` to words in the command.
