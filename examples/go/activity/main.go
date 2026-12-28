// Command activity shows what your agents and programs did today: one timeline over all your computers.
//
//	go run ./activity [hours]
package main

import (
	"cmp"
	"context"
	"fmt"
	"log"
	"os"
	"slices"
	"strconv"
	"strings"
	"time"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

type entry struct {
	at   uint64
	text string
}

func main() {
	log.SetFlags(0)
	hours := 24
	if len(os.Args) > 1 {
		var err error
		if hours, err = strconv.Atoi(os.Args[1]); err != nil {
			log.Fatal("usage: go run ./activity [hours]")
		}
	}
	if err := run(hours); err != nil {
		log.Fatal(err)
	}
}

func run(hours int) error {
	client, err := cmdop.Connect()
	if err != nil {
		return err
	}
	defer client.Close()

	ctx := context.Background()
	since := time.Now().Add(-time.Duration(hours) * time.Hour)
	history, err := client.HistorySearch(ctx, cmdop.HistorySearchArgs{
		Since: new(uint64(since.Unix())),
		Kind:  []cmdop.HistoryKind{cmdop.HistoryKindTasks, cmdop.HistoryKindCalls},
		Limit: new(uint32(100)),
	})
	if err != nil {
		return err
	}
	running, err := client.TasksList(ctx)
	if err != nil {
		return err
	}

	var entries []entry
	for _, call := range history.Calls {
		result := "running"
		if call.Refused {
			result = "refused"
		} else if call.Outcome != nil {
			result = *call.Outcome
		}
		entries = append(entries, entry{call.Started, fmt.Sprintf("%s  %s  %s  %s", call.MachineName, call.Author, call.Tool, result)})
	}
	for _, task := range history.Tasks {
		command := cmp.Or(strings.Join(task.Argv, " "), "(hidden)")
		result := string(task.State)
		if task.Code != nil {
			result = fmt.Sprintf("exit %d", *task.Code)
		}
		entries = append(entries, entry{task.Created, fmt.Sprintf("%s  %s  $ %s  %s", task.MachineName, task.Author, command, result)})
	}
	slices.SortFunc(entries, func(a, b entry) int {
		return cmp.Or(cmp.Compare(a.at, b.at), cmp.Compare(a.text, b.text))
	})

	for _, e := range entries {
		fmt.Printf("%s  %s\n", time.Unix(int64(e.at), 0).UTC().Format("15:04"), e.text)
	}
	fmt.Printf("%d entries in %d hours (UTC), %d still running\n", len(entries), hours, len(running.Tasks))
	return nil
}
