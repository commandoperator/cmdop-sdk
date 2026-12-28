# Put one file on several computers

No shared drive and no open port; every copy is checked.

[TypeScript](../../examples/typescript/send-file.ts) · [Python](../../examples/python/send-file.py) · [Go](../../examples/go/send-file/main.go) · [Rust](../../examples/rust/send-file.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx send-file.ts data/hello.txt studio box
python send-file.py data/hello.txt studio box
go run ./send-file data/hello.txt studio box
cargo run --bin send-file -- data/hello.txt studio box
```

## What you see

```text
studio: /Volumes/Data/ann/cmdop-examples/hello.txt, 29 bytes, checksum verified
box: /home/ann/cmdop-examples/hello.txt, 29 bytes, checksum verified
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there
- `write`: create files

## How it works

The upload helper sends the file in pieces and gives its size and SHA-256 first; the computer checks both before the file
appears. A file that is already there is never replaced: the upload is refused, and the program goes on with the next
computer.

## Go on

- Up to 256 MiB. When a large upload stops, the error has a `transfer`: give it to the helper again to go on from where it
  was.
- To replace a small file on purpose, see `fs_write` with `expect_sha256`.
