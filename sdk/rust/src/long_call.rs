//! A capability that takes minutes, as one call with one answer. No proxy keeps a silent request open that long, so the
//! server is asked to hand the call over after 45 seconds, and is then asked for its result until it ends. Nothing is
//! started twice: only the look for a result is repeated.
//!
//! A capability that its owner declared `long` runs as a task without a time limit. Past the deadline it goes on, so the
//! answer is then the server's `{"state": "running", "call": …, "task": …}` and no error; `capability_result` looks
//! again. A caller that drops the call still stops it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::call::millis;
use crate::carrier::{Answer, Carrier, Reply};
use crate::types::CallRequest;
use crate::{Error, ErrorCode};

pub(crate) const DEADLINE: Duration = Duration::from_secs(600);
const WAIT: Duration = Duration::from_secs(45);
const SLACK: Duration = Duration::from_secs(15);
const TRIES: u32 = 3;
const PAUSE: Duration = Duration::from_secs(1);

fn request(tool: &str, args: Value, deadline: Duration) -> CallRequest {
    CallRequest::new(tool)
        .args(args)
        .deadline_ms(millis(deadline))
}

/// Whether a run that goes on is a task: its answer names it.
fn is_task(answer: &Answer) -> bool {
    matches!(answer, Answer::Ok { value, .. } if value.get("task").is_some_and(Value::is_i64))
}

/// Tells the server that nobody waits any more, when the caller drops the call. Best effort: it ends at its deadline anyway.
struct StopOnDrop {
    carrier: Arc<dyn Carrier>,
    id: Option<String>,
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        let Some(id) = self.id.take() else { return };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let req = request(
            "capability_result",
            json!({"call": id, "wait_secs": 0, "stop": true}),
            SLACK,
        );
        let sent = self.carrier.call(req);
        runtime.spawn(async move {
            let _ = tokio::time::timeout(SLACK, sent).await;
        });
    }
}

pub(crate) async fn run(
    carrier: Arc<dyn Carrier>,
    tool: &str,
    mut args: Map<String, Value>,
    deadline: Duration,
) -> Result<Reply, Error> {
    let start = Instant::now();
    let left = || deadline.saturating_sub(start.elapsed());
    // Whole seconds, rounded up: a wait of 0 would only look.
    let wait = || left().min(WAIT).as_millis().div_ceil(1000) as u64;
    let late = || {
        Error::refused(
            ErrorCode::TimedOut,
            format!("no result within {} ms", deadline.as_millis()),
        )
    };

    args.insert("wait_secs".into(), wait().into());
    let first = carrier.call(request(tool, Value::Object(args.clone()), deadline));
    let mut reply = tokio::time::timeout(deadline.saturating_add(SLACK), first)
        .await
        .map_err(|_| late())??;
    // A server from before the hand-over refuses the argument by this text, before it runs anything.
    if matches!(&reply.answer, Answer::Error(e) if e.code == ErrorCode::BadArgs && e.message.contains("unknown field `wait_secs`"))
    {
        args.remove("wait_secs");
        let again = carrier.call(request(tool, Value::Object(args), deadline));
        return Ok(tokio::time::timeout(deadline.saturating_add(SLACK), again)
            .await
            .map_err(|_| late())??);
    }
    let mut guard = StopOnDrop {
        carrier: Arc::clone(&carrier),
        id: None,
    };
    let mut lost = 0;
    while let Answer::Ok {
        running: Some(id), ..
    } = &reply.answer
    {
        guard.id = Some(id.clone());
        let secs = wait();
        if secs == 0 {
            // The server stops it at the same deadline.
            guard.id = None;
            if is_task(&reply.answer) {
                return Ok(reply);
            }
            return Err(late());
        }
        let look = Duration::from_secs(secs).saturating_add(SLACK);
        let sent = carrier.call(request(
            "capability_result",
            json!({"call": id, "wait_secs": secs}),
            look,
        ));
        match tokio::time::timeout(look, sent).await {
            Ok(Ok(next)) => {
                reply = next;
                lost = 0;
            }
            failed => {
                lost += 1;
                if lost >= TRIES {
                    guard.id = None;
                    return Err(match failed {
                        Ok(Err(e)) => e.into(),
                        _ => late(),
                    });
                }
                tokio::time::sleep(PAUSE).await;
            }
        }
    }
    guard.id = None;
    Ok(reply)
}
