# SDK

Run commands, move files and leave work on your own computers, from your own program. The computer connects out to your page, so it
needs no open port. The program calls the same tools as an AI agent over MCP, may do what its token allows, and every call is recorded.

**In short:** install the package of your language; set `CMDOP_TOKEN` (an agent token) and `CMDOP_URL` (your page's address);
`connect().machine("box").run("uptime")`.

| Language | Package | Page |
|---|---|---|
| TypeScript, Node 20+ | npm [`@cmdop/sdk`](https://www.npmjs.com/package/@cmdop/sdk) | [TypeScript](typescript.md) |
| Python 3.10+ | PyPI [`cmdop`](https://pypi.org/project/cmdop/) | [Python](python.md) |
| Go 1.26+, beta | Go module [`github.com/commandoperator/cmdop-sdk/sdk/go`](https://pkg.go.dev/github.com/commandoperator/cmdop-sdk/sdk/go) | [Go](go.md) |
| Rust 1.88+, beta | crates.io [`cmdop`](https://docs.rs/cmdop) | [Rust](rust.md) |

The current version is the one the registry shows; what changed in each: [changelog](https://docs.cmdop.ai/help/changelog).

Source: [github.com/commandoperator/cmdop-sdk](https://github.com/commandoperator/cmdop-sdk). License: MIT.

## What it does

| To | In TypeScript | Risk class |
|---|---|---|
| Run a command | `box.run("make test")` | `exec` |
| See its output as it comes | `box.stream("make test")` | `exec` |
| Leave work there and come back | `box.task.start({ command: "make release" })` | `exec`, `read` |
| Find a file | `box.fs.search({ root: "Documents", name: "*.pdf" })` | `read` |
| Copy a file there | `uploadFile(box, "report.pdf", "/srv/report.pdf")` | `write` |
| See the screen | `box.screenshot()` | `screen` |
| Ask the person there | `box.person.ask({ question, options })` | `read` |
| Ask the AI agent installed there | `box.agent.prompt({ prompt })` | `agent` |

The other languages have the same calls, written their way.

## Start here

- [Quickstart](quickstart.md): install, connect and read a machine.
- [Authentication](authentication.md): settings, agent grants and revocation.
- [TypeScript](typescript.md), [Python](python.md), [Go](go.md) and [Rust](rust.md): language API and lifecycle.
- [Machines and tools](machines-and-tools.md): selection, method groups and client tools.
- [Commands and tasks](commands-and-tasks.md): results, streaming and work you revisit.
- [Files and screenshots](files-and-screen.md): encoding, truncation and screen permissions.
- [Installed AI agents](agents.md): prompts, sessions and longer runs.
- [Errors and cancellation](errors-and-cancellation.md): deadlines, codes and safe recovery.
- [Examples](examples/catalog.md): 15 programs, each in all four languages, with what they print.
- [Versions and support](versions-and-support.md): compatibility and reproducible issues.
- [Docker](docker.md): an application in a container that joins your computers.

## Shared capabilities

- **A typed method per tool** on a machine, with the arguments and result of its
  [tool page](https://docs.cmdop.ai/reference/tools), also under its group (`box.fs.read`). A tool added to CMDOP comes with
  the next SDK version.
- **`run` and `stream`** for commands: `run` waits for the result; `stream` gives the output as it
  comes, then the same result. Leaving the loop early stops the command.
- **`call(tool, args)`** reaches any tool by name.
- **The workspace's own tools** as methods of the client, with no machine: `machines_list`, `tasks_list`,
  `history_search`, `docs_read` (this documentation, the contents first, then a page by path) and `showtime_guide`,
  the guide an agent follows for a short live demo on your machines.
  They are the same tools an agent sees over MCP.
- **A deadline per call.** The call keeps the shorter of yours and the tool's own time; past it the
  answer is `timed_out`.
- **It names itself.** Each request says which SDK and version sent it (`x-cmdop-client: python/<version>`, `node/…`,
  `go/…` or `rust/…`), so Activity shows "Python SDK" or "Go SDK" as the caller. Nothing else about your program is sent.
- **One error type** with the [error code](https://docs.cmdop.ai/reference/errors) as `code`. Decide by the code, never by
  the message. A connection that breaks is a separate error, not a result.

## Before you start

A machine online on your page and an agent token for your program (**Developers**, in the menu), in the
environment as `CMDOP_TOKEN`; your page's address (`https://<workspace>.cmdop.dev`) as `CMDOP_URL`.
The token is held to the agent's grant. Never put it in code you commit, in a URL or in a log.

The SDK uses the [HTTP API](https://docs.cmdop.ai/reference/http): `/api/v1/machines`, `/api/v1/call` and
`/api/v1/call/stream`. Calls from a paired client, encrypted end to end, are not in the published
packages yet: [sealed calls](https://docs.cmdop.ai/concepts/sealed-calls).

## The same tools over MCP

CMDOP is also an MCP server. An agent reaches the same tools at `https://<workspace>.cmdop.dev/mcp`
(streamable HTTP) with an agent token as `Authorization: Bearer`: the kind of token the SDK takes,
held to the same grant, each call recorded the same way. Give each program and each agent its own
token, so the record says which one acted. The command or settings for each client:
[Connect an agent](https://docs.cmdop.ai/guides/connect).

## Versions

TypeScript and Python share one version; Go and Rust are in beta and have versions of their own. Within a major version, tools, arguments, result fields and error
codes are only added; in a beta, names may still change. A machine with an older `cmdop`
program answers a tool it does not have yet with `unknown_tool`.

---

Documentation snapshot from the [CMDOP documentation](https://docs.cmdop.ai/reference/sdk).
Source revision: a0afb9d6e1edcb9d02f9b9bb545d627c4f56e58a. The live site may contain newer changes.
