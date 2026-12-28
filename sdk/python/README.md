# cmdop

Your computers' tools from Python, sync and async. Use the same tools AI agents call through MCP,
with typed results, your agent's grant and a record of each call.

```bash
pip install cmdop
```

Requires Python 3.10+. [Install CMDOP](https://cmdop.ai/download) on a computer, bring it online on
your page and create an agent token on its Developers page. Set `CMDOP_URL` to your page's address
(`https://<workspace>.cmdop.dev`) and `CMDOP_TOKEN` through your environment.
The SDK does not install the machine program. Start with the `read` risk class.

```python
import cmdop

with cmdop.connect() as client:
    for machine in client.machines():
        info = client.machine(machine["id"]).info()
        print(info.name, info.state, info.os, info.arch)
```

The program prints the name, state, operating system and architecture of each of your computers, an offline one too.
`info` also has the kind of computer, its link and its `system`: memory, disks, uptime. What it cannot tell is named in
`info.missing`; the internet address `ip` needs `exec` and `network` for the agent and the machine.

## Async

```python
import asyncio
import cmdop

async def main():
    async with cmdop.connect_async() as client:
        for machine in await client.machines():
            info = await client.machine(machine["id"]).info()
            print(info.name, info.state, info.os, info.arch)

asyncio.run(main())
```

## Examples

[Fifteen whole programs](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:
[a search on all your computers at once](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md), [a long command you come back to](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md),
[a build on the strong computer](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md), [a question to the person there](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/ask-person.md) and more.

## Commands and streaming

Inside the connected client's `with` block, with `exec` allowed for the agent and machine:

```python
box = client.machine("<machine>")
print(box.run("uptime").stdout)
run = box.stream("printf 'hello\\n'")
for piece in run:
    print(piece.data, end="")
print(run.result.exit_code)
```

`box.fs.read(path=...)` and `box.fs_read(path=...)` call the same typed tool.
`box.screenshot()` decodes the image. `client.tasks_list()` and `client.docs_read()` need no
machine. Installed agents use `box.agent.*` and the `agent` risk class.

## Deadlines and errors

`box.run("uptime", deadline=5)` limits the call to five seconds.
Branch on `cmdop.CmdopError.code`; `cmdop.CarrierError` means the connection broke before an
answer arrived. Do not blindly repeat writes after a connection failure.
Call `run.cancel()` explicitly when leaving a synchronous stream early. Async streams use
`async for`, `await run.result()` and `await run.cancel()`.

[Quickstart](https://docs.cmdop.ai/reference/sdk/quickstart) ·
[Python API](https://docs.cmdop.ai/reference/sdk/python) ·
[MCP client setup](https://docs.cmdop.ai/guides/connect) ·
[Source and issues](https://github.com/commandoperator/cmdop-sdk)

License: MIT.
