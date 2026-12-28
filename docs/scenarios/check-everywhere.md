# One command on every system

A small test matrix on hardware you already own.

[TypeScript](../../examples/typescript/check-everywhere.ts) · [Python](../../examples/python/check-everywhere.py) · [Go](../../examples/go/check-everywhere/main.go) · [Rust](../../examples/rust/check-everywhere.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx check-everywhere.ts git --version
python check-everywhere.py git --version
go run ./check-everywhere git --version
cargo run --bin check-everywhere -- git --version
```

## What you see

```text
ok  studio (macos aarch64): git version 2.52.0
ok  box (linux x86_64): git version 2.47.3
not run  attic (linux aarch64): offline
2 passed, 0 failed, 1 not run
```

When one of them fails, here in Python:

```sh
python check-everywhere.py git --version
```

```text
ok  studio (macos aarch64): git version 2.52.0
FAILED  box (linux x86_64): git: not found
not run  attic (linux aarch64): offline
1 passed, 1 failed, 1 not run
```

## Access

- `exec`: run commands

## How it works

The program is started directly, without a shell, so nothing in the arguments is interpreted. A computer that fails shows
its last error line; one that is offline or refuses commands counts as "not run", which is not the same as failed. The exit
code is 1 when one failed or none ran, so it works in a script.

## Go on

- Try `python3 --version`, `docker info`, or your own test program.
- The same output stands in your CI log when you run it there: the token is all it needs.
