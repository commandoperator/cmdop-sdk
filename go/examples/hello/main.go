package main

import (
	"context"
	"fmt"
	"log"

	cmdop "github.com/commandoperator/cmdop-sdk/go"
)

func main() {
	client, err := cmdop.Connect()
	if err != nil {
		log.Fatal(err)
	}
	defer client.Close()

	info, err := client.Machine("").Sys.Info(context.Background())
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(info.OS, info.Arch, info.CPUs)
}
