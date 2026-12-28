// Command check-everywhere runs one command on every computer that is online: a small test matrix on your own hardware.
//
//	go run ./check-everywhere <program> [arguments]
//
// For example:
//
//	go run ./check-everywhere git --version
package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"strings"
	"sync"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) < 2 {
		log.Fatal("usage: go run ./check-everywhere <program> [arguments]")
	}
	code, err := run(os.Args[1:])
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(argv []string) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	ctx := context.Background()
	machines, err := client.MachinesList(ctx)
	if err != nil {
		return 0, err
	}
	results := make([]*cmdop.ExecRunOut, len(machines))
	errs := make([]error, len(machines))
	var wg sync.WaitGroup
	for i, m := range machines {
		if m.State != cmdop.PresenceOnline {
			continue
		}
		wg.Go(func() {
			// Argv runs the program itself: no shell, so nothing in the arguments is interpreted.
			results[i], errs[i] = client.Machine(m.ID).ExecRun(ctx, cmdop.ExecRunArgs{Argv: argv, TimeoutSecs: new(uint64(60))})
		})
	}
	wg.Wait()

	var passed, failed, notRun int
	for i, m := range machines {
		var word, said string
		result, refused := results[i], cmdop.AsError(errs[i])
		switch {
		case m.State != cmdop.PresenceOnline:
			word, said = "not run", string(m.State)
			notRun++
		case refused != nil:
			word, said = "not run", string(refused.Code)
			notRun++
		case errs[i] != nil:
			return 0, errs[i]
		case result.ExitCode != nil && *result.ExitCode == 0:
			word = "ok"
			said, _, _ = strings.Cut(strings.TrimSpace(result.Stdout), "\n")
			passed++
		default:
			word = "FAILED"
			lines := strings.Split(strings.TrimSpace(result.Stderr), "\n")
			said = lines[len(lines)-1]
			failed++
		}
		fmt.Printf("%s  %s (%s %s): %s\n", word, m.Name, m.OS, m.Arch, said)
	}
	fmt.Printf("%d passed, %d failed, %d not run\n", passed, failed, notRun)
	if passed == 0 || failed > 0 {
		return 1, nil
	}
	return 0, nil
}
