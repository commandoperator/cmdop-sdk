// Command long-command starts a long command, so that you can close the laptop and come back for the result.
//
//	go run ./long-command start <computer> <command>
//	go run ./long-command follow <computer> <task>
package main

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"slices"
	"strconv"
	"strings"
	"time"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

var errUsage = errors.New(`usage: go run ./long-command start <computer> <command>
       go run ./long-command follow <computer> <task>`)

func main() {
	log.SetFlags(0)
	if len(os.Args) < 4 || os.Args[1] != "start" && os.Args[1] != "follow" {
		log.Fatal(errUsage)
	}
	code, err := run(os.Args[1], os.Args[2], os.Args[3:])
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(action, computer string, rest []string) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	ctx := context.Background()
	box := client.Machine(computer)
	if action == "start" {
		return 0, start(ctx, box, strings.Join(rest, " "))
	}
	task, err := strconv.ParseUint(rest[0], 10, 64)
	if err != nil {
		return 0, errUsage
	}
	return follow(ctx, box, task)
}

func start(ctx context.Context, box *cmdop.Machine, command string) error {
	info, err := box.SysInfo(ctx)
	if err != nil {
		return err
	}
	// The task belongs to that computer now. This program may end, and so may its network.
	started, err := box.TaskStart(ctx, cmdop.TaskStartArgs{Command: &command, Cwd: info.Home})
	if err != nil {
		return err
	}
	fmt.Printf("started: task %d on %s\n", started.Task, box.Name())
	fmt.Printf("come back with: follow %s %d\n", box.Name(), started.Task)
	return nil
}

// follow shows the task's newest line until the task ends, and returns the program's exit code.
func follow(ctx context.Context, box *cmdop.Machine, task uint64) (int, error) {
	shown := ""
	for {
		now, err := box.TaskOutput(ctx, cmdop.TaskOutputArgs{Task: task, Lines: new(uint32(20))})
		if err != nil {
			return 0, err
		}
		if last := lastLine(now.Text); last != shown {
			fmt.Println(last)
			shown = last
		}
		if now.Running {
			time.Sleep(2 * time.Second)
			continue
		}
		if now.ExitCode == nil {
			fmt.Println("--- ended by a signal")
			return 1, nil
		}
		fmt.Printf("--- exit %d\n", *now.ExitCode)
		if *now.ExitCode != 0 {
			return 1, nil
		}
		return 0, nil
	}
}

// lastLine is the last line that is not blank.
func lastLine(text string) string {
	for _, line := range slices.Backward(strings.Split(text, "\n")) {
		if strings.TrimSpace(line) != "" {
			return line
		}
	}
	return ""
}
