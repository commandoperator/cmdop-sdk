// Command capability runs only what the owner approved: a function of a computer, without access to its commands or files.
//
//	go run ./capability                                lists the approved functions
//	go run ./capability <function> [JSON arguments]    runs one
package main

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"log"
	"os"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) < 2 {
		if err := list(); err != nil {
			log.Fatal(err)
		}
		return
	}
	args := "{}"
	if len(os.Args) > 2 {
		args = os.Args[2]
	}
	if !json.Valid([]byte(args)) {
		log.Fatal("usage: go run ./capability [<function> [JSON arguments]]")
	}
	code, err := run(os.Args[1], json.RawMessage(args))
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

func list() error {
	client, err := cmdop.Connect()
	if err != nil {
		return err
	}
	defer client.Close()

	rows, err := client.CapabilitiesList(context.Background())
	if err != nil {
		return err
	}
	for _, row := range rows {
		fmt.Printf("%s on %s: %s (%s)\n", row.Name, row.Machine, row.Description, row.State)
	}
	return nil
}

// run returns the program's exit code.
func run(name string, args json.RawMessage) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	// It waits up to ten minutes, also when the function takes its time.
	answer, err := client.Capability(context.Background(), name, args)
	if refused := cmdop.AsError(err); refused != nil && refused.Code == cmdop.ErrorCodeCapabilityChanged {
		// The program behind the function is not the one the owner approved. Trying again does not help.
		fmt.Printf("%s has changed; its owner has to approve it again\n", name)
		return 1, nil
	}
	if err != nil {
		return 0, err
	}
	return 0, show(answer)
}

// show prints JSON on one line with its keys in order, and leaves long numbers as they came.
func show(answer json.RawMessage) error {
	var value any
	in := json.NewDecoder(bytes.NewReader(answer))
	in.UseNumber()
	if err := in.Decode(&value); err != nil {
		return err
	}
	out := json.NewEncoder(os.Stdout)
	out.SetEscapeHTML(false)
	return out.Encode(value)
}
