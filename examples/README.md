# SDK examples

Generated from `examples/catalog.json`; edit the inventory, not this index.

[Setup and execution guide](../docs/examples/run.md).
Source availability does not establish live integration verification.

| Example | Python | TypeScript | Access | Local check |
|---|---|---|---|---|
| [List your computers: name, state, system](../docs/quickstart.md) | [hello.py](python/hello.py) | [hello.ts](typescript/hello.ts) | `read` | outcome |
| [Inspect online computers and their connection quality](../docs/examples.md) | [fleet.py](python/fleet.py) | [fleet.ts](typescript/fleet.ts) | `read` | outcome |
| [Check free space on one mount](../docs/quickstart.md) | [disk-space.py](python/disk-space.py) | [disk-space.ts](typescript/disk-space.ts) | `read` | outcome |
| [List a machine's files](../docs/files-and-screen.md) | [files.py](python/files.py) | [files.ts](typescript/files.ts) | `read` | outcome |
| [Read the demo guide and task summary](../docs/examples.md) | [showtime.py](python/showtime.py) | [showtime.ts](typescript/showtime.ts) | `read` | outcome |
| [Discover installed agents without prompting](../docs/agents.md) | [agents.py](python/agents.py) | [agents.ts](typescript/agents.ts) | `read` | smoke |
| [Ask the person at a computer to choose](../docs/machines-and-tools.md) | [ask-person.py](python/ask-person.py) | [ask-person.ts](typescript/ask-person.ts) | `read` | outcome |
| [List the previews your machines offer](../docs/examples/previews.md) | [previews.py](python/previews.py) | [previews.ts](typescript/previews.ts) | `read` | outcome |
| [Give the user one file of a computer as a link](../docs/files-and-screen.md) | [fs-share.py](python/fs-share.py) | [fs-share.ts](typescript/fs-share.ts) | `write` | outcome |
| [Read a build report from a machine-local MCP server](../docs/commands-and-tasks.md) | [local-mcp.py](python/local-mcp.py) | [local-mcp.ts](typescript/local-mcp.ts) | `exec` | outcome |
| [Run one function the owner approved, without exec](../docs/commands-and-tasks.md) | [capability.py](python/capability.py) | [capability.ts](typescript/capability.ts) | `exec` | outcome |
| [Find nonstop Bali to Bangkok flights through local Fli MCP](../docs/examples/google-flights.md) | [google-flights.py](python/google-flights.py) | [google-flights.ts](typescript/google-flights.ts) | `exec`, `network` | outcome |
| [Run and verify a bounded command](../docs/commands-and-tasks.md) | [command.py](python/command.py) | [command.ts](typescript/command.ts) | `exec` | outcome |
| [Let a long command go on as a task and read its end](../docs/commands-and-tasks.md) | [long-command.py](python/long-command.py) | [long-command.ts](typescript/long-command.ts) | `exec` | outcome |
| [Ask Codex explicitly](../docs/examples/codex.md) | [codex.py](python/agents/codex.py) | [codex.ts](typescript/agents/codex.ts) | `read`, `agent` | outcome |
| [Ask Claude Code explicitly](../docs/examples/claude-code.md) | [claude-code.py](python/agents/claude-code.py) | [claude-code.ts](typescript/agents/claude-code.ts) | `read`, `agent` | outcome |
