// Command screen-wall puts all your screens on one page. The pictures stay on this computer, in a new folder.
//
//	go run ./screen-wall [folder]
package main

import (
	"context"
	"fmt"
	"html/template"
	"log"
	"os"
	"path/filepath"
	"strings"
	"sync"

	cmdop "github.com/commandoperator/cmdop-sdk/sdk/go"
)

// tile is one computer on the page: its picture, or the word that says why there is none.
type tile struct {
	Name, Picture, Missing string
}

// A computer's name is somebody's text: html/template escapes it.
var page = template.Must(template.New("page").Parse(`<!doctype html><meta charset=utf-8><title>Screens</title>
<style>body{display:grid;grid-template-columns:repeat(auto-fill,minmax(24rem,1fr))}img{width:100%}</style>
{{range .}}<figure>{{if .Picture}}<img src={{.Picture}}>{{else}}<p>{{.Missing}}</p>{{end}}<figcaption>{{.Name}}</figcaption></figure>
{{end}}`))

func main() {
	log.SetFlags(0)
	folder := "screen-wall"
	if len(os.Args) > 1 {
		folder = filepath.Clean(os.Args[1])
	}
	if _, err := os.Stat(folder); err == nil {
		log.Fatalf("%s is already there; name a new folder", folder)
	}
	if err := run(folder); err != nil {
		log.Fatal(err)
	}
}

func run(folder string) error {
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
	shots := make([]*cmdop.Screenshot, len(machines))
	errs := make([]error, len(machines))
	var wg sync.WaitGroup
	for i, m := range machines {
		if m.State != cmdop.PresenceOnline {
			continue
		}
		wg.Go(func() {
			shots[i], errs[i] = client.Machine(m.ID).Screenshot(ctx)
		})
	}
	wg.Wait()

	if err := os.MkdirAll(folder, 0o700); err != nil {
		return err
	}
	var tiles []tile
	for i, m := range machines {
		refused := cmdop.AsError(errs[i])
		switch {
		case m.State != cmdop.PresenceOnline:
			fmt.Printf("%s: %s\n", m.Name, m.State)
			tiles = append(tiles, tile{Name: m.Name, Missing: string(m.State)})
		case refused != nil: // screen_locked, permission_missing, denied, or unknown_tool: no screen there
			fmt.Printf("%s: %s\n", m.Name, refused.Code)
			tiles = append(tiles, tile{Name: m.Name, Missing: string(refused.Code)})
		case errs[i] != nil:
			return errs[i]
		default:
			// A number, not the computer's name: a name is somebody's text and no safe file name.
			picture, image := fmt.Sprintf("%d.png", i+1), shots[i].Image
			if err := os.WriteFile(filepath.Join(folder, picture), image.Bytes, 0o600); err != nil {
				return err
			}
			fmt.Printf("%s: %s, %dx%d\n", m.Name, picture, image.Width, image.Height)
			tiles = append(tiles, tile{Name: m.Name, Picture: picture})
		}
	}

	var html strings.Builder
	if err := page.Execute(&html, tiles); err != nil {
		return err
	}
	index := filepath.Join(folder, "index.html")
	if err := os.WriteFile(index, []byte(html.String()), 0o600); err != nil {
		return err
	}
	fmt.Printf("open %s\n", index)
	return nil
}
