# @cmdop/sdk

**Run commands, move files and leave work on your own computers, from TypeScript.**

A computer with [CMDOP](https://cmdop.ai) connects out to your page, so it needs no open port and no public address. Your program names it
and calls it. The token decides what the program may do there, and every call stands in your record.

| To | Write | Access |
|---|---|---|
| Run a command | `box.run("make test")` | `exec` |
| See its output as it comes | `box.stream("make test")` | `exec` |
| Leave work there and come back | `box.task.start({ command: "make release" })` | `exec`, `read` |
| Find a file | `box.fs.search({ root: "Documents", name: "*.pdf" })` | `read` |
| Copy a file there | `uploadFile(box, "report.pdf", "/srv/report.pdf")` | `write` |
| See the screen | `box.screenshot()` | `screen` |
| Ask the person there | `box.person.ask({ question, options })` | `read` |
| Ask the AI agent installed there | `box.agent.prompt({ prompt })` | `agent` |

These are the tools that AI agents reach through MCP, each with typed arguments and a typed result.

## Set up

1. [Install CMDOP](https://cmdop.ai/download) on a computer, macOS or Linux, and bring it online on your page.
2. On your page, under **Developers**, create a token for your program. Start with `read`; the table above says what else a job needs.
3. Install the package and say where your page is and who you are:

```bash
npm install @cmdop/sdk
export CMDOP_URL="https://<workspace>.cmdop.dev"
export CMDOP_TOKEN="<your token>"
```

Node.js 20 or newer. Keep the token out of your code.

## Your first program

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

It prints your computers, the ones that are switched off too:

```text
studio online macos aarch64
box online linux x86_64
attic offline linux aarch64
```

## Run something there

`client.machine("box")` names one computer. The rest of this page is inside the `try` above, with `exec` for the token.

```ts
const box = client.machine("box");
const { exit_code, stdout } = await box.run("uptime");
console.log(exit_code, stdout);

const run = box.stream("make test");
for await (const piece of run) process.stdout.write(piece.data);
console.log("exit", (await run.result).exit_code);
```

Leaving the loop early stops the command. A command that fails is a result with its `exit_code`, not an error.

## Leave work there

A task belongs to the computer: it goes on when your program ends.

```ts
const { task } = await box.task.start({ command: "make release" });
let now = await box.task.output({ task, wait_secs: 45 });
while (now.running) now = await box.task.output({ task, wait_secs: 45 });
console.log(now.exit_code, now.text);
```

`wait_secs` answers as soon as the task ends, 45 seconds at most.

## When it goes wrong

```ts
import { CarrierError, CmdopError } from "@cmdop/sdk";

try {
  await box.run("make test", {}, { deadline: 60_000 });
} catch (error) {
  if (error instanceof CmdopError) console.error("refused or failed:", error.code);
  else if (error instanceof CarrierError) console.error("no answer:", error.message);
  else throw error;
}
```

Decide by `code`, never by the message. After a `CarrierError`, whether the call ran is then not known, so look before you repeat one that changes something.
`deadline` is in milliseconds; an `AbortSignal` as `signal` stops a call.

## Whole programs

Fifteen [examples](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:

- [Which computer has that file?](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md) One search over all of them.
- [Start it, close the laptop, come back](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md) for the result.
- [Build on the strong computer, get a link](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md) to what it made.
- [Free disk space, with a human stop](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/cleanup.md): look, ask the person there, then clean.

[Quickstart](https://docs.cmdop.ai/reference/sdk/quickstart) · [TypeScript reference](https://docs.cmdop.ai/reference/sdk/typescript) · [Every tool](https://docs.cmdop.ai/reference/tools) ·
[Errors](https://docs.cmdop.ai/reference/sdk/errors-and-cancellation) · [Source and issues](https://github.com/commandoperator/cmdop-sdk)

License: MIT.
