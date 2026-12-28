use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use futures_core::Stream;
use serde::de::DeserializeOwned;

use crate::call::settle;
use crate::carrier::{Lines, StreamLine};
use crate::types::OutputChunk;
use crate::{CarrierError, Error, ErrorCode};

/// One piece of a running command's output, with its place in the call.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Piece {
    pub chunk: OutputChunk,
    pub seq: u64,
}

impl Deref for Piece {
    type Target = OutputChunk;
    fn deref(&self) -> &OutputChunk {
        &self.chunk
    }
}

/// A call with its output followed: ask for the pieces with [`next`](Self::next), then for the [`result`](Self::result).
/// It is also a [`Stream`] of pieces.
///
/// ```no_run
/// # async fn f(server: cmdop::Machine) -> Result<(), cmdop::Error> {
/// let mut run = server.stream("make test");
/// while let Some(piece) = run.next().await {
///     print!("{}", piece.data);
/// }
/// let out = run.result().await?;
/// # Ok(())
/// # }
/// ```
///
/// Dropping it, or [`cancel`](Self::cancel), stops the command.
#[must_use = "a streamed call is sent when its first piece or its result is asked for"]
pub struct Run<T> {
    lines: Option<Lines>,
    name: &'static str,
    end: Option<Result<T, Error>>,
    _out: PhantomData<fn() -> T>,
}

impl<T> fmt::Debug for Run<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Run")
            .field("open", &self.lines.is_some())
            .finish_non_exhaustive()
    }
}

impl<T: DeserializeOwned> Run<T> {
    pub(crate) fn new(name: &'static str, lines: Result<Lines, Error>) -> Self {
        let (lines, end) = match lines {
            Ok(l) => (Some(l), None),
            Err(e) => (None, Some(Err(e))),
        };
        Self {
            lines,
            name,
            end,
            _out: PhantomData,
        }
    }

    /// The next piece of output; `None` when the call has ended. How it ended, also badly, is told by the result.
    pub async fn next(&mut self) -> Option<Piece> {
        std::future::poll_fn(|cx| self.poll_piece(cx)).await
    }

    /// Stops the command. The result is then `cancelled`, unless the call had already ended.
    pub fn cancel(&mut self) {
        self.lines = None;
        self.end.get_or_insert_with(|| {
            Err(Error::refused(
                ErrorCode::Cancelled,
                "the call was stopped by its caller",
            ))
        });
    }

    /// The call's result, the same as the call without a stream gives. Pieces not asked for yet are passed over.
    pub async fn result(mut self) -> Result<T, Error> {
        while self.next().await.is_some() {}
        self.end.unwrap_or_else(|| {
            Err(CarrierError::new(self.name, "the stream ended without an answer").into())
        })
    }

    fn poll_piece(&mut self, cx: &mut Context<'_>) -> Poll<Option<Piece>> {
        while let Some(lines) = &mut self.lines {
            let end = match ready!(lines.as_mut().poll_next(cx)) {
                Some(Ok(StreamLine::Piece { chunk, seq })) => {
                    return Poll::Ready(Some(Piece { chunk, seq }));
                }
                // From a newer server: passed over.
                Some(Ok(StreamLine::Unknown)) => continue,
                Some(Ok(StreamLine::Answer(reply))) => {
                    settle(reply).and_then(|v| serde_json::from_value(v).map_err(Error::Decode))
                }
                Some(Err(e)) => Err(e.into()),
                None => {
                    Err(CarrierError::new(self.name, "the stream ended without an answer").into())
                }
            };
            self.lines = None;
            self.end = Some(end);
        }
        Poll::Ready(None)
    }
}

impl<T: DeserializeOwned + Unpin> Stream for Run<T> {
    type Item = Piece;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Piece>> {
        self.poll_piece(cx)
    }
}
