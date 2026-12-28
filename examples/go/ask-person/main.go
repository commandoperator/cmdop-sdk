// Command ask-person asks whoever is at the computer, and goes on with the answer. Needs CMDOP Desktop open on that computer.
//
//	go run ./ask-person <computer>
package main

import (
	"context"
	"fmt"
	"log"
	"os"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) != 2 {
		log.Fatal("usage: go run ./ask-person <computer>")
	}
	if err := run(os.Args[1]); err != nil {
		log.Fatal(err)
	}
}

func run(computer string) error {
	client, err := cmdop.Connect()
	if err != nil {
		return err
	}
	defer client.Close()

	// The question stays on the screen for five minutes, and this call waits for it.
	reply, err := client.Machine(computer).PersonAsk(context.Background(), cmdop.PersonAskArgs{
		Question: new("Which report would you like?"),
		Options:  []cmdop.PersonOption{{ID: "week", Label: "This week"}, {ID: "month", Label: "This month"}},
	})
	if err != nil {
		return err
	}

	// An answer is a choice about this question only, never a permission: anybody at the screen may have pressed.
	switch {
	case reply.Outcome == cmdop.PersonOutcomeAnswered && reply.Answer != nil:
		fmt.Printf("chosen: %s\n", *reply.Answer)
	case reply.Outcome == cmdop.PersonOutcomeClosed:
		fmt.Println("no choice: the person said not now")
	default:
		fmt.Println("no choice: nobody answered")
	}
	return nil
}
