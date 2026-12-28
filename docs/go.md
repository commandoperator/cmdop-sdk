# Go SDK

`cmdop` for Go 1.26 and later: your machines' tools as typed methods, with the standard library only.

**In short:** `go get github.com/commandoperator/cmdop-sdk/sdk/go`, then `client.Machine("box").Run(ctx, "uptime")`.
`CMDOP_TOKEN` and `CMDOP_URL` come from the environment.

**Beta.** Every call here works, but names may still change before the first stable version. Go has a version of its own,
separate from TypeScript and Python. Your computers need CMDOP 0.1.66 or newer.

## Install

```bash
go get github.com/commandoperator/cmdop-sdk/sdk/go
```

## First program

It needs the `read` risk class. In a new folder, save this as `main.go`:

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

```bash
go mod init hello && go get github.com/commandoperator/cmdop-sdk/sdk/go && go run .
```

It prints the name, state, OS and architecture of each of your computers, an offline one too, for example:

```text
studio online macos aarch64
home-server offline linux x86_64
```

## Connect

| Option | Default | Meaning |
|---|---|---|
| `WithToken` | `CMDOP_TOKEN` | the agent token; the program can do what the agent's grant allows |
| `WithURL` | `CMDOP_URL` | your page's address, `https://<workspace>.cmdop.dev` |
| `WithContour` | — | the address alone (`abcd1234`) in place of `WithURL` |

`client.Machine("box")` takes a name or an id. `client.Machine("")` is the one machine online, and an error when there are several.

## Run a command

These need the `exec` risk class.

```go
box := client.Machine("box")
out, err := box.Run(ctx, "uptime")
if err != nil {
	return err
}
fmt.Print(out.Stdout)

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

A command that ran and failed is a result, not an error: `Succeeded()` is true only when it ended by itself with exit code 0.

Leaving the loop early, or cancelling the context, stops the command; `Result` then returns the code `cancelled`.

## Any tool

Each tool on the [tools reference](https://docs.cmdop.ai/reference/tools) is a method with the same arguments, also under its group: `box.FsRead` and
`box.Fs.Read` are the same call. An optional argument is a pointer.

```go
text, err := box.FsRead(ctx, cmdop.FsReadArgs{Path: "/tmp/notes.txt"})
task, err := box.Task.Start(ctx, cmdop.TaskStartArgs{Command: new("npm run dev"), Cwd: new("/srv/app")})
raw, err := client.Call(ctx, "sys_info", map[string]any{}, cmdop.CallOptions{Machine: "box"})
```

`box.Info(ctx)` gives [everything about one computer](machines-and-tools.md#everything-about-one-computer) in one call.
`client.Call` reaches any tool by name and returns its result as JSON. `box.Screenshot(ctx)` returns the picture decoded:
`Image.Bytes`, `Image.MIME` and `Geometry`. `client.Machines` lists your computers, and
`client.MachinesList` gives the same rows as a tool. `TasksList`, `HistorySearch` and `DocsRead` are about the whole workspace, so they stand on the client too.

## Upload a file

```go
done, err := box.UploadFile(ctx, "report.pdf", "/srv/report.pdf")
var stopped *cmdop.UploadError
if errors.As(err, &stopped) {
	done, err = box.UploadFile(ctx, "report.pdf", "/srv/report.pdf", cmdop.UploadOptions{Transfer: stopped.Transfer})
}
```

Up to 256 MiB, to a path that does not exist yet. With its `Transfer`, an upload that stopped goes on where it was:
[how uploads recover](files-and-screen.md#recover-after-a-disconnect-or-cancellation).

## Deadlines and errors

The context's deadline goes with the call.

```go
ctx, cancel := context.WithTimeout(ctx, 30*time.Second)
defer cancel()
_, err := box.Run(ctx, "long-job")
if refused := cmdop.AsError(err); refused != nil && refused.Code == cmdop.ErrorCodeTimedOut {
	fmt.Println("no answer within 30 seconds")
}
```

`*cmdop.Error` is a refusal with one of the [error codes](https://docs.cmdop.ai/reference/errors). `*cmdop.CarrierError` means that no answer came: it is not known
whether the call ran, so do not simply repeat one that changes something.

## Whole programs

[Fifteen examples](https://github.com/commandoperator/cmdop-sdk/tree/8861643f851b5590ab635fc26476b4044ac2afab/examples) are written in Go too, with the output you will see:
[a command watched live](https://github.com/commandoperator/cmdop-sdk/blob/8861643f851b5590ab635fc26476b4044ac2afab/docs/scenarios/command.md), [work you come back to](https://github.com/commandoperator/cmdop-sdk/blob/8861643f851b5590ab635fc26476b4044ac2afab/docs/scenarios/long-command.md),
[a search on all computers at once](https://github.com/commandoperator/cmdop-sdk/blob/8861643f851b5590ab635fc26476b4044ac2afab/docs/scenarios/files.md), [a build on the strong computer](https://github.com/commandoperator/cmdop-sdk/blob/8861643f851b5590ab635fc26476b4044ac2afab/docs/scenarios/build-elsewhere.md) and more.
[Set them up once](examples/run.md).

## Related

[SDK](README.md) · [Rust SDK](rust.md) · [Errors and cancellation](errors-and-cancellation.md)
