// Command cleanup frees disk space: it looks first, asks the person at that computer, then cleans.
//
//	go run ./cleanup <computer>            only looks
//	go run ./cleanup <computer> --apply    asks on that computer's screen, then removes old caches
package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"slices"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

// Caches that npm, pnpm and Cargo download again when they need them. Nothing else is ever touched.
var oldCaches = []string{"cache:npm", "cache:pnpm", "cache:cargo"}

const olderThanDays uint32 = 30

func main() {
	log.SetFlags(0)
	apply := slices.Contains(os.Args[1:], "--apply")
	args := slices.DeleteFunc(os.Args[1:], func(arg string) bool { return arg == "--apply" })
	if len(args) != 1 {
		log.Fatal("usage: go run ./cleanup <computer> [--apply]")
	}
	if err := run(args[0], apply); err != nil {
		log.Fatal(err)
	}
}

func run(computer string, apply bool) error {
	client, err := cmdop.Connect()
	if err != nil {
		return err
	}
	defer client.Close()

	ctx := context.Background()
	box := client.Machine(computer)
	usage, err := box.DiskUsage(ctx, cmdop.DiskUsageArgs{Targets: oldCaches, OlderThanDays: new(olderThanDays)})
	if err != nil {
		return err
	}
	for _, target := range usage.Targets {
		fmt.Printf("%s: %s of %s not used for 30 days\n", target.Label, mb(target.CleanableBytes), mb(target.Bytes))
	}
	if !apply {
		fmt.Println("nothing removed; add --apply to ask and clean")
		return nil
	}

	// You gave the permission with --apply and the token's access. The person can only stop it.
	reply, err := box.PersonAsk(ctx, cmdop.PersonAskArgs{
		Question: new(fmt.Sprintf("Remove %s of old caches?", mb(usage.CleanableBytes))),
		Options:  []cmdop.PersonOption{{ID: "clean", Label: "Remove them"}, {ID: "keep", Label: "Keep them"}},
	})
	if err != nil {
		return err
	}
	if reply.Outcome != cmdop.PersonOutcomeAnswered || reply.Answer == nil || *reply.Answer != "clean" {
		fmt.Println("nothing removed; nobody agreed on that computer")
		return nil
	}

	done, err := box.DiskClean(ctx, cmdop.DiskCleanArgs{Targets: oldCaches, OlderThanDays: new(olderThanDays), DryRun: new(false)})
	if err != nil {
		return err
	}
	for _, target := range done.Targets {
		if target.Left != nil {
			fmt.Printf("%s: left, %s\n", target.Target, *target.Left)
		}
	}
	fmt.Printf("removed: %s\n", mb(done.FreedBytes))
	return nil
}

func mb(bytes uint64) string { return fmt.Sprintf("%d MB", bytes/1_000_000) }
