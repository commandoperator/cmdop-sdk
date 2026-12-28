package cmdop

import (
	"context"
	"iter"
	"sync"
)

// Piece is one piece of a running command's output, with its place in the call.
type Piece struct {
	OutputChunk
	Seq uint64
}

// Run is a call with its output followed: range over Pieces, then read Result.
//
//	run := box.Stream(ctx, "make test")
//	for piece, err := range run.Pieces() {
//		if err != nil {
//			return err
//		}
//		fmt.Print(piece.Data)
//	}
//	out, err := run.Result()
//
// The call starts with the first piece asked for. Leaving the loop early stops the command, and Result then says cancelled.
type Run[T any] struct {
	once  sync.Once
	lines iter.Seq2[StreamLine, error]
	ctx   context.Context
	name  string

	done chan struct{}
	out  *T
	err  error
}

func streamAs[T any](ctx context.Context, c *Client, tool, machine string, args any) *Run[T] {
	r := &Run[T]{ctx: ctx, name: c.carrier.Name(), done: make(chan struct{})}
	req, err := request(ctx, tool, machine, args)
	if err != nil {
		r.lines = func(yield func(StreamLine, error) bool) { yield(StreamLine{}, err) }
	} else {
		r.lines = c.carrier.Stream(ctx, req)
	}
	return r
}

// Pieces gives the output as it comes. A failure is the last thing it yields. It can be ranged over once; a second time it
// yields nothing.
func (r *Run[T]) Pieces() iter.Seq2[Piece, error] {
	return func(yield func(Piece, error) bool) {
		r.once.Do(func() { r.follow(yield) })
	}
}

func (r *Run[T]) follow(yield func(Piece, error) bool) {
	defer close(r.done)
	r.err = &Error{Code: ErrorCodeCancelled, Message: "the call was stopped by its caller"}
	for l, err := range r.lines {
		switch {
		case err != nil:
			r.err = stopped(r.ctx, err)
			yield(Piece{}, r.err)
			return
		case l.isAnswer():
			if r.out, r.err = decode[T](l.Answer); r.err != nil {
				yield(Piece{}, r.err)
			}
			return
		case l.Chunk != nil:
			if !yield(Piece{OutputChunk: *l.Chunk, Seq: l.Seq}, nil) {
				return
			}
		}
		// Any other line is from a newer server and is passed over.
	}
	r.err = stopped(r.ctx, &CarrierError{Carrier: r.name, Message: "the stream ended without an answer"})
	yield(Piece{}, r.err)
}

// Result is the call's result, the same as the call without a stream returns. Without a loop over Pieces before it, it
// passes over the pieces and waits.
func (r *Run[T]) Result() (*T, error) {
	r.once.Do(func() { r.follow(func(Piece, error) bool { return true }) })
	<-r.done
	return r.out, r.err
}

// Succeeded reports whether the command ended by itself with exit code 0. It is false while the command still runs as a
// task, and when a signal, its time limit or its caller ended it.
func (r *ExecRunOut) Succeeded() bool {
	return r.ExitCode != nil && *r.ExitCode == 0 && !r.TimedOut && !r.Cancelled
}

// Succeeded reports whether the task has ended with exit code 0. It is false while the task runs.
func (r *TaskOutputOut) Succeeded() bool {
	return !r.Running && r.ExitCode != nil && *r.ExitCode == 0
}
