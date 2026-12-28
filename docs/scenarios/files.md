# Which computer has that file?

One search over all your computers at the same time.

[TypeScript](../../examples/typescript/files.ts) · [Python](../../examples/python/files.py) · [Go](../../examples/go/files/main.go) · [Rust](../../examples/rust/files.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx files.ts '*.pdf' Documents
python files.py '*.pdf' Documents
go run ./files '*.pdf' Documents
cargo run --bin files -- '*.pdf' Documents
```

## What you see

```text
studio: /Volumes/Data/ann/Documents/lease.pdf (84211 bytes)
studio: /Volumes/Data/ann/Documents/2026/tax.pdf (190334 bytes)
box: /home/ann/Documents/lease-signed.pdf (91877 bytes)
box: there may be more, the search stopped early
attic: offline
3 found
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there

## How it works

All computers search at the same time, so the slowest one decides how long you wait. The folder is taken from the home
folder. The search looks at names only here; folders that hold keys and credentials are left out.

A computer that is offline, or has no such folder, is a line of the output and stops nothing. "There may be more" means
that a limit was reached: choose a smaller folder.

## Go on

- `content` finds words inside text files, with the first line that has them.
- Take what you found: `fs_read` for text, `fs_share` for a link, as [fleet](fleet.md) does.
