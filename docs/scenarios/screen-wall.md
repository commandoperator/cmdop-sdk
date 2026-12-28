# All your screens on one page

A picture of every screen, kept on your own computer.

[TypeScript](../../examples/typescript/screen-wall.ts) · [Python](../../examples/python/screen-wall.py) · [Go](../../examples/go/screen-wall/main.go) · [Rust](../../examples/rust/screen-wall.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx screen-wall.ts ./wall
python screen-wall.py ./wall
go run ./screen-wall ./wall
cargo run --bin screen-wall -- ./wall
```

## What you see

```text
studio: 1.png, 8x5
box: unknown_tool
attic: offline
open ~/wall/index.html
```

## Access

- `screen`: see the screen

## How it works

All screens are captured at the same time. Each picture is saved as a file with a number beside a small page, in a new
folder on the computer where you run the program. Nothing is sent anywhere else.

A server without a screen answers `unknown_tool`, a locked one `screen_locked`; both get a tile with that word.

**Screens show private things.** The token needs `screen`; give it only to a program you trust, and mind what you do with
the pictures.

## Go on

- A picture is at most 1280 pixels wide; `max_edge` gives up to 2000.
- `window` captures one window only.
