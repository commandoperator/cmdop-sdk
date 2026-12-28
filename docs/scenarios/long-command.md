# Start it, close the laptop, come back

The work belongs to that computer and outlives your program.

[TypeScript](../../examples/typescript/long-command.ts) · [Python](../../examples/python/long-command.py) · [Go](../../examples/go/long-command/main.go) · [Rust](../../examples/rust/long-command.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx long-command.ts start box make release
python long-command.py start box make release
go run ./long-command start box make release
cargo run --bin long-command -- start box make release
```

## What you see

```text
started: task 41 on box
come back with: follow box 41
```

Later, from anywhere, here in Python:

```sh
python long-command.py follow box 41
```

```text
compiling
linking
wrote app 2.1 MB
--- exit 0
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there
- `exec`: run commands

## How it works

`start` gives the command to that computer as a task and ends. The task needs neither this program nor your network any more.
`follow` reads the last lines every two seconds, from any of your computers, until the task has ended, and gives its exit
code.

If that computer restarts, the output is gone. The program does not start the work again by itself: it cannot know how far
it came.

## Go on

- Your page shows the same task live, and stops it.
- `tasks_list` finds the number again when you lost it, and [activity](activity.md) shows how it ended.
