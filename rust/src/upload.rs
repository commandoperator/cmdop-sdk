use std::fmt;
use std::fs::{File, Metadata};
use std::future::IntoFuture;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ring::digest::{Context, SHA256, digest};
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::Value;

use crate::carrier::BoxFuture;
use crate::types::{
    FsUploadBeginArgs, FsUploadBeginOut, FsUploadChunkArgs, FsUploadChunkOut, FsUploadCommitArgs,
    FsUploadCommitOut, FsUploadStatusArgs, FsUploadStatusOut, FsWriteOut, UploadState,
};
use crate::{Error, ErrorCode, Machine};

/// What is held in memory at once; a machine that takes less wins.
const BLOCK: u64 = 1 << 20;
const FILE_MAX: u64 = 256 << 20;

/// What is known of an upload: never the file's bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct UploadProgress {
    /// Names the upload. Keep it: with it another process can go on.
    pub transfer: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub offset: u64,
    /// `None` before anything is sent, then the machine's own word.
    pub state: Option<UploadState>,
}

/// An upload that stopped.
#[derive(Debug)]
#[non_exhaustive]
pub struct UploadError {
    pub message: String,
    /// Goes on with the upload: [`Upload::transfer`].
    pub transfer: String,
    /// What was seen last, no proof that a step without an answer did nothing.
    pub last: Option<UploadProgress>,
    /// The refusal or failure that stopped it.
    pub cause: Option<Error>,
}

impl fmt::Display for UploadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "upload {}: {}", self.transfer, self.message)?;
        self.cause.as_ref().map_or(Ok(()), |c| write!(f, ": {c}"))
    }
}

impl std::error::Error for UploadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause.as_ref().map(|e| e as _)
    }
}

type OnProgress = Box<dyn FnMut(&UploadProgress) + Send>;

/// A file on its way to a machine, sent when it is awaited; see [`Machine::upload_file`].
#[must_use = "an upload starts when it is awaited"]
pub struct Upload {
    machine: Machine,
    source: PathBuf,
    destination: String,
    transfer: Option<String>,
    mkdirs: bool,
    on_progress: Option<OnProgress>,
    call_timeout: Duration,
}

impl fmt::Debug for Upload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Upload")
            .field("source", &self.source)
            .field("destination", &self.destination)
            .field("transfer", &self.transfer)
            .finish_non_exhaustive()
    }
}

impl Machine {
    /// Copies a local file of up to 256 MiB to a new file on the machine, at most 1 MiB at a time. The destination is an
    /// absolute path that does not exist yet. The file is read twice and never held whole.
    ///
    /// A step whose answer is lost is looked up, never sent again. When the upload stops, the error is
    /// [`Error::Upload`], and its `transfer` goes on with it.
    pub fn upload_file(
        &self,
        source: impl Into<PathBuf>,
        destination: impl Into<String>,
    ) -> Upload {
        Upload {
            machine: self.clone(),
            source: source.into(),
            destination: destination.into(),
            transfer: None,
            mkdirs: false,
            on_progress: None,
            call_timeout: Duration::from_secs(30),
        }
    }
}

impl Upload {
    /// Goes on with an upload that stopped: 32 lowercase hexadecimal characters, with the same token, machine, source and
    /// destination.
    pub fn transfer(mut self, id: impl Into<String>) -> Self {
        self.transfer = Some(id.into());
        self
    }

    /// Makes the folders the destination needs.
    pub fn mkdirs(mut self, yes: bool) -> Self {
        self.mkdirs = yes;
        self
    }

    /// Is told each step, the first before anything is sent.
    pub fn on_progress(mut self, f: impl FnMut(&UploadProgress) + Send + 'static) -> Self {
        self.on_progress = Some(Box::new(f));
        self
    }

    /// How long one step may take; 30 seconds by default.
    pub fn call_timeout(mut self, d: Duration) -> Self {
        self.call_timeout = d;
        self
    }
}

/// The part that every upload answer shares.
struct Seen {
    transfer: String,
    path: String,
    size: u64,
    sha256: String,
    state: UploadState,
    offset: u64,
    chunk_max: u64,
    receipt: Option<FsWriteOut>,
}

macro_rules! seen {
    ($($t:ty),*) => {$(impl From<$t> for Seen {
        fn from(v: $t) -> Self {
            Self { transfer: v.transfer, path: v.path, size: v.size, sha256: v.sha256, state: v.state, offset: v.offset, chunk_max: v.chunk_max_bytes, receipt: v.receipt }
        }
    })*};
}
seen!(
    FsUploadBeginOut,
    FsUploadChunkOut,
    FsUploadCommitOut,
    FsUploadStatusOut
);

/// The source, read away from the runtime's threads.
#[derive(Clone)]
struct Source {
    file: Arc<File>,
    first: Arc<Metadata>,
}

fn changed() -> io::Error {
    io::Error::other("the source file changed; keep the original before going on")
}

#[cfg(unix)]
fn same_file(a: &Metadata, b: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    (a.dev(), a.ino(), a.ctime(), a.ctime_nsec()) == (b.dev(), b.ino(), b.ctime(), b.ctime_nsec())
}

#[cfg(not(unix))]
fn same_file(_: &Metadata, _: &Metadata) -> bool {
    true
}

impl Source {
    fn open(path: &PathBuf) -> io::Result<Self> {
        // Asked before it is opened: opening a pipe would wait for its writer.
        let first = std::fs::metadata(path)?;
        if !first.is_file() {
            return Err(io::Error::other("the source must be a regular file"));
        }
        if first.len() > FILE_MAX {
            return Err(io::Error::other("the source is larger than 256 MiB"));
        }
        Ok(Self {
            file: Arc::new(File::open(path)?),
            first: Arc::new(first),
        })
    }

    fn unchanged(&self) -> io::Result<()> {
        let now = self.file.metadata()?;
        let same = now.len() == self.first.len()
            && now.modified().ok() == self.first.modified().ok()
            && same_file(&now, &self.first);
        if same { Ok(()) } else { Err(changed()) }
    }

    fn read(&self, at: u64, len: u64) -> io::Result<Vec<u8>> {
        self.unchanged()?;
        let mut buf = vec![0; usize::try_from(len).map_err(io::Error::other)?];
        let mut file = &*self.file;
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(&mut buf).map_err(|_| changed())?;
        self.unchanged()?;
        Ok(buf)
    }

    fn sha256(&self) -> io::Result<String> {
        let (mut whole, size) = (Context::new(&SHA256), self.first.len());
        let mut at = 0;
        while at < size {
            let part = self.read(at, BLOCK.min(size - at))?;
            whole.update(&part);
            at += part.len() as u64;
        }
        self.unchanged()?;
        Ok(hex(whole.finish().as_ref()))
    }
}

fn hex(b: &[u8]) -> String {
    use fmt::Write as _;
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

fn base64(data: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for three in data.chunks(3) {
        let n = three.iter().fold(0_u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            out.push(if i <= three.len() {
                char::from(LETTERS[(n >> (18 - 6 * i) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    tokio::task::spawn_blocking(f)
        .await
        .unwrap_or_else(|e| Err(io::Error::other(e)))
}

fn absolute(p: &str) -> bool {
    let b = p.as_bytes();
    p.starts_with('/')
        || p.starts_with(r"\\")
        || matches!(b, [d, b':', b'/' | b'\\', ..] if d.is_ascii_alphabetic())
}

struct Work {
    machine: Machine,
    transfer: String,
    size: u64,
    sha256: String,
    path: Option<String>,
    last: Option<UploadProgress>,
    on_progress: Option<OnProgress>,
    call_timeout: Duration,
}

#[derive(Clone)]
enum Step {
    Begin(FsUploadBeginArgs),
    Chunk(FsUploadChunkArgs, u64),
    Commit(FsUploadCommitArgs),
}

impl Work {
    fn fail(&self, message: impl Into<String>, cause: Option<Error>) -> Error {
        Error::Upload(Box::new(UploadError {
            message: message.into(),
            transfer: self.transfer.clone(),
            last: self.last.clone(),
            cause,
        }))
    }

    fn local(&self, e: &io::Error) -> Error {
        self.fail(e.to_string(), None)
    }

    fn saw(&mut self, path: String, offset: u64, state: Option<UploadState>) {
        let p = UploadProgress {
            transfer: self.transfer.clone(),
            path,
            size: self.size,
            sha256: self.sha256.clone(),
            offset,
            state,
        };
        if let Some(f) = &mut self.on_progress {
            f(&p);
        }
        self.last = Some(p);
    }

    async fn send(&mut self, step: Step) -> Result<Seen, Error> {
        let (m, d) = (&self.machine, self.call_timeout);
        Ok(match step {
            Step::Begin(a) => m.fs_upload_begin(a).deadline(d).await?.into(),
            Step::Chunk(a, _) => m.fs_upload_chunk(a).deadline(d).await?.into(),
            Step::Commit(a) => m.fs_upload_commit(a).deadline(d).await?.into(),
        })
    }

    /// Sends one step once. When its answer does not come, the status says what happened.
    async fn step(&mut self, step: Step) -> Result<Seen, Error> {
        let again = matches!(step, Step::Begin(_)).then(|| step.clone());
        let end = if let Step::Chunk(_, end) = &step {
            Some(*end)
        } else {
            None
        };
        let e = match self.send(step).await {
            Ok(seen) => return self.accept(seen),
            Err(e) => e,
        };
        if let Error::Refused(r) = &e {
            let fact = |k: &str| r.details.as_ref().and_then(|d| d.get(k));
            let named = fact("transfer");
            if named.is_some_and(|t| t != self.transfer.as_str()) {
                return Err(self.fail("the machine's refusal names another transfer", Some(e)));
            }
            let unknown = fact("upload_outcome").and_then(Value::as_str) == Some("unknown");
            if unknown
                && (named.is_none() || fact("action").and_then(Value::as_str) != Some("status"))
            {
                return Err(self.fail("the machine's refusal does not say how to go on", Some(e)));
            }
            // A plain refusal cannot turn out to be the success of an earlier transfer with the same id.
            if !unknown
                && !matches!(
                    r.code,
                    ErrorCode::TimedOut
                        | ErrorCode::Cancelled
                        | ErrorCode::Failed
                        | ErrorCode::Offline
                )
            {
                return Err(self.fail("refused; look at the cause before going on", Some(e)));
            }
        }
        let status = self
            .machine
            .fs_upload_status(FsUploadStatusArgs::new(self.transfer.as_str()))
            .deadline(self.call_timeout)
            .await;
        let seen = match status {
            Ok(s) => self.accept(s.into())?,
            Err(_) => {
                return Err(self.fail(
                    "what the step did is not known; ask for the status with this transfer id",
                    Some(e),
                ));
            }
        };
        if let Some(begin) = again {
            // The status does not say how the destination was understood. Begin may be repeated once the transfer is known to be there.
            return match self.send(begin).await {
                Ok(s) => self.accept(s),
                Err(e) => Err(self.fail(
                    "the destination is not confirmed; keep this transfer id",
                    Some(e),
                )),
            };
        }
        if seen.state == UploadState::Committed || end == Some(seen.offset) {
            return Ok(seen);
        }
        Err(self.fail(
            "the step is not confirmed; go on with this transfer id after asking for the status",
            Some(e),
        ))
    }

    /// Holds an answer against the source: the same transfer, file and destination, and limits that make sense.
    fn accept(&mut self, s: Seen) -> Result<Seen, Error> {
        if s.transfer != self.transfer || s.size != self.size || s.sha256 != self.sha256 {
            return Err(self.fail("the machine answers for another file", None));
        }
        if !absolute(&s.path) || self.path.as_ref().is_some_and(|p| *p != s.path) {
            return Err(self.fail("the machine's destination changed", None));
        }
        if s.offset > self.size || s.chunk_max == 0 {
            return Err(self.fail("the machine answers with impossible limits", None));
        }
        let done = match &s.state {
            UploadState::Committed => {
                let fits = s.receipt.as_ref().is_some_and(|r| {
                    r.path == s.path && r.size == self.size && r.sha256 == self.sha256 && r.created
                });
                if !fits || s.offset != self.size {
                    return Err(self.fail("the machine's receipt does not match the source", None));
                }
                false
            }
            UploadState::Uploading | UploadState::Aborted | UploadState::Expired => {
                if s.receipt.is_some() {
                    return Err(self.fail(
                        "the machine sent a receipt for an upload that is not finished",
                        None,
                    ));
                }
                s.state != UploadState::Uploading
            }
            other => {
                return Err(self.fail(
                    format!("the machine says {other:?}, which this version does not know"),
                    None,
                ));
            }
        };
        self.path = Some(s.path.clone());
        self.saw(s.path.clone(), s.offset, Some(s.state.clone()));
        if done {
            return Err(self.fail(format!("the upload is {}; begin a new one", s.state), None));
        }
        Ok(s)
    }
}

async fn upload(u: Upload) -> Result<FsWriteOut, Error> {
    let bad = |m: &str| Err(Error::refused(ErrorCode::BadArgs, m));
    let transfer = match u.transfer {
        Some(t)
            if t.len() == 32
                && t.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            t
        }
        Some(_) => return bad("transfer must be 32 lowercase hexadecimal characters"),
        None => {
            let mut id = [0; 16];
            if SystemRandom::new().fill(&mut id).is_err() {
                return bad("this computer gives no random numbers for a transfer id");
            }
            hex(&id)
        }
    };
    if !absolute(&u.destination) {
        return bad("the destination must be an absolute path on the machine");
    }
    let mut w = Work {
        machine: u.machine,
        transfer,
        size: 0,
        sha256: String::new(),
        path: None,
        last: None,
        on_progress: u.on_progress,
        call_timeout: u.call_timeout,
    };
    let opened = blocking(move || {
        let s = Source::open(&u.source)?;
        let sum = s.sha256()?;
        Ok((s, sum))
    });
    let (source, sum) = opened.await.map_err(|e| w.local(&e))?;
    (w.size, w.sha256) = (source.first.len(), sum);
    w.saw(u.destination.clone(), 0, None);

    let begin = FsUploadBeginArgs::new(
        u.destination,
        w.sha256.as_str(),
        w.size,
        w.transfer.as_str(),
    )
    .mkdirs(u.mkdirs);
    let mut seen = w.step(Step::Begin(begin)).await?;
    while seen.state != UploadState::Committed && seen.offset < w.size {
        let (at, from) = (seen.offset, source.clone());
        let len = BLOCK.min(seen.chunk_max).min(w.size - at);
        let read = blocking(move || {
            let part = from.read(at, len)?;
            Ok((base64(&part), hex(digest(&SHA256, &part).as_ref())))
        });
        let (data, sum) = read.await.map_err(|e| w.local(&e))?;
        seen = w
            .step(Step::Chunk(
                FsUploadChunkArgs::new(data, at, sum, w.transfer.as_str()),
                at + len,
            ))
            .await?;
        if seen.state != UploadState::Committed && seen.offset != at + len {
            return Err(w.fail("the machine's offset is not the end of the piece that was sent; ask for the status before going on", None));
        }
    }
    if seen.state != UploadState::Committed {
        source.unchanged().map_err(|e| w.local(&e))?;
        seen = w
            .step(Step::Commit(FsUploadCommitArgs::new(w.transfer.as_str())))
            .await?;
    }
    match (seen.state, seen.receipt) {
        (UploadState::Committed, Some(receipt)) => Ok(receipt),
        _ => Err(w.fail(
            "the commit was not confirmed; ask for the status before going on",
            None,
        )),
    }
}

impl IntoFuture for Upload {
    type Output = Result<FsWriteOut, Error>;
    type IntoFuture = BoxFuture<Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(upload(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_the_standard_one() {
        for (data, want) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("fooba", "Zm9vYmE="),
        ] {
            assert_eq!(base64(data.as_bytes()), want);
        }
        assert_eq!(base64(&[0xfb, 0xff, 0xbf]), "+/+/");
    }

    #[test]
    fn a_destination_is_absolute_on_any_computer() {
        for p in ["/a", r"C:\a", "c:/a", r"\\host\share"] {
            assert!(absolute(p), "{p}");
        }
        for p in ["", "a", "~/a", "C:a", "./a"] {
            assert!(!absolute(p), "{p}");
        }
    }
}
