# Run a command and watch it live

Its output arrives as it is written, from a computer behind any router.

[TypeScript](../../examples/typescript/command.ts) · [Python](../../examples/python/command.py) · [Go](../../examples/go/command/main.go) · [Rust](../../examples/rust/command.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx command.ts box make test
python command.py box make test
go run ./command box make test
cargo run --bin command -- box make test
```

## What you see

```text
compiling
24 tests passed
--- exit 0, 5310 ms
```

## Access

- `exec`: run commands

## How it works

The command runs in a shell in the home folder of that computer. Its output comes in pieces while it runs; standard error
goes to your standard error. The last answer has the exit code and the time. A code other than zero is a result, not an
error of the call.

Leaving the loop, or Ctrl+C, stops the command there too.

## Go on

- A command may run for two minutes; `timeout_secs` allows up to ten. Longer work: [start it and come back](long-command.md).
- To run a program without a shell, give `argv` in place of a command line, as [check-everywhere](check-everywhere.md) does.
