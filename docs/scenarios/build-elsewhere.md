# Build on the strong computer, get a link

Send the source, watch the build, download the result.

[TypeScript](../../examples/typescript/build-elsewhere.ts) · [Python](../../examples/python/build-elsewhere.py) · [Go](../../examples/go/build-elsewhere/main.go) · [Rust](../../examples/rust/build-elsewhere.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx build-elsewhere.ts studio data/hello.c 'cc -O2 -Wall -o hello hello.c' hello
python build-elsewhere.py studio data/hello.c 'cc -O2 -Wall -o hello hello.c' hello
go run ./build-elsewhere studio data/hello.c 'cc -O2 -Wall -o hello hello.c' hello
cargo run --bin build-elsewhere -- studio data/hello.c 'cc -O2 -Wall -o hello hello.c' hello
```

## What you see

```text
sent hello.c to /Volumes/Data/ann/cmdop-examples/build-1798360000
hello.c: no warnings
built hello: 33432 bytes in 420 ms
download within an hour, signed in to CMDOP: https://ann.cmdop.dev/share/hello
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there
- `write`: create files
- `exec`: run commands

## How it works

Every run makes a new folder on that computer, sends the file, runs your build command in it while you watch, and gives a
link to the result. When the build fails, nothing is shared and the folder stays for you to look at.

## Go on

- For a whole project send an archive: `"tar xzf app.tgz && make"`.
- The link is a download in your browser, signed in to CMDOP. For more than ten minutes of work use
  [long-command](long-command.md).
