// Command build-elsewhere sends a source file to the strong computer, builds it there and gives a link to the result.
//
//	go run ./build-elsewhere <computer> <file> <build command> <result file>
//
// For example:
//
//	go run ./build-elsewhere studio main.c "cc -O2 -o hello main.c" hello
package main

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"time"

	cmdop "github.com/commandoperator/cmdop-sdk/go"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) != 5 {
		log.Fatal("usage: go run ./build-elsewhere <computer> <file> <build command> <result file>")
	}
	code, err := run(os.Args[1], os.Args[2], os.Args[3], os.Args[4])
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(computer, source, command, result string) (int, error) {
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	ctx := context.Background()
	box := client.Machine(computer)
	info, err := box.SysInfo(ctx)
	if err != nil {
		return 0, err
	}
	if info.Home == nil {
		return 0, errors.New("that computer names no home folder")
	}
	folder := fmt.Sprintf("%s/cmdop-examples/build-%d", *info.Home, time.Now().Unix())
	name := filepath.Base(source)
	if _, err := box.UploadFile(ctx, source, folder+"/"+name, cmdop.UploadOptions{Mkdirs: true}); err != nil {
		return 0, err
	}
	fmt.Printf("sent %s to %s\n", name, folder)

	build := box.Stream(ctx, command, cmdop.ExecRunArgs{Cwd: &folder, TimeoutSecs: new(uint64(600))})
	for piece, err := range build.Pieces() {
		if err != nil {
			return 0, err
		}
		fmt.Print(piece.Data)
	}
	done, err := build.Result()
	if err != nil {
		return 0, err
	}
	if done.ExitCode == nil || *done.ExitCode != 0 {
		fmt.Printf("the build failed; its folder stays: %s\n", folder)
		return 1, nil
	}

	built, err := box.FsStat(ctx, cmdop.FsStatArgs{Path: folder + "/" + result})
	if err != nil {
		return 0, err
	}
	fmt.Printf("built %s: %d bytes in %d ms\n", result, built.Size, done.DurationMs)
	link, err := client.FsShare(ctx, cmdop.FsShareArgs{Machine: computer, Path: built.Path, Expires: new(cmdop.Lifetime1h)})
	if err != nil {
		return 0, err
	}
	fmt.Printf("download within an hour, signed in to CMDOP: %s\n", link.URL)
	return 0, nil
}
