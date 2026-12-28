# Examples

Small programs for jobs on your own computers. Each one is there in TypeScript, Python, Go and Rust, does the same and
prints the same, so read the language you know.

## Set up

1. [Install CMDOP](https://cmdop.ai/download) on a computer and bring it online on your page.
2. Create a token for your program on your page, under **Developers**. Start with `read`; each example says what it needs.
3. Tell your terminal where and who you are:

```sh
export CMDOP_URL="https://<workspace>.cmdop.dev"
export CMDOP_TOKEN="<your token>"
```

Then take your language:

| | Once | Your first program |
|---|---|---|
| TypeScript, Node 20 | `cd typescript && npm install` | `npx tsx hello.ts` |
| Python 3.10 | `cd python && pip install -r requirements.txt` | `python hello.py` |
| Go 1.26, beta | `cd go` | `go run ./hello` |
| Rust 1.88, beta | `cd rust` | `cargo run --bin hello` |

Each folder stands alone: take the one of your language. `data/` in it holds the files that three of the programs use.

## Choose

A name opens its page: what you see, what it may touch, how it works. In brackets: access only for a part you ask for.

### First steps

| Example | What it does | Access | |
|---|---|---|---|
| [Meet your computers](../docs/scenarios/hello.md) | List your computers with their state and system, the ones that are switched off too. | `read` | [TypeScript](typescript/hello.ts) · [Python](python/hello.py) · [Go](go/hello/main.go) · [Rust](rust/hello.rs) |
| [Run a command and watch it live](../docs/scenarios/command.md) | Its output arrives as it is written, from a computer behind any router. | `exec` | [TypeScript](typescript/command.ts) · [Python](python/command.py) · [Go](go/command/main.go) · [Rust](rust/command.rs) |
| [Ask whoever is at the computer](../docs/scenarios/ask-person.md) | Put a question on a real screen and go on with the answer. | `read` | [TypeScript](typescript/ask-person.ts) · [Python](python/ask-person.py) · [Go](go/ask-person/main.go) · [Rust](rust/ask-person.rs) |
| [Put one file on several computers](../docs/scenarios/send-file.md) | No shared drive and no open port; every copy is checked. | `read`, `write` | [TypeScript](typescript/send-file.ts) · [Python](python/send-file.py) · [Go](go/send-file/main.go) · [Rust](rust/send-file.rs) |

### Every day

| Example | What it does | Access | |
|---|---|---|---|
| [Which computer has that file?](../docs/scenarios/files.md) | One search over all your computers at the same time. | `read` | [TypeScript](typescript/files.ts) · [Python](python/files.py) · [Go](go/files/main.go) · [Rust](rust/files.rs) |
| [Start it, close the laptop, come back](../docs/scenarios/long-command.md) | The work belongs to that computer and outlives your program. | `read`, `exec` | [TypeScript](typescript/long-command.ts) · [Python](python/long-command.py) · [Go](go/long-command/main.go) · [Rust](rust/long-command.rs) |
| [What did my agents do today?](../docs/scenarios/activity.md) | One timeline over all computers: who ran what, and what was refused. | `read` | [TypeScript](typescript/activity.ts) · [Python](python/activity.py) · [Go](go/activity/main.go) · [Rust](rust/activity.rs) |
| [Free disk space, with a human stop](../docs/scenarios/cleanup.md) | Look first, ask the person at that computer, and only then remove old caches. | `read`, (`destructive`) | [TypeScript](typescript/cleanup.ts) · [Python](python/cleanup.py) · [Go](go/cleanup/main.go) · [Rust](rust/cleanup.rs) |

### Put together

| Example | What it does | Access | |
|---|---|---|---|
| [One page about all your computers, as a link](../docs/scenarios/fleet.md) | Ask every computer at once, keep the page on one of them, open it in your browser. | `read`, `write` | [TypeScript](typescript/fleet.ts) · [Python](python/fleet.py) · [Go](go/fleet/main.go) · [Rust](rust/fleet.rs) |
| [One command on every system](../docs/scenarios/check-everywhere.md) | A small test matrix on hardware you already own. | `exec` | [TypeScript](typescript/check-everywhere.ts) · [Python](python/check-everywhere.py) · [Go](go/check-everywhere/main.go) · [Rust](rust/check-everywhere.rs) |
| [Build on the strong computer, get a link](../docs/scenarios/build-elsewhere.md) | Send the source, watch the build, download the result. | `read`, `write`, `exec` | [TypeScript](typescript/build-elsewhere.ts) · [Python](python/build-elsewhere.py) · [Go](go/build-elsewhere/main.go) · [Rust](rust/build-elsewhere.rs) |
| [All your screens on one page](../docs/scenarios/screen-wall.md) | A picture of every screen, kept on your own computer. | `screen` | [TypeScript](typescript/screen-wall.ts) · [Python](python/screen-wall.py) · [Go](go/screen-wall/main.go) · [Rust](rust/screen-wall.rs) |

### Agents and tools

| Example | What it does | Access | |
|---|---|---|---|
| [Ask the AI agent on that computer](../docs/scenarios/agents.md) | See which agents are installed and put a question to one of them. | `read`, (`agent`) | [TypeScript](typescript/agents.ts) · [Python](python/agents.py) · [Go](go/agents/main.go) · [Rust](rust/agents.rs) |
| [Run only what the owner approved](../docs/scenarios/capability.md) | Call one named function without access to commands or files. | one approved function | [TypeScript](typescript/capability.ts) · [Python](python/capability.py) · [Go](go/capability/main.go) · [Rust](rust/capability.rs) |
| [Find flights with a tool that runs at home](../docs/scenarios/google-flights.md) | Run an MCP server on your own computer and use its answer. | `exec`, `network` | [TypeScript](typescript/google-flights.ts) · [Python](python/google-flights.py) · [Go](go/google-flights/main.go) · [Rust](rust/google-flights.rs) |

## What you can rely on

- A computer is named by you. No example picks one by itself for something that changes it.
- Files are only created, in `~/cmdop-examples` on that computer, and every path is printed. Remove the folder when you
  are done. Only [cleanup](../docs/scenarios/cleanup.md) deletes, only old caches, and only with `--apply`.
- The words of other computers, their people and their agents are shown, never run.
- The exit code is 0 when it is done, 1 when it failed and 3 when the work still goes on.
  (`go run` makes every failure a 1; build the program to see the 3.)

Versions here: TypeScript 4.3.1, Python 4.3.1, Go 0.2.1 (beta), Rust 0.2.1 (beta). The programs are checked against a stand-in server in every language: `python3 tools/examples/check.py`
at the top of the repository needs no token and no computer. How the SDK works: [documentation](../docs/README.md).
A whole application in a container that joins your computers: [docker](../docker/README.md).
