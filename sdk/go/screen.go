package cmdop

import (
	"encoding/base64"
	"fmt"
	"strings"
)

// DecodedImage is a picture as the bytes of its file.
type DecodedImage struct {
	Bytes         []byte
	MIME          string
	Width, Height uint32
}

// Screenshot is a decoded picture of a screen. The coordinates of every pointer tool are pixels of Image, see Geometry.
type Screenshot struct {
	Image    DecodedImage
	Geometry Geometry
	// AuditID names the audit line and the copy saved on the machine.
	AuditID string
}

var mimes = map[string]string{"png": "image/png", "jpeg": "image/jpeg", "jpg": "image/jpeg", "webp": "image/webp"}

func toScreenshot(out *ScreenCaptureOut) (*Screenshot, error) {
	mime, ok := mimes[strings.ToLower(out.Image.Format)]
	if !ok {
		return nil, fmt.Errorf("cmdop: unknown image format %q", out.Image.Format)
	}
	b, err := base64.StdEncoding.DecodeString(out.Image.Data)
	if err != nil {
		return nil, fmt.Errorf("cmdop: the picture is not base64: %w", err)
	}
	return &Screenshot{Image: DecodedImage{Bytes: b, MIME: mime, Width: out.Image.Width, Height: out.Image.Height}, Geometry: out.Geometry, AuditID: out.AuditID}, nil
}
