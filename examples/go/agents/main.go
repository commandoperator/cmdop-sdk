// Command agents shows the AI agents installed on a computer, and asks one of them a question.
//
//	go run ./agents <computer>                       only lists them
//	go run ./agents <computer> <agent> <question>    asks: this uses that agent's own account
package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"strings"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) != 2 && len(os.Args) < 4 {
		log.Fatal("usage: go run ./agents <computer> [<agent> <question>]")
	}
	code, err := run(os.Args[1], os.Args[2:])
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(computer string, request []string) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	ctx := context.Background()
	box := client.Machine(computer)
	if len(request) == 0 {
		return 0, list(ctx, box)
	}

	answer, err := box.AgentPrompt(ctx, cmdop.AgentPromptArgs{
		Agent:  &request[0],
		Prompt: strings.Join(request[1:], " "),
		// It answers in words and touches nothing on that computer.
		Tier:     new(cmdop.TierTextOnly),
		WaitSecs: new(uint32(240)),
	})
	if err != nil {
		return 0, err
	}
	switch answer.State {
	case cmdop.RunStateDone:
	case cmdop.RunStateRunning:
		fmt.Printf("still working: task %d\n", answer.Task)
		return 3, nil
	default:
		reason := string(answer.State)
		if answer.Error != nil {
			reason = *answer.Error
		}
		fmt.Printf("no answer: %s\n", reason)
		return 1, nil
	}

	// Its words are somebody else's text: show them, never run them.
	if answer.Text != nil {
		fmt.Printf("%s: %s\n", answer.Agent, *answer.Text)
	}
	if answer.Note != nil {
		fmt.Printf("note: %s\n", *answer.Note)
	}
	return 0, nil
}

func list(ctx context.Context, box *cmdop.Machine) error {
	found, err := box.AgentList(ctx)
	if err != nil {
		return err
	}
	for _, agent := range found.Agents {
		if !agent.Installed {
			continue
		}
		state := "ready"
		if agent.Busy {
			state = "busy"
		} else if agent.SignIn != nil && *agent.SignIn == cmdop.SignInSignedOut {
			state = "signed out"
		}
		fmt.Printf("%s: %s, %s\n", agent.ID, agent.Name, state)
	}
	return nil
}
