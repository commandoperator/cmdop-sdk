//! What did my agents and programs do today? One timeline over all your computers.
//!
//!     cargo run --bin activity -- [hours]

use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use cmdop::types::{HistoryKind, HistorySearchArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let hours: u64 = match std::env::args().nth(1) {
        Some(hours) => hours.parse()?,
        None => 24,
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    let client = cmdop::connect()?;
    let search = HistorySearchArgs::new()
        .since(now.saturating_sub(hours.saturating_mul(3600)))
        .kind(vec![HistoryKind::Tasks, HistoryKind::Calls])
        .limit(100);
    let history = client.history_search_with(search).await?;
    let running = client.tasks_list().await?.tasks;

    let mut lines = Vec::new();
    for call in history.calls.unwrap_or_default() {
        let result = if call.refused {
            "refused"
        } else {
            call.outcome.as_deref().unwrap_or("running")
        };
        let line = format!(
            "{}  {}  {}  {result}",
            call.machine_name, call.author, call.tool
        );
        lines.push((call.started, line));
    }
    for task in history.tasks.unwrap_or_default() {
        let command = match task.argv {
            Some(argv) if !argv.is_empty() => argv.join(" "),
            _ => "(hidden)".to_owned(),
        };
        let result = match task.code {
            Some(code) => format!("exit {code}"),
            None => task.state.to_string(),
        };
        let line = format!(
            "{}  {}  $ {command}  {result}",
            task.machine_name, task.author
        );
        lines.push((task.created, line));
    }

    lines.sort();
    for (at, line) in &lines {
        println!("{}  {line}", clock(*at));
    }
    println!(
        "{} entries in {hours} hours (UTC), {} still running",
        lines.len(),
        running.len()
    );
    Ok(())
}

/// The time of day in UTC, from unix seconds.
fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 3600 % 24, seconds / 60 % 60)
}
