# Meet your computers

List your computers with their state and system, the ones that are switched off too.

[TypeScript](../../examples/typescript/hello.ts) · [Python](../../examples/python/hello.py) · [Go](../../examples/go/hello/main.go) · [Rust](../../examples/rust/hello.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx hello.ts
python hello.py
go run ./hello
cargo run --bin hello
```

## What you see

```text
studio online macos aarch64
box online linux x86_64
attic offline linux aarch64
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there

## How it works

`machines` lists every computer of your workspace. `info` answers for one of them from what your page knows, so a computer
that is switched off answers too.

## Go on

- `info` has more: the kind of computer, its link, and its memory and disks while it is online. What it cannot tell stands
  in `missing`, with the reason.
- See [which computer has a file](files.md).
