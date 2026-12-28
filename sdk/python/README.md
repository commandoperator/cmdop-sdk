# cmdop

**Run commands, move files and leave work on your own computers, from Python.**

A computer with [CMDOP](https://cmdop.ai) connects out to your page, so it needs no open port and no public address. Your program names it
and calls it. The token decides what the program may do there, and every call stands in your record. Sync and async.

| To | Write | Access |
|---|---|---|
| Run a command | `box.run("make test")` | `exec` |
| See its output as it comes | `box.stream("make test")` | `exec` |
| Leave work there and come back | `box.task.start(command="make release")` | `exec`, `read` |
| Find a file | `box.fs.search(root="Documents", name="*.pdf")` | `read` |
| Copy a file there | `cmdop.upload_file(box, "report.pdf", "/srv/report.pdf")` | `write` |
| See the screen | `box.screenshot()` | `screen` |
| Ask the person there | `box.person.ask(question=..., options=[...])` | `read` |
| Ask the AI agent installed there | `box.agent.prompt(prompt=...)` | `agent` |

These are the tools that AI agents reach through MCP, each with typed arguments and a typed result.

## Set up

1. [Install CMDOP](https://cmdop.ai/download) on a computer, macOS or Linux, and bring it online on your page.
2. On your page, under **Developers**, create a token for your program. Start with `read`; the table above says what else a job needs.
3. Install the package and say where your page is and who you are:

```bash
pip install cmdop
export CMDOP_URL="https://<workspace>.cmdop.dev"
export CMDOP_TOKEN="<your token>"
```

Python 3.10 or newer. Keep the token out of your code.

## Your first program

```python
import cmdop

with cmdop.connect() as client:
    for machine in client.machines():
        info = client.machine(machine["id"]).info()
        print(info.name, info.state, info.os, info.arch)
```

It prints your computers, the ones that are switched off too:

```text
studio online macos aarch64
box online linux x86_64
attic offline linux aarch64
```

## Run something there

`client.machine("box")` names one computer. The rest of this page is inside the `with` above, with `exec` for the token.

```python
box = client.machine("box")
done = box.run("uptime")
print(done.exit_code, done.stdout)

run = box.stream("make test")
for piece in run:
    print(piece.data, end="")
print("exit", run.result.exit_code)
```

To leave the loop early, call `run.cancel()`: it stops the command. A command that fails is a result with its `exit_code`, not an exception.

## Leave work there

A task belongs to the computer: it goes on when your program ends.

```python
task = box.task.start(command="make release").task
now = box.task.output(task=task, wait_secs=45)
while now.running:
    now = box.task.output(task=task, wait_secs=45)
print(now.exit_code, now.text)
```

`wait_secs` answers as soon as the task ends, 45 seconds at most.

## Async

The same calls with `await`, for many computers at once:

```python
import asyncio
import cmdop

async def main():
    async with cmdop.connect_async() as client:
        online = [m for m in await client.machines() if m["online"]]
        answers = await asyncio.gather(*(client.machine(m["id"]).run("uptime") for m in online))
        for m, done in zip(online, answers):
            print(m["name"], done.stdout.strip())

asyncio.run(main())
```

## When it goes wrong

```python
try:
    box.run("make test", deadline=60)
except cmdop.CmdopError as error:
    print("refused or failed:", error.code)
except cmdop.CarrierError as error:
    print("no answer:", error)
```

Decide by `code`, never by the message. After a `CarrierError`, whether the call ran is then not known, so look before you repeat one that changes something.
`deadline` is in seconds.

## Whole programs

Fifteen [examples](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:

- [Which computer has that file?](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md) One search over all of them.
- [Start it, close the laptop, come back](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md) for the result.
- [Build on the strong computer, get a link](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md) to what it made.
- [Free disk space, with a human stop](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/cleanup.md): look, ask the person there, then clean.

[Quickstart](https://docs.cmdop.ai/reference/sdk/quickstart) · [Python reference](https://docs.cmdop.ai/reference/sdk/python) · [Every tool](https://docs.cmdop.ai/reference/tools) ·
[Errors](https://docs.cmdop.ai/reference/sdk/errors-and-cancellation) · [Source and issues](https://github.com/commandoperator/cmdop-sdk)

License: MIT.
