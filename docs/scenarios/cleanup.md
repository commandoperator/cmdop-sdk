# Free disk space, with a human stop

Look first, ask the person at that computer, and only then remove old caches.

[TypeScript](../../examples/typescript/cleanup.ts) · [Python](../../examples/python/cleanup.py) · [Go](../../examples/go/cleanup/main.go) · [Rust](../../examples/rust/cleanup.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx cleanup.ts studio
python cleanup.py studio
go run ./cleanup studio
cargo run --bin cleanup -- studio
```

## What you see

```text
npm: 812 MB of 1900 MB not used for 30 days
Cargo: 398 MB of 1100 MB not used for 30 days
nothing removed; add --apply to ask and clean
```

With `--apply`, when the person agrees, here in Python:

```sh
python cleanup.py studio --apply
```

```text
npm: 812 MB of 1900 MB not used for 30 days
Cargo: 398 MB of 1100 MB not used for 30 days
cache:cargo: left, its program is running
removed: 812 MB
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there
- `destructive`, only when you ask for it: remove things

## How it works

Without `--apply` the program only measures: how much three caches hold and how much of it nobody used for 30 days. npm,
pnpm and Cargo download what they miss again.

With `--apply` it asks the person at that computer first. Only the button "Remove them" goes on; "Keep them", "Not now", no
answer and a closed screen all end the same way, with nothing removed. The permission is yours: the token's `destructive`
access and your `--apply`. The person can only stop it.

What a program still uses is left alone, and the answer says so.

## Go on

- These caches are deleted for good, not moved to the Trash.
- `disk_usage` without `targets` also shows what the AI agents keep there. Look before you add one to the list.
