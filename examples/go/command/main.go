// Command command runs a command on one of your computers and shows its output live.
//
//	go run ./command <computer> [command]
package main

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"strings"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) < 2 {
		log.Fatal("usage: go run ./command <computer> [command]")
	}
	code, err := run(os.Args[1], cmp.Or(strings.Join(os.Args[2:], " "), "uname -a"))
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(computer, command string) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	// Leaving the loop early, or Ctrl+C, stops the command on that computer too.
	stream := client.Machine(computer).Stream(context.Background(), command)
	for piece, err := range stream.Pieces() {
		if err != nil {
			return 0, err
		}
		out := os.Stdout
		if piece.Stream == cmdop.OutputStreamStderr {
			out = os.Stderr
		}
		fmt.Fprint(out, piece.Data)
	}
	result, err := stream.Result()
	if err != nil {
		return 0, err
	}

	if result.TimedOut {
		return 0, errors.New("--- stopped: it ran too long")
	}
	if result.ExitCode == nil {
		fmt.Printf("--- ended by a signal, %d ms\n", result.DurationMs)
		return 1, nil
	}
	fmt.Printf("--- exit %d, %d ms\n", *result.ExitCode, result.DurationMs)
	if *result.ExitCode != 0 {
		return 1, nil
	}
	return 0, nil
}
