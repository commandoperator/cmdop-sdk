# cmdop for Go

Your computers' tools from Go. Use the same tools AI agents call through MCP, with typed arguments and results, your
agent's grant and a record of each call. Standard library only.

```bash
go get github.com/commandoperator/cmdop-sdk/sdk/go
```

Requires Go 1.26+. [Install CMDOP](https://cmdop.ai/download) on a computer, bring it online on your page and create an
agent token on its Developers page. Set `CMDOP_URL` to your page's address (`https://<workspace>.cmdop.dev`) and `CMDOP_TOKEN`
through your environment. The SDK does not install the machine program. Start with the `read` risk class.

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

The program prints the name, state, operating system and architecture of each of your computers, an offline one too.
`Info` also has the kind of computer, its link and its `System`: memory, disks, uptime. What it cannot tell is named in
`Missing`; the internet address `IP` needs `exec` and `network` for the agent and the machine.

`client.Machine("box")` names one computer. `client.Machine("")` is the only one online, and refused when there are several.

## Examples

[Fifteen whole programs](https://github.com/commandoperator/cmdop-sdk/tree/main/examples), each with the output you will see:
[a search on all your computers at once](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/files.md), [a long command you come back to](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/long-command.md),
[a build on the strong computer](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/build-elsewhere.md), [a question to the person there](https://github.com/commandoperator/cmdop-sdk/blob/main/docs/scenarios/ask-person.md) and more.

## Commands and streaming

With `exec` allowed for the agent and the machine:

```go
box := client.Machine("box")
out, err := box.Run(ctx, "uptime")

run := box.Stream(ctx, "make test")
for piece, err := range run.Pieces() {
	if err != nil {
		return err
	}
	fmt.Print(piece.Data)
}
result, err := run.Result()
```

The context is the control: its deadline goes with the call, and cancelling it, or leaving the loop, stops the command on
the computer.

## Files

`box.UploadFile(ctx, "report.pdf", "/srv/report.pdf")` copies a local file of up to 256 MiB in pieces. When it stops, the
error is a `*cmdop.UploadError`, and its `Transfer` goes on with the same upload.

## Arguments, answers, errors

`box.FsRead(ctx, cmdop.FsReadArgs{Path: "notes.md"})` and `box.Fs.Read(...)` call the same tool. An optional argument is
a pointer: `cmdop.ExecRunArgs{Cwd: new("/srv")}`. A required one left out is refused by the server with `bad_args`.

```go
if e := cmdop.AsError(err); e != nil && e.Code == cmdop.ErrorCodeDenied {
	// the agent's grant does not cover this
}
```

`*cmdop.Error` is a refusal with a code. `*cmdop.CarrierError` means that the server could not be reached or its answer not
read; whether the call ran is then not known, so do not simply repeat a call that changes something.

Beta: names may still change before the first stable version.
