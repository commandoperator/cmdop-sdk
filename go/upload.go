package cmdop

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"os"
	"path"
	"regexp"
	"time"
)

const (
	// What is held in memory at once; a machine that takes less wins.
	uploadBlock = 1 << 20
	uploadMax   = 256 << 20
)

// UploadProgress is what is known of an upload: never the file's bytes.
type UploadProgress struct {
	// Transfer names the upload. Keep it: with it another process can go on.
	Transfer, Path, SHA256 string
	Size, Offset           uint64
	// State is "prepared" before anything is sent, then the machine's own word.
	State UploadState
}

// UploadOptions change how [Machine.UploadFile] works.
type UploadOptions struct {
	// Transfer goes on with an upload that stopped: 32 lowercase hexadecimal characters, with the same token, machine,
	// source and destination. Empty makes a new one.
	Transfer string
	// Mkdirs makes the folders the destination needs.
	Mkdirs bool
	// OnProgress is told each step, the first before anything is sent.
	OnProgress func(UploadProgress)
	// CallTimeout is how long one step may take; 30 seconds by default.
	CallTimeout time.Duration
}

// UploadError says that an upload stopped. Last is what was seen, no proof that a step without an answer did nothing.
type UploadError struct {
	Message  string
	Transfer string
	Last     *UploadProgress

	cause error
}

func (e *UploadError) Error() string {
	if e.cause != nil {
		return "upload " + e.Transfer + ": " + e.Message + ": " + e.cause.Error()
	}
	return "upload " + e.Transfer + ": " + e.Message
}

// Unwrap gives the refusal or failure that stopped the upload.
func (e *UploadError) Unwrap() error { return e.cause }

var (
	transferID    = regexp.MustCompile(`^[0-9a-f]{32}$`)
	windowsPath   = regexp.MustCompile(`^(?:[A-Za-z]:[\\/]|\\\\)`)
	errFileMoved  = errors.New("the source file changed; keep the original before going on")
	uploadUnknown = map[ErrorCode]bool{ErrorCodeTimedOut: true, ErrorCodeCancelled: true, ErrorCodeFailed: true, ErrorCodeOffline: true}
)

type upload struct {
	m     *Machine
	o     UploadOptions
	file  *os.File
	first os.FileInfo
	last  *UploadProgress
	size  uint64
	sum   string
	bound string
}

// UploadFile copies a local file of up to 256 MiB to a new file on the machine, at most 1 MiB at a time. The destination is
// an absolute path that does not exist yet. The file is read twice and never held whole.
//
// A step whose answer is lost is looked up, never sent again. When the upload stops, err is an [*UploadError] whose Transfer
// goes on with it.
func (m *Machine) UploadFile(ctx context.Context, source, destination string, opts ...UploadOptions) (*FsUploadCommitOut, error) {
	u := &upload{m: m, o: optional(opts)}
	if u.o.Transfer == "" {
		id := make([]byte, 16)
		_, _ = rand.Read(id)
		u.o.Transfer = hex.EncodeToString(id)
	}
	if !transferID.MatchString(u.o.Transfer) {
		return nil, badArgs("transfer must be 32 lowercase hexadecimal characters")
	}
	if !absolute(destination) {
		return nil, badArgs("the destination must be an absolute path on the machine")
	}
	if u.o.CallTimeout <= 0 {
		u.o.CallTimeout = 30 * time.Second
	}
	out, err := u.run(ctx, source, destination)
	var stop *UploadError
	if err != nil && !errors.As(err, &stop) {
		err = u.fail("stopped here; keep the transfer id and look at the cause", stopped(ctx, err))
	}
	return out, err
}

func absolute(p string) bool { return path.IsAbs(p) || windowsPath.MatchString(p) }

func (u *upload) fail(message string, cause error) error {
	return &UploadError{Message: message, Transfer: u.o.Transfer, Last: u.last, cause: cause}
}

func (u *upload) saw(p UploadProgress) {
	u.last = &p
	if u.o.OnProgress != nil {
		u.o.OnProgress(p)
	}
}

func (u *upload) unchanged() error {
	now, err := u.file.Stat()
	if err != nil {
		return err
	}
	if now.Size() != u.first.Size() || !now.ModTime().Equal(u.first.ModTime()) || !os.SameFile(now, u.first) {
		return errFileMoved
	}
	return nil
}

func (u *upload) run(ctx context.Context, source, destination string) (*FsUploadCommitOut, error) {
	var err error
	if u.first, err = os.Stat(source); err != nil {
		return nil, err
	}
	// Asked before it is opened: opening a pipe would wait for its writer.
	if !u.first.Mode().IsRegular() {
		return nil, u.fail("the source must be a regular file", nil)
	}
	if u.first.Size() > uploadMax {
		return nil, u.fail("the source is larger than 256 MiB", nil)
	}
	if u.file, err = os.Open(source); err != nil {
		return nil, err
	}
	defer u.file.Close()
	u.size = uint64(u.first.Size())
	whole := sha256.New()
	buf := make([]byte, uploadBlock)
	for at := int64(0); at < int64(u.size); {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		n := min(int64(len(buf)), int64(u.size)-at)
		if _, err := u.file.ReadAt(buf[:n], at); err != nil {
			return nil, errFileMoved
		}
		whole.Write(buf[:n])
		at += n
	}
	if err := u.unchanged(); err != nil {
		return nil, err
	}
	u.sum = hex.EncodeToString(whole.Sum(nil))
	id := u.o.Transfer
	u.saw(UploadProgress{Transfer: id, Path: destination, Size: u.size, SHA256: u.sum, State: "prepared"})

	out, err := u.step(ctx, "begin", 0, func(ctx context.Context) (*FsUploadStatusOut, error) {
		a := FsUploadBeginArgs{Transfer: id, Path: destination, Size: u.size, SHA256: u.sum, Mkdirs: &u.o.Mkdirs}
		return as[FsUploadStatusOut](u.m.FsUploadBegin(ctx, a))
	})
	for err == nil && out.State != UploadStateCommitted && out.Offset < u.size {
		if err := u.unchanged(); err != nil {
			return nil, err
		}
		at := out.Offset
		n := min(uploadBlock, out.ChunkMaxBytes, u.size-at)
		if got, err := u.file.ReadAt(buf[:n], int64(at)); uint64(got) != n {
			return nil, errors.Join(errFileMoved, err)
		}
		if err := u.unchanged(); err != nil {
			return nil, err
		}
		sum := sha256.Sum256(buf[:n])
		a := FsUploadChunkArgs{Transfer: id, Offset: at, Data: base64.StdEncoding.EncodeToString(buf[:n]), SHA256: hex.EncodeToString(sum[:])}
		out, err = u.step(ctx, "chunk", at+n, func(ctx context.Context) (*FsUploadStatusOut, error) {
			return as[FsUploadStatusOut](u.m.FsUploadChunk(ctx, a))
		})
		if err == nil && out.State != UploadStateCommitted && out.Offset != at+n {
			return nil, u.fail("the machine's offset is not the end of the piece that was sent; ask for the status before going on", nil)
		}
	}
	if err == nil && out.State != UploadStateCommitted {
		if err := u.unchanged(); err != nil {
			return nil, err
		}
		out, err = u.step(ctx, "commit", u.size, func(ctx context.Context) (*FsUploadStatusOut, error) {
			return as[FsUploadStatusOut](u.m.FsUploadCommit(ctx, FsUploadCommitArgs{Transfer: id}))
		})
	}
	if err != nil {
		return nil, err
	}
	if out.State != UploadStateCommitted {
		return nil, u.fail("the commit was not confirmed; ask for the status before going on", nil)
	}
	return as[FsUploadCommitOut](out, nil)
}

// as reads one upload answer as another: the generated types have the same fields.
func as[T, F FsUploadBeginOut | FsUploadChunkOut | FsUploadCommitOut | FsUploadStatusOut](v *F, err error) (*T, error) {
	if err != nil {
		return nil, err
	}
	out := T(*v)
	return &out, nil
}

// step sends one step once. When its answer does not come, the status says what happened.
func (u *upload) step(ctx context.Context, name string, end uint64, send func(context.Context) (*FsUploadStatusOut, error)) (*FsUploadStatusOut, error) {
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	once := func() (*FsUploadStatusOut, error) {
		ctx, stop := context.WithTimeout(ctx, u.o.CallTimeout)
		defer stop()
		return send(ctx)
	}
	out, err := once()
	if err == nil {
		return u.accept(out)
	}
	refused := AsError(err)
	if refused != nil {
		id, named := refused.Details["transfer"]
		if named && id != u.o.Transfer {
			return nil, u.fail("the machine's refusal names another transfer", err)
		}
		unknown := refused.Details["upload_outcome"] == "unknown"
		if unknown && (!named || refused.Details["action"] != "status") {
			return nil, u.fail("the machine's refusal does not say how to go on", err)
		}
		// A plain refusal cannot turn out to be the success of an earlier transfer with the same id.
		if !unknown && !uploadUnknown[refused.Code] {
			return nil, u.fail("refused; look at the cause before going on", err)
		}
	}
	// A caller who stopped still needs to know what the step did.
	look, stop := context.WithTimeout(context.WithoutCancel(ctx), u.o.CallTimeout)
	defer stop()
	seen, lookErr := u.m.FsUploadStatus(look, FsUploadStatusArgs{Transfer: u.o.Transfer})
	if lookErr != nil {
		return nil, u.fail("what the step did is not known; ask for the status with this transfer id", errors.Join(err, lookErr))
	}
	if out, err := u.accept(seen); err != nil {
		return nil, err
	} else if name != "begin" && out.State == UploadStateCommitted {
		return out, nil
	}
	if ctx.Err() != nil {
		return nil, stopped(ctx, ctx.Err())
	}
	switch {
	case name == "begin":
		// The status does not say how the destination was understood. Begin may be repeated once the transfer is known to be there.
		out, again := once()
		if again != nil {
			return nil, u.fail("the destination is not confirmed; keep this transfer id", again)
		}
		return u.accept(out)
	case name == "chunk" && seen.Offset == end:
		return seen, nil
	default:
		return nil, u.fail("the step is not confirmed; go on with this transfer id after asking for the status", err)
	}
}

// accept holds an answer against the source: the same transfer, file and destination, and limits that make sense.
func (u *upload) accept(out *FsUploadStatusOut) (*FsUploadStatusOut, error) {
	switch {
	case out.Transfer != u.o.Transfer || out.Size != u.size || out.SHA256 != u.sum:
		return nil, u.fail("the machine answers for another file", nil)
	case !absolute(out.Path) || u.bound != "" && out.Path != u.bound:
		return nil, u.fail("the machine's destination changed", nil)
	case out.Offset > u.size || out.ChunkMaxBytes == 0:
		return nil, u.fail("the machine answers with impossible limits", nil)
	}
	r := out.Receipt
	switch out.State {
	case UploadStateCommitted:
		if r == nil || r.Path != out.Path || r.Size != u.size || r.SHA256 != u.sum || !r.Created || out.Offset != u.size {
			return nil, u.fail("the machine's receipt does not match the source", nil)
		}
	case UploadStateUploading, UploadStateAborted, UploadStateExpired:
		if r != nil {
			return nil, u.fail("the machine sent a receipt for an upload that is not finished", nil)
		}
	default:
		return nil, u.fail(fmt.Sprintf("the machine says %q, which this version does not know", out.State), nil)
	}
	u.bound = out.Path
	u.saw(UploadProgress{Transfer: out.Transfer, Path: out.Path, Size: u.size, SHA256: u.sum, Offset: out.Offset, State: out.State})
	if out.State == UploadStateAborted || out.State == UploadStateExpired {
		return nil, u.fail("the upload is "+string(out.State)+"; begin a new one", nil)
	}
	return out, nil
}
