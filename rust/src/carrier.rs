use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use futures_core::Stream;
use serde_json::Value;

use crate::types::{CallRequest, OutputChunk, ToolError};
use crate::{CarrierError, Diagnostic};

/// A future that can be kept anywhere.
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
/// The lines of a streamed call. Dropping them cancels the call.
pub type Lines = Pin<Box<dyn Stream<Item = Result<StreamLine, CarrierError>> + Send>>;

/// Moves the contract's requests and answers over one channel and decides nothing itself: codes, deadlines and the order of
/// pieces come from the contract. A refusal is an [`Answer`], never a [`CarrierError`].
pub trait Carrier: Send + Sync + 'static {
    /// `http` or `memory`.
    fn name(&self) -> &'static str;
    /// One call, answered once.
    fn call(&self, req: CallRequest) -> BoxFuture<Result<Reply, CarrierError>>;
    /// One call: its pieces as they come, its answer as the last line.
    fn stream(&self, req: CallRequest) -> Lines;
    /// The caller's machines: `ok` is a list of [`MachineRow`](crate::types::MachineRow).
    fn machines(&self) -> BoxFuture<Result<Reply, CarrierError>>;
}

/// How a call ended.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Answer {
    Ok {
        value: Value,
        /// The id under which a call that was handed over runs on; `value` is then not the result.
        running: Option<String>,
    },
    Error(ToolError),
    /// The answer to a sealed call, which this crate does not make.
    Sealed,
}

/// An answer and what was seen of the attempt that brought it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Reply {
    pub answer: Answer,
    pub diagnostic: Option<Diagnostic>,
}

impl From<Answer> for Reply {
    fn from(answer: Answer) -> Self {
        Self {
            answer,
            diagnostic: None,
        }
    }
}

/// One line of a streamed answer.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum StreamLine {
    Piece {
        chunk: OutputChunk,
        seq: u64,
    },
    Answer(Reply),
    /// A line of a kind this version does not know: passed over.
    Unknown,
}

impl Answer {
    /// Reads an answer as the server writes it; `None` when it is not one.
    pub fn read(mut v: Value) -> Option<Self> {
        let o = v.as_object_mut()?;
        if let Some(value) = o.remove("ok") {
            let running = o.get("running").and_then(Value::as_str).map(str::to_owned);
            return Some(Self::Ok { value, running });
        }
        if let Some(e) = o.remove("error") {
            return serde_json::from_value(e).ok().map(Self::Error);
        }
        o.contains_key("sealed").then_some(Self::Sealed)
    }
}

impl StreamLine {
    /// Reads a line as the server writes it; `None` when it is no JSON object or its piece cannot be read.
    pub fn read(mut v: Value) -> Option<Self> {
        let o = v.as_object_mut()?;
        if let Some(chunk) = o.remove("chunk") {
            let seq = o.get("seq").and_then(Value::as_u64).unwrap_or_default();
            return serde_json::from_value(chunk)
                .ok()
                .map(|chunk| Self::Piece { chunk, seq });
        }
        if ["ok", "error", "sealed"].iter().any(|k| o.contains_key(*k)) {
            return Answer::read(v).map(|a| Self::Answer(a.into()));
        }
        Some(Self::Unknown)
    }
}

type Serve = dyn Fn(CallRequest) -> Vec<Value> + Send + Sync;

/// The contract with no channel, for tests. It is given each request and answers with the lines a door would send; a door
/// that ends without an answer has dropped the connection.
#[derive(Clone)]
pub struct MemoryCarrier {
    serve: Arc<Serve>,
    machines: Value,
}

impl MemoryCarrier {
    pub fn new(serve: impl Fn(CallRequest) -> Vec<Value> + Send + Sync + 'static) -> Self {
        Self {
            serve: Arc::new(serve),
            machines: Value::Array(Vec::new()),
        }
    }

    /// What `machines` answers: rows with at least `id`, `name` and `online`.
    #[must_use]
    pub fn with_machines(mut self, rows: Vec<Value>) -> Self {
        self.machines = Value::Array(rows);
        self
    }
}

impl fmt::Debug for MemoryCarrier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryCarrier").finish_non_exhaustive()
    }
}

struct Played(std::vec::IntoIter<Value>, bool);

impl Stream for Played {
    type Item = Result<StreamLine, CarrierError>;
    fn poll_next(
        mut self: Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        if self.1 {
            return std::task::Poll::Ready(None);
        }
        let line = match self.0.next() {
            Some(v) => StreamLine::read(v)
                .ok_or_else(|| CarrierError::new("memory", "the door sent no line")),
            None => Err(CarrierError::new("memory", "the door gave no answer")),
        };
        self.1 = matches!(line, Err(_) | Ok(StreamLine::Answer(_)));
        std::task::Poll::Ready(Some(line))
    }
}

impl Carrier for MemoryCarrier {
    fn name(&self) -> &'static str {
        "memory"
    }

    fn call(&self, req: CallRequest) -> BoxFuture<Result<Reply, CarrierError>> {
        let lines = (self.serve)(req);
        let answer = lines.into_iter().find_map(Answer::read);
        Box::pin(async move {
            answer
                .map(Reply::from)
                .ok_or_else(|| CarrierError::new("memory", "the door gave no answer"))
        })
    }

    fn stream(&self, req: CallRequest) -> Lines {
        Box::pin(Played((self.serve)(req).into_iter(), false))
    }

    fn machines(&self) -> BoxFuture<Result<Reply, CarrierError>> {
        let value = self.machines.clone();
        Box::pin(async move {
            Ok(Answer::Ok {
                value,
                running: None,
            }
            .into())
        })
    }
}
