# One page about all your computers, as a link

Ask every computer at once, keep the page on one of them, open it in your browser.

[TypeScript](../../examples/typescript/fleet.ts) · [Python](../../examples/python/fleet.py) · [Go](../../examples/go/fleet/main.go) · [Rust](../../examples/rust/fleet.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx fleet.ts studio
python fleet.py studio
go run ./fleet studio
cargo run --bin fleet -- studio
```

## What you see

```text
studio  macOS 27.3  18 CPUs  21 GiB of 48 GiB memory free  412 GB of 994 GB disk free
box  Debian <13>  8 CPUs  26 GiB of 32 GiB memory free  97 GB of 512 GB disk free
attic  offline
saved: /Volumes/Data/ann/cmdop-examples/fleet-1798360000.html
open within an hour, signed in to CMDOP: https://ann.cmdop.dev/share/fleet.html
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there
- `write`: create files

## How it works

Every online computer is asked at the same time; the offline ones stand in the page too. The page is written to the computer
you name, then `fs_share` makes a link to that one file. It opens in your browser for an hour, signed in to CMDOP, also
when the computer stands behind a router at home. It is not a public link.

Names of computers are somebody's text, so they are escaped before they become a page.

## Go on

- Run it every morning from a scheduler and keep the pages: each has its own name.
- `expires` can be `1h`, `1d` or `7d`. The same way shares a video or a log.
