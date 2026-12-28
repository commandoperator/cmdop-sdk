package cmdop

import (
	"context"
	"errors"
	"fmt"
)

// Codes that this package gives itself, beside the ones in [ErrorCode]'s list.
const errNotSealed ErrorCode = "not_sealed"

// Error says why a call returned no result. Decide by Code, never by Message.
//
// A call stopped by its context has the code cancelled or timed_out and also matches
// [context.Canceled] or [context.DeadlineExceeded] with errors.Is.
type Error struct {
	Code    ErrorCode
	Message string
	// Details are machine-readable facts that come with some codes. permission_missing carries permission, state,
	// requires_human, machine, human_action and retry: a person must act on that machine before a retry can help.
	Details map[string]any
	// Diagnostic says what was seen of the attempt; nil when nothing was.
	Diagnostic *Diagnostic

	cause error
}

func (e *Error) Error() string { return string(e.Code) + ": " + e.Message }

// Unwrap gives the context's own error for a call the caller stopped.
func (e *Error) Unwrap() error { return e.cause }

// AsError gives the refusal in err, or nil when err is none: a broken channel, for example.
func AsError(err error) *Error {
	var e *Error
	if errors.As(err, &e) {
		return e
	}
	return nil
}

// CarrierError says the door could not be reached or its answer not read. It is no answer: whether the call ran is
// not known.
type CarrierError struct {
	// Carrier is the channel that failed: "http", "memory".
	Carrier    string
	Message    string
	Diagnostic *Diagnostic

	cause error
}

func (e *CarrierError) Error() string { return e.Carrier + ": " + e.Message }

// Unwrap gives what the network or the decoder reported.
func (e *CarrierError) Unwrap() error { return e.cause }

// Diagnostic is what one attempt showed of itself: safe for a report, and no evidence that the call ran or did not.
type Diagnostic struct {
	// Operation is "call", "stream" or "machines".
	Operation string
	// Reason is one word: transport_failed, response_invalid, stream_invalid, stream_incomplete, cancelled, contract_error.
	Reason string
	// RequestID is the server's name for the request, empty when it gave none.
	RequestID string
	// HTTPStatus is 0 when no response came.
	HTTPStatus int
}

// stopped turns a failure of a call whose context has ended into the contract's own word for it.
func stopped(ctx context.Context, err error) error {
	if err == nil || ctx.Err() == nil {
		return err
	}
	var refused *Error
	if errors.As(err, &refused) {
		return err
	}
	e := &Error{Code: ErrorCodeCancelled, Message: "the call was stopped by its caller", cause: ctx.Err()}
	if errors.Is(ctx.Err(), context.DeadlineExceeded) {
		e.Code, e.Message = ErrorCodeTimedOut, "no answer before the context's deadline"
	}
	var broken *CarrierError
	if errors.As(err, &broken) {
		e.Diagnostic = broken.Diagnostic
	}
	return e
}

func badArgs(format string, a ...any) *Error {
	return &Error{Code: ErrorCodeBadArgs, Message: fmt.Sprintf(format, a...)}
}
