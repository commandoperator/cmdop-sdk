// Command fleet makes one page about all your computers, keeps it on one of them and gives a link to it.
//
//	go run ./fleet <computer that keeps the page>
package main

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"html/template"
	"log"
	"os"
	"slices"
	"strings"
	"sync"
	"time"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

// A computer's name is somebody's text: html/template escapes it before it becomes a page.
var page = template.Must(template.New("page").Parse(`<!doctype html><meta charset=utf-8><title>My computers</title>
<h1>My computers</h1>
<table>
{{range .}}<tr>{{range .}}<td>{{.}}</td>{{end}}</tr>
{{end}}</table>
`))

func main() {
	log.SetFlags(0)
	if len(os.Args) != 2 {
		log.Fatal("usage: go run ./fleet <computer that keeps the page>")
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

	ctx := context.Background()
	machines, err := client.MachinesList(ctx)
	if err != nil {
		return err
	}
	rows := make([][]string, len(machines))
	errs := make([]error, len(machines))
	var wg sync.WaitGroup
	for i, m := range machines {
		wg.Go(func() { rows[i], errs[i] = look(ctx, client, m) })
	}
	wg.Wait()
	if err := errors.Join(errs...); err != nil {
		return err
	}
	for _, row := range rows {
		fmt.Println(strings.Join(row, "  "))
	}

	var html strings.Builder
	if err := page.Execute(&html, rows); err != nil {
		return err
	}
	keeper := client.Machine(computer)
	info, err := keeper.SysInfo(ctx)
	if err != nil {
		return err
	}
	if info.Home == nil {
		return errors.New("that computer names no home folder")
	}
	saved, err := keeper.FsWrite(ctx, cmdop.FsWriteArgs{
		Path:       fmt.Sprintf("%s/cmdop-examples/fleet-%d.html", *info.Home, time.Now().Unix()),
		Data:       html.String(),
		CreateOnly: new(true),
		Mkdirs:     new(true),
	})
	if err != nil {
		return err
	}
	fmt.Printf("saved: %s\n", saved.Path)
	link, err := client.FsShare(ctx, cmdop.FsShareArgs{Machine: computer, Path: saved.Path, Expires: new(cmdop.Lifetime1h)})
	if err != nil {
		return err
	}
	fmt.Printf("open within an hour, signed in to CMDOP: %s\n", link.URL)
	return nil
}

// look gives one computer's row. A computer that is off or refuses has a row too.
func look(ctx context.Context, client *cmdop.Client, m cmdop.MachineRow) ([]string, error) {
	if m.State != cmdop.PresenceOnline {
		return []string{m.Name, string(m.State)}, nil
	}
	info, err := client.Machine(m.ID).SysInfo(ctx)
	if refused := cmdop.AsError(err); refused != nil {
		return []string{m.Name, string(refused.Code)}, nil
	}
	if err != nil {
		return nil, err
	}
	system := info.OS
	if info.OSVersion != nil {
		system = *info.OSVersion
	}
	space := "no disk"
	if len(info.Disks) > 0 {
		disk := slices.MaxFunc(info.Disks, func(a, b cmdop.Disk) int { return cmp.Compare(a.Total, b.Total) })
		space = fmt.Sprintf("%s of %s disk free", gb(disk.Available), gb(disk.Total))
	}
	return []string{
		m.Name,
		system,
		fmt.Sprintf("%d CPUs", info.CPUs),
		fmt.Sprintf("%s of %s memory free", gib(info.MemoryAvailable), gib(info.MemoryTotal)),
		space,
	}, nil
}

func gb(bytes uint64) string  { return fmt.Sprintf("%d GB", bytes/1_000_000_000) }
func gib(bytes uint64) string { return fmt.Sprintf("%d GiB", bytes>>30) }
