package cmdop

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"strings"
	"time"
)

// A capability that takes minutes is one call with one answer. No proxy keeps a silent request open that long, so the
// server is asked to hand the call over after 45 seconds and is then asked for its result until it ends. Nothing is
// started twice: only the look for a result is repeated.
//
// A capability that its owner declared long runs as a task without a time limit. Past the deadline it goes on, so the
// answer is then the server's {"state": "running", "call": …, "task": …} and no error; CapabilityResult looks again. A
// context that is cancelled still stops it.
const (
	longDeadline = 10 * time.Minute
	longWait     = 45 * time.Second
	longSlack    = 15 * time.Second
	longTries    = 3
)

// Between two looks for a result that were lost on the way. A variable for the tests.
var longPause = time.Second

func (c *Client) form(ctx context.Context, tool, name string, args any, o CallOptions) (json.RawMessage, error) {
	if args == nil {
		args = struct{}{}
	}
	call := map[string]any{"name": name, "args": args}
	if o.Machine != "" {
		call["machine"] = o.Machine
	}
	if _, ok := ctx.Deadline(); !ok {
		var stop context.CancelFunc
		ctx, stop = context.WithTimeout(ctx, longDeadline)
		defer stop()
	}
	a, err := c.longCall(ctx, tool, call)
	if err != nil {
		return nil, stopped(ctx, err)
	}
	return value(decode[json.RawMessage](a))
}

func (c *Client) longCall(ctx context.Context, tool string, args map[string]any) (Answer, error) {
	end, _ := ctx.Deadline()
	wait := func() int64 {
		left := min(longWait, max(0, time.Until(end)))
		return int64((left + time.Second - 1) / time.Second)
	}
	args["wait_secs"] = wait()
	req, err := request(ctx, tool, "", args)
	if err != nil {
		return Answer{}, err
	}
	a, err := c.carrier.Call(ctx, req)
	if err != nil {
		return a, err
	}
	// A server from before the hand-over refuses the argument by this text, before it runs anything.
	if a.Error != nil && a.Error.Code == ErrorCodeBadArgs && strings.Contains(a.Error.Message, "unknown field `wait_secs`") {
		delete(args, "wait_secs")
		if req, err = request(ctx, tool, "", args); err != nil {
			return Answer{}, err
		}
		return c.carrier.Call(ctx, req)
	}
	for lost := 0; a.Running != ""; {
		id, secs := a.Running, wait()
		if secs == 0 && a.isTask() {
			return a, nil
		}
		if secs == 0 {
			return Answer{}, &Error{Code: ErrorCodeTimedOut, Message: "no result before the deadline", cause: context.DeadlineExceeded}
		}
		look, err := request(context.Background(), "capability_result", "", map[string]any{"call": id, "wait_secs": secs})
		if err != nil {
			return Answer{}, err
		}
		ms := uint64((time.Duration(secs)*time.Second + longSlack).Milliseconds())
		look.DeadlineMs = &ms
		next, err := c.carrier.Call(ctx, look)
		if err == nil {
			a, lost = next, 0
			continue
		}
		if errors.Is(ctx.Err(), context.DeadlineExceeded) && a.isTask() {
			return a, nil
		}
		if ctx.Err() != nil {
			c.stopLong(id)
			return Answer{}, err
		}
		if lost++; lost >= longTries {
			return Answer{}, fmt.Errorf("the result was asked for %d times: %w", lost, err)
		}
		select {
		case <-time.After(longPause):
		case <-ctx.Done():
		}
	}
	return a, nil
}

// isTask says whether a run that goes on is a task: its answer names it.
func (a *Answer) isTask() bool {
	var run struct {
		Task *int64 `json:"task"`
	}
	return json.Unmarshal(a.OK, &run) == nil && run.Task != nil
}

// stopLong tells the server that nobody waits any more. Best effort: the call ends at its deadline anyway.
func (c *Client) stopLong(id string) {
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	req, err := request(ctx, "capability_result", "", map[string]any{"call": id, "wait_secs": 0, "stop": true})
	if err == nil {
		_, _ = c.carrier.Call(ctx, req)
	}
}
