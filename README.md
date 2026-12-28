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
| “Find nonstop flights from Bali to Bangkok and save them on my Mac.” | A local flight search returned two fares. CMDOP saved them in a report on the Desktop. [See the flight search](examples/showcase/google-flights.md). |
| “Ask the Codex on my Mac and bring back its answer.” | CMDOP selected the installed Codex and followed its task until the reply arrived. [See the Codex example](examples/showcase/prompt-codex.md). |
| “Start the build. I'll check it later.” | It starts a task you can revisit. [See a remote test run](examples/showcase/remote-test-run.md). |

Each workflow needs the corresponding access. You choose the computer and the permissions.
Persistent tasks can outlive the call or chat; retained output is bounded and does not survive
a machine-program restart. [Explore the workflows](docs/examples.md).

## Your computers. Your rules.

**Choose the access.** Give each AI client or application its own agent token and permissions.
The computer's access limits and operating system permissions still apply.

**See what happened.** Tool calls are recorded under the agent that made them.

**Disconnect an integration.** Revoke its agent token to prevent its next call.

[Access and authentication](docs/authentication.md)

## Build with the SDK

Use the same computer tools from TypeScript, Python, Go or Rust. Start by listing your computers.

| TypeScript, Node.js 20+ | Python 3.10+ | Go 1.26+, beta | Rust 1.88+, beta |
|---|---|---|---|
| `npm install @cmdop/sdk` | `pip install cmdop` | `go get github.com/commandoperator/cmdop-sdk/sdk/go` | `cargo add cmdop` |

[Set up your computer and token](docs/quickstart.md), then try a first program.
The SDK connects to CMDOP; install the machine program separately.

<details>
<summary>First program in TypeScript and Python</summary>

These programs use `CMDOP_URL` and `CMDOP_TOKEN` from your environment and need read access.
They print the name, state, operating system and architecture of each of your computers.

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

### Jobs for your computers

[Fifteen examples](examples/README.md), each in all four languages, with the output you will see:

- [Which computer has that file?](examples/scenarios/files.md) One search over all of them.
- [Start it, close the laptop, come back](examples/scenarios/long-command.md) for the result.
- [Free disk space, with a human stop](examples/scenarios/cleanup.md): look, ask the person there, then clean.
- [Build on the strong computer, get a link](examples/scenarios/build-elsewhere.md) to the result.
- [Ask the AI agent on that computer](examples/scenarios/agents.md) a question from your program.

## Bring the tools you already use

ChatGPT, Claude Code and Codex connections have been verified over MCP. The SDKs are
published on npm, PyPI, crates.io and as a Go module. The machine program is available for **macOS and Linux**;
see [feature status](https://docs.cmdop.ai/help/feature-status) for other platforms.

Bring your existing AI account and your computers. CMDOP offers a free core;
see [pricing](https://cmdop.ai/pricing) for current plan terms and limits.

## Go further

[Run the Docker demo](examples/docker/README.md) · [SDK documentation](docs/README.md) · [Workflow showcase](examples/showcase/README.md) · [Examples](examples/README.md) ·
[TypeScript](docs/typescript.md) · [Python](docs/python.md) · [Go](docs/go.md) · [Rust](docs/rust.md) ·
[Versions and support](docs/versions-and-support.md) ·
[Releases](https://github.com/commandoperator/cmdop-sdk/releases)

Found a problem or have a useful workflow to share? [Open an issue](https://github.com/commandoperator/cmdop-sdk/issues).
Include a small reproducer for bugs and remove tokens and personal data.
Star the repository if you want to keep these tools handy.

The **SDK is open source under [MIT](LICENSE)**. The rest of the CMDOP platform has its own distribution terms.
Technical documentation here is exported from the public docs site; report corrections through an issue.

[Contribution guide](CONTRIBUTING.md) · [Editorial agent instructions](AGENTS.md)
