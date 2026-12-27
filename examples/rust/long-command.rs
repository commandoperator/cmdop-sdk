//! Start a long command, close the laptop, come back for the result.
//!
//!     cargo run --bin long-command -- start <computer> <command>
//!     cargo run --bin long-command -- follow <computer> <task>

use std::error::Error;
use std::process::ExitCode;
use std::time::Duration;

use cmdop::types::{TaskOutputArgs, TaskStartArgs};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["start", computer, command @ ..] if !command.is_empty() => {
            start(computer, &command.join(" ")).await
        }
        ["follow", computer, task, ..] => follow(computer, task.parse()?).await,
        _ => {
            eprintln!("usage: long-command start <computer> <command>");
            eprintln!("       long-command follow <computer> <task>");
            Ok(ExitCode::FAILURE)
        }
    }
}

async fn start(computer: &str, command: &str) -> Result<ExitCode, Box<dyn Error>> {
    let server = cmdop::connect()?.machine(computer);
    let info = server.sys_info().await?;
    let home = info.home.ok_or("the computer did not name its home")?;
    // The task belongs to that computer now. This program may end, and so may its network.
    let work = TaskStartArgs::new().command(command).cwd(home);
    let task = server.task_start_with(work).await?.task;
    println!("started: task {task} on {computer}");
    println!("come back with: follow {computer} {task}");
    Ok(ExitCode::SUCCESS)
}

async fn follow(computer: &str, task: u64) -> Result<ExitCode, Box<dyn Error>> {
    let server = cmdop::connect()?.machine(computer);
    let mut shown = String::new();
    let end = loop {
        let now = server
            .task_output(TaskOutputArgs::new(task).lines(20))
            .await?;
        let mut newest_first = now.text.lines().rev();
        let last = newest_first
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        if last != shown {
            println!("{last}");
            shown = last.to_owned();
        }
        if !now.running {
            break now.exit_code;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    };

    let Some(code) = end else {
        println!("--- ended by a signal");
        return Ok(ExitCode::FAILURE);
    };
    println!("--- exit {code}");
    Ok(if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
