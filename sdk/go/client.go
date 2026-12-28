// Package cmdop runs the tools of your computers from a program: the same tools AI agents call through MCP, with typed
// arguments and results, under the access you gave the token, and with a record of each call.
//
//	client, err := cmdop.Connect() // CMDOP_URL and CMDOP_TOKEN
//	if err != nil {
//		log.Fatal(err)
//	}
//	defer client.Close()
//	out, err := client.Machine("box").Run(ctx, "uptime")
//
// A context's deadline goes with the call, and cancelling the context stops the command on the machine.
package cmdop

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"os"
	"regexp"
	"strings"
	"time"
)

type config struct {
	token, url, contour string
	client              *http.Client
	carrier             Carrier
}

// Option changes how [Connect] connects.
type Option func(*config)

// WithToken gives the agent's token instead of CMDOP_TOKEN.
func WithToken(token string) Option { return func(c *config) { c.token = token } }

// WithURL gives your page's address (https://<workspace>.cmdop.dev) instead of CMDOP_URL.
func WithURL(url string) Option { return func(c *config) { c.url = url } }

// WithContour gives only the <workspace> of https://<workspace>.cmdop.dev.
func WithContour(address string) Option { return func(c *config) { c.contour = address } }

// WithHTTPClient sets the HTTP client. A Timeout on it also ends long streams; prefer a context's deadline.
func WithHTTPClient(client *http.Client) Option { return func(c *config) { c.client = client } }

// WithCarrier uses a carrier of your own: a [MemoryCarrier] in a test. Address and token are then not needed.
func WithCarrier(carrier Carrier) Option { return func(c *config) { c.carrier = carrier } }

// Client is your machines, and the tools the server answers itself as methods. It may be used by many goroutines at once.
type Client struct{ carrier Carrier }

var contourName = regexp.MustCompile(`^[a-z0-9-]+$`)

// Connect makes a client: the address from CMDOP_URL and the token from CMDOP_TOKEN, unless given. It sends nothing yet.
func Connect(opts ...Option) (*Client, error) {
	var c config
	for _, o := range opts {
		o(&c)
	}
	if c.carrier != nil {
		return &Client{carrier: c.carrier}, nil
	}
	if c.token == "" {
		c.token = os.Getenv("CMDOP_TOKEN")
	}
	if c.token == "" {
		return nil, errors.New("cmdop: no token; set CMDOP_TOKEN or use WithToken")
	}
	switch {
	case c.url != "" && c.contour != "":
		return nil, errors.New("cmdop: give WithURL or WithContour, not both")
	case c.contour != "":
		if !contourName.MatchString(c.contour) {
			return nil, fmt.Errorf("cmdop: %q is not a contour address", c.contour)
		}
		c.url = "https://" + c.contour + ".cmdop.dev"
	case c.url == "":
		c.url = os.Getenv("CMDOP_URL")
	}
	if !strings.HasPrefix(c.url, "https://") && !strings.HasPrefix(c.url, "http://") {
		return nil, errors.New("cmdop: no address; set CMDOP_URL (your page's address, https://<workspace>.cmdop.dev) or use WithURL")
	}
	return &Client{carrier: NewHTTPCarrier(c.url, c.token, c.client)}, nil
}

// Carrier is the name of the channel in use.
func (c *Client) Carrier() string { return c.carrier.Name() }

// Close lets go of the client's connections.
func (c *Client) Close() error { return c.carrier.Close() }

// Machines lists your machines. MachinesList gives the same rows as a call of the tool of that name; most programs want
// this one.
func (c *Client) Machines(ctx context.Context) ([]MachineRow, error) {
	a, err := c.carrier.Machines(ctx)
	if err != nil {
		return nil, stopped(ctx, err)
	}
	return value(decode[[]MachineRow](a))
}

// Machine is one of your computers: every tool as a method (box.FsRead), the same under its group (box.Fs.Read), and the
// short forms Run, Stream, Screenshot and Info.
type Machine struct {
	groups
	client *Client
	name   string
}

// ask asks the server about this machine; without a name about the one that is online.
func ask[T any](ctx context.Context, m *Machine, tool string) (*T, error) {
	args := map[string]string{}
	if m.name != "" {
		args["machine"] = m.name
	}
	return callAs[T](ctx, m.client, tool, "", args)
}

// Machine gives a machine by its id or unique name. An empty name is the one machine that is online; the server decides.
func (c *Client) Machine(name string) *Machine {
	m := &Machine{client: c, name: name}
	m.groups = groupsOf(m)
	return m
}

// Name is the name or id the machine was asked for by.
func (m *Machine) Name() string { return m.name }

// CallOptions go with a call made by a tool's name.
type CallOptions struct {
	// Machine is an id or a unique name; empty when one machine is online.
	Machine string
}

// Call runs any tool by its name: for a tool newer than this package. The result is JSON.
func (c *Client) Call(ctx context.Context, tool string, args any, opts ...CallOptions) (json.RawMessage, error) {
	return value(callAs[json.RawMessage](ctx, c, tool, optional(opts).Machine, args))
}

// Stream runs any tool by its name as a streamed call. Only exec_run sends pieces.
func (c *Client) Stream(ctx context.Context, tool string, args any, opts ...CallOptions) *Run[json.RawMessage] {
	return streamAs[json.RawMessage](ctx, c, tool, optional(opts).Machine, args)
}

// optional is the one value of a variadic parameter, or its zero.
func optional[T any](v []T) T {
	if len(v) > 0 {
		return v[0]
	}
	var zero T
	return zero
}

// value turns a pointer result into a value one.
func value[T any](v *T, err error) (T, error) {
	if v == nil {
		var zero T
		return zero, err
	}
	return *v, err
}

func request(ctx context.Context, tool, machine string, args any) (CallRequest, error) {
	req := CallRequest{Tool: tool}
	if machine != "" {
		req.Machine = &machine
	}
	if args == nil {
		args = struct{}{}
	}
	b, err := json.Marshal(args)
	if err != nil {
		return req, badArgs("the arguments of %s cannot be written as JSON: %v", tool, err)
	}
	req.Args = b
	if end, ok := ctx.Deadline(); ok {
		ms := uint64(max(0, time.Until(end).Milliseconds()))
		req.DeadlineMs = &ms
	}
	return req, nil
}

// decode reads an answer as T, or gives its refusal.
func decode[T any](a Answer) (*T, error) {
	switch {
	case a.Error != nil:
		e := &Error{Code: a.Error.Code, Message: a.Error.Message}
		if a.diagnostic != nil {
			d := *a.diagnostic
			d.Reason = "contract_error"
			e.Diagnostic = &d
		}
		_ = json.Unmarshal(a.Error.Details, &e.Details)
		return nil, e
	case a.OK != nil:
		out := new(T)
		if err := json.Unmarshal(a.OK, out); err != nil {
			return nil, fmt.Errorf("cmdop: the result is not what this version of the package expects: %w", err)
		}
		return out, nil
	default:
		return nil, &Error{Code: errNotSealed, Message: "a sealed answer reached a call that was not sealed"}
	}
}

func callAs[T any](ctx context.Context, c *Client, tool, machine string, args any) (*T, error) {
	req, err := request(ctx, tool, machine, args)
	if err != nil {
		return nil, err
	}
	for {
		a, err := c.carrier.Call(ctx, req)
		if err != nil {
			return nil, stopped(ctx, err)
		}
		ask := stillAsked(tool, a)
		if ask == "" {
			return decode[T](a)
		}
		if req, err = request(ctx, tool, machine, PersonAskArgs{Ask: &ask}); err != nil {
			return nil, err
		}
	}
}

// stillAsked is the id to wait on with, while a person_ask is on the screen: a question is one call until its end. The
// first request's deadline holds for the whole question, on the server too.
func stillAsked(tool string, a Answer) string {
	var out PersonAskOut
	if tool != "person_ask" || a.OK == nil || json.Unmarshal(a.OK, &out) != nil || out.Outcome != PersonOutcomeWaiting || out.Ask == nil {
		return ""
	}
	return *out.Ask
}
