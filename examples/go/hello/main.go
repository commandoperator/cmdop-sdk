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
