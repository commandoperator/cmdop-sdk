// Command files says which of your computers has that file. It searches all that are online at the same time.
//
//	go run ./files <pattern> [folder]
//
// For example:
//
//	go run ./files "*.pdf" Documents
package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"sync"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) != 2 && len(os.Args) != 3 {
		log.Fatal("usage: go run ./files <pattern> [folder]")
	}
	folder := "~"
	if len(os.Args) == 3 {
		folder = os.Args[2]
	}
	if err := run(os.Args[1], folder); err != nil {
		log.Fatal(err)
	}
}

func run(pattern, folder string) error {
	client, err := cmdop.Connect()
	if err != nil {
		return err
	}
	defer client.Close()

	ctx := context.Background()
	machines, err := client.MachinesList(ctx)
	if err != nil {
		return err
	}
	answers := make([]*cmdop.FsSearchOut, len(machines))
	errs := make([]error, len(machines))
	var wg sync.WaitGroup
	for i, m := range machines {
		if m.State != cmdop.PresenceOnline {
			continue
		}
		wg.Go(func() {
			answers[i], errs[i] = client.Machine(m.ID).FsSearch(ctx, cmdop.FsSearchArgs{
				Root: folder, Name: &pattern, MaxDepth: new(uint32(6)), Limit: new(uint32(50)),
			})
		})
	}
	wg.Wait()

	files := 0
	for i, m := range machines {
		if m.State != cmdop.PresenceOnline {
			fmt.Printf("%s: %s\n", m.Name, m.State)
			continue
		}
		if refused := cmdop.AsError(errs[i]); refused != nil {
			fmt.Printf("%s: %s\n", m.Name, refused.Code)
			continue
		}
		if errs[i] != nil {
			return errs[i]
		}
		for _, match := range answers[i].Matches {
			fmt.Printf("%s: %s (%d bytes)\n", m.Name, match.Path, match.Size)
		}
		files += len(answers[i].Matches)
		if answers[i].Truncated {
			fmt.Printf("%s: there may be more, the search stopped early\n", m.Name)
		}
	}
	fmt.Printf("%d found\n", files)
	return nil
}
