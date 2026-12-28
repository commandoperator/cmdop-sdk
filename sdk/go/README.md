# cmdop for Go

**Run commands, move files and leave work on your own computers, from Go.**

A computer with [CMDOP](https://cmdop.ai) connects out to your page, so it needs no open port and no public address. Your program names it
and calls it. The token decides what the program may do there, and every call stands in your record. Standard library only.

| To | Write | Access |
|---|---|---|
| Run a command | `box.Run(ctx, "make test")` | `exec` |
| See its output as it comes | `box.Stream(ctx, "make test")` | `exec` |
| Leave work there and come back | `box.Task.Start(ctx, cmdop.TaskStartArgs{Command: &command})` | `exec`, `read` |
| Find a file | `box.Fs.Search(ctx, cmdop.FsSearchArgs{Root: "Documents", Name: &pattern})` | `read` |
| Copy a file there | `box.UploadFile(ctx, "report.pdf", "/srv/report.pdf")` | `write` |
| See the screen | `box.Screenshot(ctx)` | `screen` |
| Ask the person there | `box.Person.Ask(ctx, cmdop.PersonAskArgs{…})` | `read` |
| Ask the AI agent installed there | `box.Agent.Prompt(ctx, cmdop.AgentPromptArgs{Prompt: question})` | `agent` |

These are the tools that AI agents reach through MCP, each with typed arguments and a typed result.

## Set up

1. [Install CMDOP](https://cmdop.ai/download) on a computer, macOS or Linux, and bring it online on your page.
2. On your page, under **Developers**, create a token for your program. Start with `read`; the table above says what else a job needs.
3. Install the package and say where your page is and who you are:

```bash
go get github.com/commandoperator/cmdop-sdk/sdk/go
export CMDOP_URL="https://<workspace>.cmdop.dev"
export CMDOP_TOKEN="<your token>"
```

Go 1.26 or newer. Keep the token out of your code.

## Your first program

```go
package main

import (
	"context"
	"fmt"
	"log"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	client, err := cmdop.Connect()
	if err != nil {
		log.Fatal(err)
	}
	defer client.Close()

	ctx := context.Background()
	machines, err := client.Machines(ctx)
	if err != nil {
		log.Fatal(err)
	}
	for _, m := range machines {
		info, err := client.Machine(m.ID).Info(ctx)
		if err != nil {
			log.Fatal(err)
		}
		fmt.Println(info.Name, info.State, info.OS, info.Arch)
	}
}
```

It prints your computers, the ones that are switched off too:

```text
studio online macos aarch64
box online linux x86_64
attic offline linux aarch64
```

## Run something there

`client.Machine("box")` names one computer; `client.Machine("")` is the only one online, and refused when there are several.
From here on the token needs `exec`.

```go
box := client.Machine("box")
out, err := box.Run(ctx, "uptime")
if err != nil {
	return err
}
fmt.Println(*out.ExitCode, out.Stdout)

run := box.Stream(ctx, "make test")
for piece, err := range run.Pieces() {
	if err != nil {
		return err
	}
	fmt.Print(piece.Data)
}
result, err := run.Result()
if err == nil && !result.Succeeded() {
	fmt.Println("the tests failed")
}
```

The context is the control: its deadline goes with the call, and cancelling it, or leaving the loop, stops the command. A command
that fails is a result, not an error; `Succeeded` tells.

## Leave work there

A task belongs to the computer: it goes on when your program ends.

```go
started, err := box.Task.Start(ctx, cmdop.TaskStartArgs{Command: new("make release")})
if err != nil {
	return err
}
for {
	now, err := box.Task.Output(ctx, cmdop.TaskOutputArgs{Task: started.Task, WaitSecs: new(uint64(45))})
	if err != nil {
		return err
	}
	if !now.Running {
		fmt.Println(now.Succeeded(), now.Text)
		break
	}
}
```

`WaitSecs` answers as soon as the task ends, 45 seconds at most. An optional argument is a pointer, and `new("…")` makes one.

## When it goes wrong

```go
var lost *cmdop.CarrierError
if e := cmdop.AsError(err); e != nil {
	fmt.Println("refused or failed:", e.Code)
} else if errors.As(err, &lost) {
	fmt.Println("no answer:", lost)
}
```

Decide by `Code`, never by the message. After a `CarrierError`, whether the call ran is then not known, so look before you repeat one that changes something.
An upload that stops is a `*cmdop.UploadError`; its `Transfer` goes on with the same upload.

## Whole programs

Fifteen [examples](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:

- [Which computer has that file?](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md) One search over all of them.
- [Start it, close the laptop, come back](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md) for the result.
- [Build on the strong computer, get a link](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md) to what it made.
- [Free disk space, with a human stop](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/cleanup.md): look, ask the person there, then clean.

[Quickstart](https://docs.cmdop.ai/reference/sdk/quickstart) · [Go reference](https://docs.cmdop.ai/reference/sdk/go) · [Every tool](https://docs.cmdop.ai/reference/tools) ·
[Errors](https://docs.cmdop.ai/reference/sdk/errors-and-cancellation) · [Source and issues](https://github.com/commandoperator/cmdop-sdk)

Beta: names may still change before the first stable version.
License: MIT.
