# Machines and tools

Choose a target once, then call its typed tool methods.

**In short:** `client.machines()` lists machines; `client.machine(nameOrId)` selects one. Grouped and flat methods call the same tool.

## Select a machine

`machines()` returns rows with an id, name and online state. Select by id if names may change.
`machine()` without a name asks the server to choose the one online machine; when the choice
is ambiguous, specify a name or id. An offline machine cannot answer a call.

## Everything about one computer

`info()` gives what CMDOP knows about a computer, in one call. It is in version 4.1.0 and newer for Python and
TypeScript, and in the Go and Rust betas as `box.Info(ctx)` and `server.info().await?`.

```python
info = client.machine("<machine>").info()
print(info.name, info.state, info.os, info.ip)
if info.system:
    print(info.system.hostname, info.system.memory_available)
```

```typescript
const info = await client.machine("<machine>").info();
console.log(info.name, info.state, info.os, info.ip, info.system?.hostname);
```

You get `name`, `own_name`, `os`, `arch`, `kind`, `state`, `program`, `last_seen`, `link` and `place`, the internet address in `ip`,
and in `system` what [`sys_info`](https://docs.cmdop.ai/reference/tools/sys_info) answers. An offline computer is an answer too, not an error.

What cannot be given is null, and `missing` says why:

| Part | Reason | What it means |
|---|---|---|
| `ip` | `needs_exec`, `needs_network` | The token or the computer does not allow running commands, or using the network. A token that only reads gets no address. |
| `ip` | `needs_sdk` | Asked over MCP. AI apps are not given the address. |
| `ip` | `not_seen` | The server does not know the address. |
| `system` | `denied`, `timed_out`, `failed` | The computer does not allow it, did not answer in time, or could not answer. |
| both | `offline`, `paused` | The computer is not connected, or its owner paused it. |

`ip` is the public address that the computer's connection comes from: at home the router's, behind a VPN the VPN's. It is not always
an address you can connect to.

## Machine methods

In TypeScript, `box.fs.read({ path: "/tmp/notes.txt" })` and
`box.fs_read({ path: "/tmp/notes.txt" })` call the same tool.
In Python, `box.fs.read(path="/tmp/notes.txt")` and `box.fs_read(path="/tmp/notes.txt")` do the same.

Arguments and typed results follow the [tool reference](https://docs.cmdop.ai/reference/tools).
The short forms `run`, `stream` and `screenshot` provide convenient command and image handling.
Use `client.call("sys_info", {}, { machine: "<machine>" })` in TypeScript or
`client.call("sys_info", {}, machine="<machine>")` in Python for a call by tool name.

## Ask the person at a machine to choose

[`person_ask`](https://docs.cmdop.ai/reference/tools/person_ask) shows your question and two to four buttons in a small panel on a Mac. The Mac runs
CMDOP 0.1.66 or newer with CMDOP Desktop, and its row lists the tool. Reading access is enough. Give each option a stable ID, so
changing its label keeps the meaning of the answer.

Call it by name. A question that waits longer than 45 seconds returns `waiting` with an `ask`: call again with that `ask` alone.

```python
args = {"question": "Which report do you want?", "options": [{"id": "day", "label": "Today"}, {"id": "week", "label": "This week"}]}
reply = client.call("person_ask", args, machine="<machine>")
while reply["outcome"] == "waiting":
    reply = client.call("person_ask", {"ask": reply["ask"]}, machine="<machine>")
print(reply["answer"] if reply["outcome"] == "answered" else reply["outcome"])
```

```typescript
type Reply = { outcome: string; answer?: string | null; ask?: string | null };
const args = { question: "Which report do you want?", options: [{ id: "day", label: "Today" }, { id: "week", label: "This week" }] };
let reply = (await client.call("person_ask", args, { machine: "<machine>" })) as Reply;
while (reply.outcome === "waiting") {
  reply = (await client.call("person_ask", { ask: reply.ask }, { machine: "<machine>" })) as Reply;
}
console.log(reply.outcome === "answered" ? reply.answer : reply.outcome);
```

The question stays for up to 5 minutes. `closed` means that the person chose "Not now", and `timeout` that nobody answered: go on
without an answer. An answer is a choice about this question and no permission for anything. The identity of the person at the
screen is unknown.

The question and `text` together have up to 300 characters, a button up to 24; more is refused. The machine needs CMDOP 0.1.66 or newer.

## Client methods

These tools have no machine argument: `machines_list`, `tasks_list`, `history_search`,
`docs_read` and `showtime_guide`. Call them on the client, not on `box`.
For example, `await client.docs_read()` in TypeScript or `client.docs_read()` in Python
returns the documentation index as text. Supply `path` to read a page.

## Discover before using

Read a row's advertised tools and the current reference before using a capability on an older machine.
An older machine may answer [unknown_tool](https://docs.cmdop.ai/reference/errors/unknown_tool). Update that machine
or choose an available tool; changing a method's spelling does not add a missing capability.

[SDK](README.md) · [Versions and support](versions-and-support.md)
