package cmdop

import (
	"context"
	"encoding/json"
	"iter"
)

// Carrier moves the contract's requests and answers over one channel and decides nothing itself: codes, deadlines and
// the order of pieces come from the contract. A refusal is an Answer with Error, never a Go error.
type Carrier interface {
	// Name is "http" or "memory".
	Name() string
	// Call makes one call, answered once.
	Call(ctx context.Context, req CallRequest) (Answer, error)
	// Stream makes one call: its pieces as they come, its answer as the last line. Leaving the loop cancels the call.
	Stream(ctx context.Context, req CallRequest) iter.Seq2[StreamLine, error]
	// Machines asks for the caller's machines; OK is a list of MachineRow.
	Machines(ctx context.Context) (Answer, error)
	Close() error
}

// Answer is how a call ended: OK, or Error.
type Answer struct {
	OK json.RawMessage `json:"ok,omitempty"`
	// Running is the id under which a call that was handed over runs on; OK is then not the result.
	Running string     `json:"running,omitempty"`
	Error   *ToolError `json:"error,omitempty"`
	// Sealed is the answer to a sealed call, which this package does not make.
	Sealed string `json:"sealed,omitempty"`

	diagnostic *Diagnostic
}

func (a *Answer) isAnswer() bool { return a.OK != nil || a.Error != nil || a.Sealed != "" }

// StreamLine is one line of a streamed answer: a piece, or the answer. A line with neither is from a newer server.
type StreamLine struct {
	Answer
	Chunk *OutputChunk `json:"chunk,omitempty"`
	Seq   uint64       `json:"seq,omitempty"`
}

// Serve plays the door for a [MemoryCarrier]: it gets each request and yields what the door would.
type Serve func(ctx context.Context, req CallRequest) iter.Seq2[StreamLine, error]

// MemoryCarrier is the contract with no channel, for tests.
type MemoryCarrier struct {
	Serve Serve
	Rows  []MachineRow
}

func (c *MemoryCarrier) Name() string { return "memory" }

func (c *MemoryCarrier) Call(ctx context.Context, req CallRequest) (Answer, error) {
	for l, err := range c.Stream(ctx, req) {
		if err != nil {
			return Answer{}, err
		}
		if l.isAnswer() {
			return l.Answer, nil
		}
	}
	return Answer{}, &CarrierError{Carrier: "memory", Message: "the door gave no answer"}
}

func (c *MemoryCarrier) Stream(ctx context.Context, req CallRequest) iter.Seq2[StreamLine, error] {
	return func(yield func(StreamLine, error) bool) {
		for l, err := range c.Serve(ctx, req) {
			if err != nil {
				yield(StreamLine{}, &CarrierError{Carrier: "memory", Message: "the door broke: " + err.Error(), cause: err})
				return
			}
			if !yield(l, nil) {
				return
			}
		}
	}
}

func (c *MemoryCarrier) Machines(context.Context) (Answer, error) {
	rows := c.Rows
	if rows == nil {
		rows = []MachineRow{}
	}
	b, err := json.Marshal(rows)
	return Answer{OK: b}, err
}

func (c *MemoryCarrier) Close() error { return nil }
