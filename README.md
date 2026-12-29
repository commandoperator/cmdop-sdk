<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/cmdop-logo-dark.svg">
    <img src=".github/assets/cmdop-logo-light.svg" alt="CMDOP" width="180">
  </picture>
</p>

<h1 align="center">Your AI. Your computers. Connected.</h1>

<p align="center">
Give ChatGPT, Claude Code, Codex and your own applications access to computers you control.<br>
Open an app. Read a file. Run a build. Come back for the result.
</p>

<p align="center">
  <a href="https://docs.cmdop.ai/guides/connect"><strong>Connect your AI</strong></a> ·
  <a href="#build-with-the-sdk">Build with the SDK</a> ·
  <a href="docs/README.md">Read the docs</a> ·
  <a href="https://cmdop.ai">cmdop.ai</a>
</p>

---

![Illustrated workflow: ChatGPT and Claude Code connect through CMDOP to run tests on a Mac, with VS Code, Chrome and Terminal shown on the computer.](.github/assets/sdk-hero-apps-v1.webp)

*Illustrated workflow: your AI, your applications and a computer you control.*

## Ask here. It happens there.

**“Open Spotify on my Mac.”**

Your AI can act on your computer through CMDOP. An instruction in the chat becomes an action
on the machine you chose, within the access you allow.

Try that scenario with Spotify installed and application control enabled on your Mac.
[Connect your AI](https://docs.cmdop.ai/guides/connect), then ask it to open the app.

## What will you ask your computer to do?

| Ask your AI to… | What happens on your computer |
|---|---|
| “Find nonstop flights from Bali to Bangkok and save them on my Mac.” | A local flight search returned two fares. CMDOP saved them in a report on the Desktop. [See the flight search](docs/stories/google-flights.md). |
| “Ask the Codex on my Mac and bring back its answer.” | CMDOP selected the installed Codex and followed its task until the reply arrived. [See the Codex example](docs/stories/prompt-codex.md). |
| “Start the build. I'll check it later.” | It starts a task you can revisit. [See a remote test run](docs/stories/remote-test-run.md). |

You choose the computer and what is allowed there. A task goes on when the chat is closed.
[More things people ask](docs/stories/README.md).

## Your computers. Your rules.

**No open port.** The computer connects out to your page, so it works behind any router.

**You choose the access.** Each AI and each program has a token of its own, and the token says what it may do.
The computer's own limits and the permissions of its system still hold.

**You see what happened.** Every call is recorded under the one that made it.

**You can end it.** Revoke a token, and its next call is refused.

[Access and authentication](docs/authentication.md)

## Build with the SDK

The same tools from your own program, in four languages. Name a computer and call it:

| To | In TypeScript |
|---|---|
| Run a command | `box.run("make test")` |
| See its output as it comes | `box.stream("make test")` |
| Leave work there and come back | `box.task.start({ command: "make release" })` |
| Find a file | `box.fs.search({ root: "Documents", name: "*.pdf" })` |
| Ask the person there | `box.person.ask({ question, options })` |
| Ask the AI agent installed there | `box.agent.prompt({ prompt })` |

| Language | Install | Start here |
|---|---|---|
| TypeScript, Node.js 20+ | `npm install @cmdop/sdk` | [sdk/typescript](sdk/typescript/README.md) |
| Python 3.10+ | `pip install cmdop` | [sdk/python](sdk/python/README.md) |
| Go 1.26+, beta | `go get github.com/commandoperator/cmdop-sdk/sdk/go` | [sdk/go](sdk/go/README.md) |
| Rust 1.88+, beta | `cargo add cmdop` | [sdk/rust](sdk/rust/README.md) |

You need a computer with CMDOP and a token from your page: [set up both](docs/quickstart.md).

<details>
<summary>First program in TypeScript and Python</summary>

They list your computers, the ones that are switched off too. They read `CMDOP_URL` and `CMDOP_TOKEN` from the environment and need
only `read`.

**TypeScript**

```ts
import { connect } from "@cmdop/sdk";

const client = connect();
try {
  for (const machine of await client.machines()) {
    const info = await client.machine(machine.id).info();
    console.log(info.name, info.state, info.os, info.arch);
  }
} finally {
  await client.close();
}
```

**Python**

```python
import cmdop

with cmdop.connect() as client:
    for machine in client.machines():
        info = client.machine(machine["id"]).info()
        print(info.name, info.state, info.os, info.arch)
```

The same in [Go](sdk/go/README.md) and [Rust](sdk/rust/README.md) · [Complete quickstart](docs/quickstart.md)

</details>

### Whole programs

[Fifteen examples](examples/README.md), the same in every language, each with the output you will see:

- [Which computer has that file?](docs/scenarios/files.md) One search over all of them.
- [Start it, close the laptop, come back](docs/scenarios/long-command.md) for the result.
- [Free disk space, with a human stop](docs/scenarios/cleanup.md): look, ask the person there, then clean.
- [Build on the strong computer, get a link](docs/scenarios/build-elsewhere.md) to the result.
- [Ask the AI agent on that computer](docs/scenarios/agents.md) a question from your program.

## What it works with

ChatGPT, Claude Code and Codex are tried over MCP. The computer can run **macOS or Linux**; other systems:
[feature status](https://docs.cmdop.ai/help/feature-status). You bring your own AI account and your own computers. The core of CMDOP is free;
[plans and limits](https://cmdop.ai/pricing).

CMDOP runs the server for you. You can also [run your own](https://github.com/commandoperator/cmdop-server), on a Linux machine of yours.

## What is in this repository

| Folder | What you find |
|---|---|
| [`sdk/`](sdk/README.md) | the SDK, one folder per language |
| [`examples/`](examples/README.md) | fifteen programs, the same in every language |
| [`docs/`](docs/README.md) | the documentation, a [page for each example](docs/scenarios) and [stories](docs/stories/README.md) |
| [`docker/`](docker/README.md) | how to run CMDOP in a container |
| `tools/` | what checks all of this |

[Errors](docs/errors-and-cancellation.md) · [Versions and support](docs/versions-and-support.md) ·
[Releases](https://github.com/commandoperator/cmdop-sdk/releases) · [Changelog](https://docs.cmdop.ai/help/changelog)

Found a problem or have a useful workflow to share? [Open an issue](https://github.com/commandoperator/cmdop-sdk/issues).
Include a small reproducer for bugs and remove tokens and personal data.
Star the repository if you want to keep these tools handy.

The **SDK is open source under [MIT](LICENSE)**. The rest of the CMDOP platform has its own distribution terms.
Technical documentation here is exported from the public docs site; report corrections through an issue.

[Contribution guide](CONTRIBUTING.md) · [Editorial agent instructions](AGENTS.md)
