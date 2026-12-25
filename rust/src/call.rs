use std::fmt;
use std::future::{Future, IntoFuture};
use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::carrier::{Answer, BoxFuture, Carrier, Reply};
use crate::types::CallRequest;
use crate::{Diagnostic, Error, ErrorCode, Refusal, long_call};

/// What the network may take beyond the deadline before the caller stops waiting: the server answers `timed_out` itself.
const SLACK: Duration = Duration::from_secs(5);

/// A call that is sent when it is awaited. Dropping it before it has answered stops it on the computer.
#[must_use = "a call is sent when it is awaited"]
pub struct Call<T> {
    carrier: Arc<dyn Carrier>,
    req: Result<CallRequest, Error>,
    deadline: Option<Duration>,
    read: Box<dyn FnOnce(Value) -> Result<T, Error> + Send>,
}

impl<T> fmt::Debug for Call<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Call")
            .field("tool", &self.req.as_ref().map(|r| &r.tool).ok())
            .field("deadline", &self.deadline)
            .finish_non_exhaustive()
    }
}

impl<T: DeserializeOwned + Send + 'static> Call<T> {
    pub(crate) fn new(carrier: Arc<dyn Carrier>, req: Result<CallRequest, Error>) -> Self {
        Self {
            carrier,
            req,
            deadline: None,
            read: Box::new(|v| serde_json::from_value(v).map_err(Error::Decode)),
        }
    }
}

impl<T: Send + 'static> Call<T> {
    /// How long to wait. The call keeps the shorter of this and the tool's own time; past it the answer is `timed_out`.
    pub fn deadline(mut self, deadline: Duration) -> Self {
        self.deadline = Some(deadline);
        self
    }

    pub(crate) fn then<U>(
        self,
        next: impl FnOnce(T) -> Result<U, Error> + Send + 'static,
    ) -> Call<U> {
        let read = self.read;
        Call {
            carrier: self.carrier,
            req: self.req,
            deadline: self.deadline,
            read: Box::new(move |v| next(read(v)?)),
        }
    }
}

impl<T: Send + 'static> IntoFuture for Call<T> {
    type Output = Result<T, Error>;
    type IntoFuture = BoxFuture<Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut req = self.req?;
            req.deadline_ms = self.deadline.map(millis);
            let whole = async {
                loop {
                    let reply = self.carrier.call(req.clone()).await?;
                    let Some(ask) = still_asked(&req.tool, &reply) else {
                        return Ok(reply);
                    };
                    req.args = Some(serde_json::json!({ "ask": ask }));
                }
            };
            let reply = within(self.deadline, whole).await?;
            (self.read)(settle(reply)?)
        })
    }
}

pub(crate) fn millis(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

/// Waits a little longer than the deadline, so that the server's own answer wins.
async fn within<T>(
    deadline: Option<Duration>,
    f: impl Future<Output = Result<T, Error>>,
) -> Result<T, Error> {
    match deadline {
        None => f.await,
        Some(d) => match tokio::time::timeout(d.saturating_add(SLACK), f).await {
            Ok(r) => r,
            Err(_) => Err(Error::refused(
                ErrorCode::TimedOut,
                format!("no answer within {} ms", d.as_millis()),
            )),
        },
    }
}

/// The id to wait on with, while a `person_ask` is on the screen: a question is one call until its end. The first request's
/// deadline holds for the whole question, on the server too.
fn still_asked(tool: &str, reply: &Reply) -> Option<String> {
    match &reply.answer {
        Answer::Ok { value, .. } if tool == "person_ask" && value["outcome"] == "waiting" => {
            value["ask"].as_str().map(str::to_owned)
        }
        _ => None,
    }
}

/// The result of an answer, or its refusal.
pub(crate) fn settle(reply: Reply) -> Result<Value, Error> {
    match reply.answer {
        Answer::Ok { value, .. } => Ok(value),
        Answer::Error(e) => Err(Error::Refused(Box::new(Refusal {
            code: e.code,
            message: e.message,
            details: e.details.filter(Value::is_object),
            diagnostic: reply.diagnostic.map(|d| Diagnostic {
                reason: "contract_error",
                ..d
            }),
        }))),
        Answer::Sealed => Err(Error::refused(
            ErrorCode::Unrecognized("not_sealed".into()),
            "a sealed answer reached a call that was not sealed",
        )),
    }
}

/// A function the owner of a computer declared and granted, sent when it is awaited: one answer, also when it takes minutes.
/// Dropping it stops the function.
#[must_use = "a call is sent when it is awaited"]
pub struct Capability {
    pub(crate) carrier: Arc<dyn Carrier>,
    pub(crate) tool: &'static str,
    pub(crate) name: String,
    pub(crate) args: Result<Value, serde_json::Error>,
    pub(crate) machine: Option<String>,
    pub(crate) deadline: Duration,
}

impl fmt::Debug for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Capability")
            .field("name", &self.name)
            .field("machine", &self.machine)
            .field("deadline", &self.deadline)
            .finish_non_exhaustive()
    }
}

impl Capability {
    /// The machine, by its id or unique name: only needed when the function is granted on more than one.
    pub fn on(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }

    /// How long to wait; ten minutes by default. Past it the server stops the function.
    pub fn deadline(mut self, deadline: Duration) -> Self {
        self.deadline = deadline;
        self
    }
}

impl IntoFuture for Capability {
    type Output = Result<Value, Error>;
    type IntoFuture = BoxFuture<Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut args = serde_json::Map::new();
            args.insert("name".into(), self.name.into());
            args.insert(
                "args".into(),
                match self.args.map_err(|e| {
                    Error::refused(
                        ErrorCode::BadArgs,
                        format!("the arguments cannot be written as JSON: {e}"),
                    )
                })? {
                    Value::Null => Value::Object(serde_json::Map::new()),
                    v => v,
                },
            );
            if let Some(m) = self.machine {
                args.insert("machine".into(), m.into());
            }
            settle(long_call::run(self.carrier, self.tool, args, self.deadline).await?)
        })
    }
}
