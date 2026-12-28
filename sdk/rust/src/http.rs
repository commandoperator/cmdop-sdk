use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use futures_core::Stream;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};
use reqwest::{Method, Response};
use serde_json::Value;

use crate::carrier::{Answer, BoxFuture, Carrier, Lines, Reply, StreamLine};
use crate::types::{CallRequest, ENVELOPE_MAX_BYTES, ErrorCode, ToolError};
use crate::{CarrierError, Diagnostic, Error, VERSION};

/// The answer carries a little more than the envelope it may hold.
const ANSWER_MAX_BYTES: usize = ENVELOPE_MAX_BYTES + (1 << 20);

/// The server's door over HTTP: JSON for one answer, a JSON object a line for a stream.
#[derive(Clone)]
pub struct HttpCarrier {
    base: String,
    headers: HeaderMap,
    client: reqwest::Client,
}

impl fmt::Debug for HttpCarrier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The headers hold the token.
        f.debug_struct("HttpCarrier")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

/// TLS by the provider the program installed, else by ring; nothing is installed for the whole process.
fn default_client() -> Result<reqwest::Client, Error> {
    use rustls_platform_verifier::BuilderVerifierExt as _;
    let provider = rustls::crypto::CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| Arc::new(rustls::crypto::ring::default_provider()));
    let config = |e: &dyn fmt::Display| Error::Config(format!("cmdop: TLS cannot be set up: {e}"));
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .and_then(|b| b.with_platform_verifier())
        .map_err(|e| config(&e))?
        .with_no_client_auth();
    reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .build()
        .map_err(|e| config(&e))
}

impl HttpCarrier {
    /// The carrier [`connect`](crate::connect) makes by itself. A timeout on a client of your own also ends long streams.
    pub fn new(url: &str, token: &str, client: Option<reqwest::Client>) -> Result<Self, Error> {
        let mut bearer = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| Error::Config("cmdop: the token is not one line of text".into()))?;
        bearer.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, bearer);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert("x-cmdop", HeaderValue::from_static("1"));
        if let Ok(v) = HeaderValue::from_str(&format!("rust/{VERSION}")) {
            headers.insert("x-cmdop-client", v);
        }
        let client = match client {
            Some(c) => c,
            None => default_client()?,
        };
        Ok(Self {
            base: url.trim_end_matches('/').to_owned(),
            headers,
            client,
        })
    }

    fn send(
        &self,
        operation: &'static str,
        method: Method,
        path: &str,
        body: Option<&CallRequest>,
    ) -> Sending {
        let mut attempt = Attempt {
            seen: Diagnostic {
                operation,
                reason: "transport_failed",
                request_id: None,
                http_status: None,
            },
            sent: 0,
        };
        let mut req = self
            .client
            .request(method, format!("{}{path}", self.base))
            .headers(self.headers.clone());
        if let Some(b) = body {
            match serde_json::to_vec(b) {
                Ok(b) => {
                    attempt.sent = b.len();
                    req = req.body(b);
                }
                Err(e) => {
                    return Box::pin(async move {
                        let e = attempt.fail(
                            "transport_failed",
                            "the request cannot be written",
                            Some(Box::new(e)),
                        );
                        Err((attempt, e))
                    });
                }
            }
        }
        Box::pin(async move {
            // No answer is no evidence that the request never left.
            let res = match req.send().await {
                Ok(res) => res,
                Err(e) => {
                    let e = attempt.fail(
                        "transport_failed",
                        "no complete response",
                        Some(Box::new(e.without_url())),
                    );
                    return Err((attempt, e));
                }
            };
            attempt.seen.http_status = Some(res.status().as_u16());
            attempt.seen.request_id = res
                .headers()
                .get("x-request-id")
                .and_then(|v| v.to_str().ok())
                .filter(|v| is_request_id(v))
                .map(str::to_owned);
            Ok((attempt, res))
        })
    }
}

fn is_request_id(v: &str) -> bool {
    let word = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    match v.strip_prefix("local-") {
        Some(n)
            if (1..=20).contains(&n.len())
                && !n.starts_with('0')
                && n.bytes().all(|b| b.is_ascii_digit()) =>
        {
            true
        }
        _ => v.len() == 22 && word(v),
    }
}

/// What was seen of one request, and how many bytes it had.
struct Attempt {
    seen: Diagnostic,
    sent: usize,
}

impl Attempt {
    fn fail(
        &self,
        reason: &'static str,
        message: impl Into<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    ) -> CarrierError {
        CarrierError {
            carrier: "http",
            message: message.into(),
            diagnostic: Some(Diagnostic {
                reason,
                ..self.seen.clone()
            }),
            source,
        }
    }

    /// Names the reason when the connection ended under a call above the contract's limit. A server that refuses a call for
    /// its size may close while the call is still being sent, and then the answer can be lost. The call is always sent, so a
    /// server that takes more is not held back.
    fn or_too_large(&self, e: CarrierError) -> Result<Reply, CarrierError> {
        let lost = e
            .diagnostic
            .as_ref()
            .is_some_and(|d| d.reason == "transport_failed");
        if !lost || self.sent <= ENVELOPE_MAX_BYTES {
            return Err(e);
        }
        Ok(self.reply(Answer::Error(ToolError {
            code: ErrorCode::TooLarge,
            details: None,
            message: format!(
                "the connection ended while a call of {} bytes was sent; one call may hold {ENVELOPE_MAX_BYTES} bytes",
                self.sent
            ),
        })))
    }

    fn reply(&self, answer: Answer) -> Reply {
        Reply {
            answer,
            diagnostic: Some(Diagnostic {
                reason: "contract_answer",
                ..self.seen.clone()
            }),
        }
    }

    async fn json(&self, mut res: Response) -> Result<Value, CarrierError> {
        let mut body = Vec::new();
        while let Some(part) = res.chunk().await.map_err(|e| {
            self.fail(
                "transport_failed",
                "the answer broke off",
                Some(Box::new(e.without_url())),
            )
        })? {
            if body.len() + part.len() > ANSWER_MAX_BYTES {
                return Err(self.fail(
                    "response_invalid",
                    "the answer is larger than an answer may be",
                    None,
                ));
            }
            body.extend_from_slice(&part);
        }
        serde_json::from_slice(&body).map_err(|e| {
            self.fail(
                "response_invalid",
                self.status("complete JSON"),
                Some(Box::new(e)),
            )
        })
    }

    fn status(&self, missing: &str) -> String {
        format!(
            "status {} without {missing}",
            self.seen.http_status.unwrap_or_default()
        )
    }

    async fn answer(&self, res: Response) -> Result<Reply, CarrierError> {
        let v = match self.json(res).await {
            Ok(v) => v,
            Err(e) => return self.or_too_large(e),
        };
        Answer::read(v)
            .map(|a| self.reply(a))
            .ok_or_else(|| self.fail("response_invalid", self.status("a call answer"), None))
    }
}

impl Carrier for HttpCarrier {
    fn name(&self) -> &'static str {
        "http"
    }

    fn call(&self, req: CallRequest) -> BoxFuture<Result<Reply, CarrierError>> {
        let sent = self.send("call", Method::POST, "/api/v1/call", Some(&req));
        Box::pin(async move {
            match sent.await {
                Ok((attempt, res)) => attempt.answer(res).await,
                Err((attempt, e)) => attempt.or_too_large(e),
            }
        })
    }

    fn stream(&self, req: CallRequest) -> Lines {
        Box::pin(HttpLines::Sending(self.send(
            "stream",
            Method::POST,
            "/api/v1/call/stream",
            Some(&req),
        )))
    }

    fn machines(&self) -> BoxFuture<Result<Reply, CarrierError>> {
        let sent = self.send("machines", Method::GET, "/api/v1/machines", None);
        Box::pin(async move {
            let (attempt, res) = sent.await.map_err(|(_, e)| e)?;
            let v = attempt.json(res).await?;
            if v.is_array() && attempt.seen.http_status == Some(200) {
                return Ok(attempt.reply(Answer::Ok {
                    value: v,
                    running: None,
                }));
            }
            Answer::read(v).map(|a| attempt.reply(a)).ok_or_else(|| {
                attempt.fail("response_invalid", attempt.status("a machine list"), None)
            })
        })
    }
}

/// A request on its way. What was seen of it stays with a failure too.
type Sending = BoxFuture<Result<(Attempt, Response), (Attempt, CarrierError)>>;

type Body = Pin<Box<dyn Stream<Item = reqwest::Result<Bytes>> + Send>>;

/// A streamed answer: the request, then its lines as they arrive.
enum HttpLines {
    Sending(Sending),
    /// Not a stream after all: a refusal with its status.
    Refused(BoxFuture<Result<Reply, CarrierError>>),
    Reading {
        attempt: Attempt,
        body: Body,
        buf: Vec<u8>,
        seen: usize,
        ended: bool,
    },
    Done,
}

impl HttpLines {
    /// Takes the next whole line out of `buf`, or the rest once the body has ended.
    fn line(buf: &mut Vec<u8>, seen: &mut usize, ended: bool) -> Option<Vec<u8>> {
        loop {
            let line = match buf[*seen..].iter().position(|b| *b == b'\n') {
                Some(at) => {
                    let rest = buf.split_off(*seen + at + 1);
                    std::mem::replace(buf, rest)
                }
                None if ended && !buf.is_empty() => std::mem::take(buf),
                None => {
                    *seen = buf.len();
                    return None;
                }
            };
            *seen = 0;
            if !line.trim_ascii().is_empty() {
                return Some(line);
            }
        }
    }
}

impl Stream for HttpLines {
    type Item = Result<StreamLine, CarrierError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            match &mut *self {
                Self::Done => return Poll::Ready(None),
                Self::Sending(sent) => match ready!(sent.as_mut().poll(cx)) {
                    Err((attempt, e)) => {
                        *self = Self::Done;
                        return Poll::Ready(Some(attempt.or_too_large(e).map(StreamLine::Answer)));
                    }
                    Ok((attempt, res)) if res.status().is_success() => {
                        *self = Self::Reading {
                            attempt,
                            body: Box::pin(res.bytes_stream()),
                            buf: Vec::new(),
                            seen: 0,
                            ended: false,
                        };
                    }
                    Ok((attempt, res)) => {
                        *self = Self::Refused(Box::pin(async move { attempt.answer(res).await }))
                    }
                },
                Self::Refused(answer) => {
                    let r = ready!(answer.as_mut().poll(cx));
                    *self = Self::Done;
                    return Poll::Ready(Some(r.map(StreamLine::Answer)));
                }
                Self::Reading {
                    attempt,
                    body,
                    buf,
                    seen,
                    ended,
                } => {
                    if let Some(line) = Self::line(buf, seen, *ended) {
                        let read = serde_json::from_slice(&line)
                            .ok()
                            .and_then(StreamLine::read);
                        let out = match read {
                            Some(StreamLine::Answer(r)) => {
                                Ok(StreamLine::Answer(attempt.reply(r.answer)))
                            }
                            Some(l) => return Poll::Ready(Some(Ok(l))),
                            None if *ended => Err(attempt.fail(
                                "stream_incomplete",
                                "the stream broke off inside a line",
                                None,
                            )),
                            None => Err(attempt.fail(
                                "stream_invalid",
                                "a stream line is not what a line may be",
                                None,
                            )),
                        };
                        *self = Self::Done;
                        return Poll::Ready(Some(out));
                    }
                    let failed = if *ended {
                        attempt.fail(
                            "stream_incomplete",
                            "the stream ended without an answer",
                            None,
                        )
                    } else if buf.len() > ANSWER_MAX_BYTES {
                        attempt.fail(
                            "stream_invalid",
                            "a stream line is larger than an answer may be",
                            None,
                        )
                    } else {
                        match ready!(body.as_mut().poll_next(cx)) {
                            Some(Ok(part)) => {
                                buf.extend_from_slice(&part);
                                continue;
                            }
                            None => {
                                *ended = true;
                                continue;
                            }
                            Some(Err(e)) => attempt.fail(
                                "transport_failed",
                                "the stream broke off",
                                Some(Box::new(e.without_url())),
                            ),
                        }
                    };
                    *self = Self::Done;
                    return Poll::Ready(Some(Err(failed)));
                }
            }
        }
    }
}
