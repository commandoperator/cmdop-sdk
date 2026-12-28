# cmdop for Rust

**Run commands, move files and leave work on your own computers, from Rust.**

A computer with [CMDOP](https://cmdop.ai) connects out to your page, so it needs no open port and no public address. Your program names it
and calls it. The token decides what the program may do there, and every call stands in your record.

| To | Write | Access |
|---|---|---|
| Run a command | `server.run("make test").await?` | `exec` |
| See its output as it comes | `server.stream("make test")` | `exec` |
| Leave work there and come back | `server.task_start_with(TaskStartArgs::new().command("make release")).await?` | `exec`, `read` |
| Find a file | `server.fs_search(FsSearchArgs::new("Documents").name("*.pdf")).await?` | `read` |
| Copy a file there | `server.upload_file("report.pdf", "/srv/report.pdf").await?` | `write` |
| See the screen | `server.screenshot().await?` | `screen` |
| Ask the person there | `server.person_ask_with(PersonAskArgs::new().question(…).options(…)).await?` | `read` |
| Ask the AI agent installed there | `server.agent_prompt(AgentPromptArgs::new(question)).await?` | `agent` |

These are the tools that AI agents reach through MCP, each with typed arguments and a typed result.

## Set up

1. [Install CMDOP](https://cmdop.ai/download) on a computer, macOS or Linux, and bring it online on your page.
2. On your page, under **Developers**, create a token for your program. Start with `read`; the table above says what else a job needs.
3. Install the package and say where your page is and who you are:

```bash
cargo add cmdop
cargo add tokio --features macros,rt-multi-thread
export CMDOP_URL="https://<workspace>.cmdop.dev"
export CMDOP_TOKEN="<your token>"
```

Rust 1.88 or newer, with Tokio. Keep the token out of your code.

## Your first program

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

It prints your computers, the ones that are switched off too:

```text
studio online macos aarch64
box online linux x86_64
attic offline linux aarch64
```

## Run something there

`client.machine("box")` names one computer; `client.only_machine()` is the only one online, and refused when there are several.
From here on the token needs `exec`.

```rust,ignore
let server = client.machine("box");
let out = server.run("uptime").await?;
println!("{:?} {}", out.exit_code, out.stdout);

let mut run = server.stream("make test");
while let Some(piece) = run.next().await {
    print!("{}", piece.data);
}
println!("exit {:?}", run.result().await?.exit_code);
```

Dropping a call or a run before its end stops the command. A command that fails is a result with its `exit_code`, not an error.

## Leave work there

A task belongs to the computer: it goes on when your program ends.

```rust,ignore
use cmdop::types::{TaskOutputArgs, TaskStartArgs};

let task = server.task_start_with(TaskStartArgs::new().command("make release")).await?.task;
let end = loop {
    let now = server.task_output(TaskOutputArgs::new(task).wait_secs(45)).await?;
    if !now.running {
        break now;
    }
};
println!("{:?} {}", end.exit_code, end.text);
```

`wait_secs` answers as soon as the task ends, 45 seconds at most. What a tool requires stands in `new`, where first, then what; the rest
has setters.

## When it goes wrong

```rust,ignore
use std::time::Duration;

match server.run("make test").deadline(Duration::from_secs(60)).await {
    Ok(out) => println!("{:?}", out.exit_code),
    Err(cmdop::Error::Refused(e)) => eprintln!("refused or failed: {:?}", e.code),
    Err(cmdop::Error::Carrier(e)) => eprintln!("no answer: {e}"),
    Err(e) => return Err(e),
}
```

Decide by `code`, never by the message. After `Error::Carrier`, whether the call ran is then not known, so look before you repeat one that changes something.
An upload that stops is `Error::Upload`; its `transfer` goes on with the same upload. A word that this version does not know arrives as
`Unrecognized`. TLS uses the `rustls` provider your program installed, or ring.

## Whole programs

Fifteen [examples](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:

- [Which computer has that file?](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md) One search over all of them.
- [Start it, close the laptop, come back](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md) for the result.
- [Build on the strong computer, get a link](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md) to what it made.
- [Free disk space, with a human stop](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/cleanup.md): look, ask the person there, then clean.

[Quickstart](https://docs.cmdop.ai/reference/sdk/quickstart) · [Rust reference](https://docs.cmdop.ai/reference/sdk/rust) · [Every tool](https://docs.cmdop.ai/reference/tools) ·
[Errors](https://docs.cmdop.ai/reference/sdk/errors-and-cancellation) · [Source and issues](https://github.com/commandoperator/cmdop-sdk)

Beta: names may still change before the first stable version.
License: MIT.
