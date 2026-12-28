package cmdop

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"iter"
	"net/http"
	"regexp"
	"strings"
)

// HTTPCarrier speaks to the server's door over HTTP: JSON for one answer, a JSON object a line for a stream.
type HTTPCarrier struct {
	base, token string
	client      *http.Client
}

// NewHTTPCarrier is the carrier [Connect] makes by itself. client may be nil.
func NewHTTPCarrier(url, token string, client *http.Client) *HTTPCarrier {
	if client == nil {
		client = http.DefaultClient
	}
	return &HTTPCarrier{base: strings.TrimRight(url, "/"), token: token, client: client}
}

func (c *HTTPCarrier) Name() string { return "http" }

// Close lets go of idle connections, unless they belong to a client that others share.
func (c *HTTPCarrier) Close() error {
	if c.client != http.DefaultClient {
		c.client.CloseIdleConnections()
	}
	return nil
}

// The answer carries a little more than the envelope it may hold.
const answerMaxBytes = EnvelopeMaxBytes + 1<<20

var requestID = regexp.MustCompile(`^(?:[A-Za-z0-9_-]{22}|local-[1-9][0-9]{0,19})$`)

type attempt struct{ d Diagnostic }

func (a *attempt) fail(reason, message string, cause error) *CarrierError {
	d := a.d
	d.Reason = reason
	return &CarrierError{Carrier: "http", Message: message, Diagnostic: &d, cause: cause}
}

func (a *attempt) answered(v Answer) Answer {
	d := a.d
	d.Reason = "contract_answer"
	v.diagnostic = &d
	return v
}

func (c *HTTPCarrier) send(ctx context.Context, a *attempt, method, path string, body any) (*http.Response, error) {
	var r io.Reader
	if body != nil {
		b, err := json.Marshal(body)
		if err != nil {
			return nil, badArgs("the arguments cannot be written as JSON: %v", err)
		}
		r = bytes.NewReader(b)
	}
	req, err := http.NewRequestWithContext(ctx, method, c.base+path, r)
	if err != nil {
		return nil, a.fail("transport_failed", "the address is not a URL", nil)
	}
	req.Header.Set("Authorization", "Bearer "+c.token)
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-Cmdop", "1")
	req.Header.Set("X-Cmdop-Client", "go/"+Version)
	res, err := c.client.Do(req)
	if err != nil {
		if ctx.Err() != nil {
			return nil, a.fail("cancelled", "the caller stopped the request", err)
		}
		// No answer is no evidence that the request never left.
		return nil, a.fail("transport_failed", "no complete response: "+err.Error(), err)
	}
	if id := res.Header.Get("X-Request-Id"); requestID.MatchString(id) {
		a.d.RequestID = id
	}
	a.d.HTTPStatus = res.StatusCode
	return res, nil
}

// tooLarge names the reason when the connection ended under a call above the contract's limit. A server that refuses a call for
// its size may close while the call is still being sent, and then the answer can be lost. The call is always sent, so a
// server that takes more is not held back.
func (a *attempt) tooLarge(err error, req CallRequest) (Answer, error) {
	var lost *CarrierError
	if !errors.As(err, &lost) || lost.Diagnostic == nil || lost.Diagnostic.Reason != "transport_failed" {
		return Answer{}, err
	}
	b, bad := json.Marshal(req)
	if bad != nil || len(b) <= EnvelopeMaxBytes {
		return Answer{}, err
	}
	message := fmt.Sprintf("the connection ended while a call of %d bytes was sent; one call may hold %d bytes", len(b), EnvelopeMaxBytes)
	return a.answered(Answer{Error: &ToolError{Code: ErrorCodeTooLarge, Message: message}}), nil
}

func (c *HTTPCarrier) read(ctx context.Context, a *attempt, res *http.Response) ([]byte, error) {
	b, err := io.ReadAll(io.LimitReader(res.Body, answerMaxBytes+1))
	if err != nil {
		if ctx.Err() != nil {
			return nil, a.fail("cancelled", "the caller stopped the request", err)
		}
		return nil, a.fail("transport_failed", "the answer broke off", err)
	}
	if len(b) > answerMaxBytes {
		return nil, a.fail("response_invalid", "the answer is larger than an answer may be", nil)
	}
	return b, nil
}

func (c *HTTPCarrier) answer(ctx context.Context, a *attempt, res *http.Response) (Answer, error) {
	b, err := c.read(ctx, a, res)
	if err != nil {
		return Answer{}, err
	}
	var v Answer
	if err := json.Unmarshal(b, &v); err != nil || !v.isAnswer() {
		return Answer{}, a.fail("response_invalid", fmt.Sprintf("status %d without a call answer", res.StatusCode), err)
	}
	return a.answered(v), nil
}

func (c *HTTPCarrier) Call(ctx context.Context, req CallRequest) (Answer, error) {
	a := &attempt{Diagnostic{Operation: "call"}}
	res, err := c.send(ctx, a, http.MethodPost, "/api/v1/call", req)
	if err != nil {
		return a.tooLarge(err, req)
	}
	defer res.Body.Close()
	v, err := c.answer(ctx, a, res)
	if err != nil {
		return a.tooLarge(err, req)
	}
	return v, nil
}

func (c *HTTPCarrier) Stream(ctx context.Context, req CallRequest) iter.Seq2[StreamLine, error] {
	return func(yield func(StreamLine, error) bool) {
		// Leaving the loop ends the request, and that stops the call on the machine.
		ctx, stop := context.WithCancel(ctx)
		defer stop()
		a := &attempt{Diagnostic{Operation: "stream"}}
		res, err := c.send(ctx, a, http.MethodPost, "/api/v1/call/stream", req)
		if err != nil {
			v, err := a.tooLarge(err, req)
			yield(StreamLine{Answer: v}, err)
			return
		}
		defer res.Body.Close()
		if res.StatusCode < 200 || res.StatusCode > 299 {
			v, err := c.answer(ctx, a, res)
			if err != nil {
				v, err = a.tooLarge(err, req)
			}
			yield(StreamLine{Answer: v}, err)
			return
		}
		r := bufio.NewReaderSize(res.Body, PieceMaxBytes)
		for {
			b, err := readLine(r)
			if len(bytes.TrimSpace(b)) > 0 && (err == nil || errors.Is(err, io.EOF)) {
				var l StreamLine
				if bad := json.Unmarshal(b, &l); bad != nil {
					yield(StreamLine{}, a.fail("stream_invalid", "a stream line is not what a line may be", bad))
					return
				}
				last := l.isAnswer()
				if last {
					l.Answer = a.answered(l.Answer)
				}
				if !yield(l, nil) || last {
					return
				}
			}
			switch {
			case err == nil:
			case ctx.Err() != nil:
				yield(StreamLine{}, a.fail("cancelled", "the caller stopped the stream", err))
				return
			case errors.Is(err, errLineTooLong):
				yield(StreamLine{}, a.fail("stream_invalid", err.Error(), nil))
				return
			case errors.Is(err, io.EOF):
				yield(StreamLine{}, a.fail("stream_incomplete", "the stream ended without an answer", nil))
				return
			default:
				yield(StreamLine{}, a.fail("transport_failed", "the stream broke off", err))
				return
			}
		}
	}
}

var errLineTooLong = errors.New("a stream line is larger than an answer may be")

// readLine reads one line of up to an answer's size. bufio.Scanner would stop at 64 KiB.
func readLine(r *bufio.Reader) ([]byte, error) {
	var line []byte
	for {
		part, err := r.ReadSlice('\n')
		if len(line)+len(part) > answerMaxBytes {
			return nil, errLineTooLong
		}
		line = append(line, part...)
		if !errors.Is(err, bufio.ErrBufferFull) {
			return line, err
		}
	}
}

func (c *HTTPCarrier) Machines(ctx context.Context) (Answer, error) {
	a := &attempt{Diagnostic{Operation: "machines"}}
	res, err := c.send(ctx, a, http.MethodGet, "/api/v1/machines", nil)
	if err != nil {
		return Answer{}, err
	}
	defer res.Body.Close()
	b, err := c.read(ctx, a, res)
	if err != nil {
		return Answer{}, err
	}
	var rows []MachineRow
	if res.StatusCode == http.StatusOK && json.Unmarshal(b, &rows) == nil {
		return a.answered(Answer{OK: b}), nil
	}
	var v Answer
	if json.Unmarshal(b, &v) == nil && v.isAnswer() {
		return a.answered(v), nil
	}
	return Answer{}, a.fail("response_invalid", fmt.Sprintf("status %d without a machine list", res.StatusCode), nil)
}
