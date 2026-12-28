// Command send-file puts one file on several computers, each in ~/cmdop-examples.
//
//	go run ./send-file <file> <computer> [<computer> ...]
package main

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) < 3 {
		log.Fatal("usage: go run ./send-file <file> <computer> [<computer> ...]")
	}
	code, err := run(os.Args[1], os.Args[2:])
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(source string, computers []string) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	code := 0
	for _, name := range computers {
		sent, err := send(context.Background(), client.Machine(name), source)
		if err != nil {
			fmt.Printf("%s: not sent\n", name)
			fmt.Fprintf(os.Stderr, "  %v\n", err)
			code = 1
			continue
		}
		fmt.Printf("%s: %s, %d bytes, checksum verified\n", name, sent.Path, sent.Size)
	}
	return code, nil
}

func send(ctx context.Context, box *cmdop.Machine, source string) (*cmdop.FsUploadCommitOut, error) {
	info, err := box.SysInfo(ctx)
	if err != nil {
		return nil, err
	}
	if info.Home == nil {
		return nil, errors.New("that computer names no home folder")
	}
	target := *info.Home + "/cmdop-examples/" + filepath.Base(source)
	// The file is only created: when one is there already, it stays and the upload is refused.
	return box.UploadFile(ctx, source, target, cmdop.UploadOptions{Mkdirs: true})
}
