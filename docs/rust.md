# Rust SDK

`cmdop` for Rust 1.88 and later: your machines' tools as typed methods, async on Tokio.

**In short:** `cargo add cmdop`, then `client.machine("box").run("uptime").await?`.
`CMDOP_TOKEN` and `CMDOP_URL` come from the environment.

**Beta.** Every call here works, but names may still change before the first stable version. Rust has a version of its own,
separate from TypeScript and Python. Your computers need CMDOP 0.1.66 or newer.

## Install

```bash
cargo add cmdop
cargo add tokio --features macros,rt-multi-thread
```

## First program

It needs the `read` risk class. Make a project with `cargo new hello`, add both packages in its folder and save this as `src/main.rs`:

```rust
#[tokio::main]
async fn main() -> Result<(), cmdop::Error> {
    let client = cmdop::connect()?;
    for machine in client.machines().await? {
        let info = client.machine(&machine.id).info().await?;
        println!("{} {} {} {}", info.name, info.state, info.os, info.arch);
    }
    Ok(())
}
```

```bash
cargo run
```

It prints the name, state, OS and architecture of each of your computers, an offline one too, for example:

```text
studio online macos aarch64
home-server offline linux x86_64
```

## Connect

`Client::builder()` takes the settings from your program in place of the environment, and `.connect()` ends it.

| Setting | Default | Meaning |
|---|---|---|
| `.token(…)` | `CMDOP_TOKEN` | the agent token; the program can do what the agent's grant allows |
| `.url(…)` | `CMDOP_URL` | your page's address, `https://<workspace>.cmdop.dev` |
| `.contour(…)` | — | the address alone (`abcd1234`) in place of `.url(…)` |

`client.machine("box")` takes a name or an id. `client.only_machine()` is the one machine online, and an error when there are several.

## Run a command

These need the `exec` risk class.

```rust
let server = client.machine("box");
let out = server.run("uptime").await?;
print!("{}", out.stdout);

let mut run = server.stream("make test");
while let Some(piece) = run.next().await {
    print!("{}", piece.data);
}
let result = run.result().await?;
```

Dropping a call or a run before its end stops the command. After `run.cancel()` the result is the code `cancelled`.

## Any tool

Each tool on the [tools reference](https://docs.cmdop.ai/reference/tools) is a method with the same arguments, also under its group: `server.fs_read` and
`server.fs().read` are the same call. What is required stands in `new`, the path first; the rest has setters.

```rust
use cmdop::types::{ExecRunArgs, FsReadArgs, FsWriteArgs, TaskStartArgs};

let text = server.fs_read(FsReadArgs::new("/tmp/notes.txt")).await?;
let task = server.task().start_with(TaskStartArgs::new().command("npm run dev").cwd("/srv/app")).await?;
server.fs_write(FsWriteArgs::new("/tmp/new.txt", "one line\n")).await?;
server.exec_run_with(ExecRunArgs::new().argv(["git", "status"]).cwd("/srv/app")).await?;
let raw = client.call("sys_info", Some("box"), serde_json::json!({})).await?;
```

`server.info().await?` gives [everything about one computer](machines-and-tools.md#everything-about-one-computer) in one call.
`client.call` reaches any tool by name and returns its result as JSON; `json!` comes from `cargo add serde_json`.
`server.screenshot()` returns the picture decoded: `image.bytes`, `image.mime` and `geometry`; `screenshot_with` takes a display, a window or a region. `client.machines_list()`, `tasks_list()`,
`history_search()` and `docs_read()` are about the whole workspace, so they stand on the client.

## Upload a file

```rust
let sent = server.upload_file("report.pdf", "/srv/report.pdf").await;
if let Err(cmdop::Error::Upload(stopped)) = sent {
    server
        .upload_file("report.pdf", "/srv/report.pdf")
        .transfer(stopped.transfer)
        .await?;
}
```

Up to 256 MiB, to a path that does not exist yet. With its `transfer`, an upload that stopped goes on where it was:
[how uploads recover](files-and-screen.md#recover-after-a-disconnect-or-cancellation).

## Deadlines and errors

```rust
use cmdop::ErrorCode;
use std::time::Duration;

match server.run("long-job").deadline(Duration::from_secs(30)).await {
    Err(e) if e.code() == Some(&ErrorCode::TimedOut) => println!("no answer within 30 seconds"),
    other => print!("{}", other?.stdout),
}
```

`Error::Refused` has one of the [error codes](https://docs.cmdop.ai/reference/errors). `Error::Carrier` means that no answer came: it is not known whether the
call ran, so do not simply repeat one that changes something. A word that your version does not know yet arrives as `Unrecognized`.
An error that leaves `main` prints as a sentence with the server's name for the request.

## Whole programs

[Fifteen examples](https://github.com/commandoperator/cmdop-sdk/tree/73b9cabcff7b7c3894378fe247677c572d3a821c/examples) are written in Rust too, with the output you will see:
[a command watched live](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/command.md), [work you come back to](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/long-command.md),
[a search on all computers at once](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/files.md), [a build on the strong computer](https://github.com/commandoperator/cmdop-sdk/blob/73b9cabcff7b7c3894378fe247677c572d3a821c/docs/scenarios/build-elsewhere.md) and more.
[Set them up once](examples/run.md).

## Related

[SDK](README.md) · [Go SDK](go.md) · [Errors and cancellation](errors-and-cancellation.md)
