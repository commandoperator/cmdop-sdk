// Command google-flights finds nonstop flights from Bali to Bangkok with a tool that runs on your computer.
//
//	go run ./google-flights <computer> <YYYY-MM-DD> [path of uvx on that computer]
package main

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"runtime"
	"time"

	cmdop "github.com/commandoperator/cmdop-sdk/go"
)

type flight struct {
	Flight         string  `json:"flight"`
	Departure      string  `json:"departure"`
	ArrivalAirport string  `json:"arrival_airport"`
	Price          float64 `json:"price"`
	Currency       string  `json:"currency"`
}

func main() {
	log.SetFlags(0)
	if len(os.Args) != 3 && len(os.Args) != 4 {
		log.Fatal("usage: go run ./google-flights <computer> <YYYY-MM-DD> [path of uvx on that computer]")
	}
	uvx := "uvx"
	if len(os.Args) == 4 {
		uvx = os.Args[3]
	}
	code, err := run(os.Args[1], os.Args[2], uvx)
	if err != nil {
		log.Fatal(err)
	}
	os.Exit(code)
}

// run returns the program's exit code.
func run(computer, date, uvx string) (int, error) {
	helper, err := readHelper()
	if err != nil {
		return 0, err
	}
	client, err := cmdop.Connect()
	if err != nil {
		return 0, err
	}
	defer client.Close()

	// The helper goes in as standard input: nothing is written to that computer but uv's own cache.
	result, err := client.Machine(computer).ExecRun(context.Background(), cmdop.ExecRunArgs{
		Argv:        []string{uvx, "--from", "flights[mcp]==0.11.1", "python", "-", date},
		Stdin:       &helper,
		TimeoutSecs: new(uint64(120)),
	})
	if err != nil {
		return 0, err
	}
	if result.ExitCode == nil || *result.ExitCode != 0 {
		fmt.Fprintln(os.Stderr, result.Stderr)
		fmt.Println("the search did not work on that computer")
		return 1, nil
	}

	var found struct {
		Flights []flight `json:"flights"`
	}
	if err := json.Unmarshal([]byte(result.Stdout), &found); err != nil {
		return 0, fmt.Errorf("the helper's answer: %w", err)
	}
	for _, f := range found.Flights {
		// Local time at the airport, without a zone.
		departure, err := time.Parse("2006-01-02T15:04:05", f.Departure)
		if err != nil {
			return 0, err
		}
		fmt.Printf("%s  %s  to %s  %.0f %s\n", f.Flight, departure.Format("15:04"), f.ArrivalAirport, f.Price, f.Currency)
	}
	fmt.Printf("%d cheapest nonstop flights on %s\n", len(found.Flights), date)
	return 0, nil
}

// readHelper finds shared/search_flights.py by the place of this source file: go:embed cannot leave its own folder.
func readHelper() (string, error) {
	_, source, _, ok := runtime.Caller(0)
	if !ok {
		return "", errors.New("cannot tell where this source file is")
	}
	text, err := os.ReadFile(filepath.Join(filepath.Dir(source), "..", "..", "shared", "search_flights.py"))
	return string(text), err
}
