# cmdop for Rust

Your computers' tools from Rust. Use the same tools AI agents call through MCP, with typed arguments and results, your
agent's grant and a record of each call.

```bash
cargo add cmdop
cargo add tokio --features macros,rt-multi-thread
```

Requires Rust 1.88+ and Tokio. [Install CMDOP](https://cmdop.ai/download) on a computer, bring it online on your page and
create an agent token on its Developers page. Set `CMDOP_URL` to your page's address (`https://<workspace>.cmdop.dev`) and
`CMDOP_TOKEN` through your environment. The SDK does not install the machine program. Start with the `read` risk class.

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

The program prints the name, state, operating system and architecture of each of your computers, an offline one too.
`info` also has the kind of computer, its link and its `system`: memory, disks, uptime. What it cannot tell is named in
`missing`; the internet address `ip` needs `exec` and `network` for the agent and the machine.

`client.machine("box")` names one computer. `client.only_machine()` is the only one online, and refused when there are several.

## Examples

[Fifteen whole programs](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:
[a search on all your computers at once](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md), [a long command you come back to](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md),
[a build on the strong computer](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md), [a question to the person there](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/ask-person.md) and more.

## Commands and streaming

With `exec` allowed for the agent and the machine:

```rust,ignore
let server = client.machine("box");
let out = server.run("uptime").deadline(Duration::from_secs(10)).await?;

let mut run = server.stream("make test");
while let Some(piece) = run.next().await {
    print!("{}", piece.data);
}
let result = run.result().await?;
```

Dropping a call that is not finished, or a run, stops the command on the computer.

## Files

`server.upload_file("report.pdf", "/srv/report.pdf").await?` copies a local file of up to 256 MiB in pieces. When it stops, the
error is `Error::Upload`, and its `transfer` goes on with the same upload.

## Arguments, answers, errors

`server.fs_read(FsReadArgs::new("notes.md").offset(10))` and `server.fs().read(...)` call the same tool: what is required
stands in `new`, the rest has setters. Lists of words grow, so a word that this version does not know arrives as
`Unrecognized`.

```rust,ignore
if err.code() == Some(&ErrorCode::Denied) {
    // the agent's grant does not cover this
}
```

`Error::Refused` is a refusal with a code. `Error::Carrier` means that the server could not be reached or its answer not
read; whether the call ran is then not known, so do not simply repeat a call that changes something.

TLS uses the `rustls` provider your program installed, or ring.

Beta: names may still change before the first stable version.
