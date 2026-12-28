use crate::types::{Geometry, ScreenCaptureOut};
use crate::{Error, ErrorCode};

/// A picture as the bytes of its file.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DecodedImage {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
}

/// A decoded picture of a screen. The coordinates of every pointer tool are pixels of `image`, see `geometry`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Screenshot {
    pub image: DecodedImage,
    pub geometry: Geometry,
    /// Names the audit line and the copy saved on the machine.
    pub audit_id: String,
}

fn bad(message: &str) -> Error {
    Error::refused(ErrorCode::Unrecognized("bad_image".into()), message)
}

impl Screenshot {
    pub(crate) fn read(out: ScreenCaptureOut) -> Result<Self, Error> {
        let mime = match out.image.format.to_ascii_lowercase().as_str() {
            "png" => "image/png",
            "jpeg" | "jpg" => "image/jpeg",
            "webp" => "image/webp",
            _ => return Err(bad("the picture has a format this version does not know")),
        };
        let bytes = base64(&out.image.data).ok_or_else(|| bad("the picture is not base64"))?;
        Ok(Self {
            image: DecodedImage {
                bytes,
                mime,
                width: out.image.width,
                height: out.image.height,
            },
            geometry: out.geometry,
            audit_id: out.audit_id,
        })
    }
}

/// Standard base64 with its padding; one use does not carry a dependency.
fn base64(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let body = text
        .strip_suffix(b"==")
        .or_else(|| text.strip_suffix(b"="))
        .unwrap_or(text);
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut held) = (0_u32, 0_u32);
    for b in body {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(v);
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held & 0xff) as u8);
        }
    }
    (bits & ((1 << held) - 1) == 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_reads_what_it_should_and_nothing_else() {
        for (text, want) in [
            ("", ""),
            ("Zg==", "f"),
            ("Zm8=", "fo"),
            ("Zm9v", "foo"),
            ("Zm9vYmE=", "fooba"),
        ] {
            assert_eq!(base64(text).as_deref(), Some(want.as_bytes()), "{text}");
        }
        assert_eq!(base64("+/+/"), Some(vec![0xfb, 0xff, 0xbf]));
        for text in ["Zg", "Zg=", "Z===", "====", "Zm9v\n", "Z g=", "Zh=="] {
            assert_eq!(base64(text), None, "{text}");
        }
    }
}
