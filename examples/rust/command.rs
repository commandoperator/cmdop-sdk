//! Run a command on one of your computers and watch it live.
//!
//!     cargo run --bin command -- <computer> [command]

use std::error::Error;
use std::io::Write;
use std::process::ExitCode;

use cmdop::types::OutputStream;

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [computer, words @ ..] = args.as_slice() else {
        eprintln!("usage: command <computer> [command]");
        return Ok(ExitCode::FAILURE);
    };
    let command = if words.is_empty() {
        "uname -a".to_owned()
    } else {
        words.join(" ")
    };

    let client = cmdop::connect()?;
    // Dropping the run early, or Ctrl+C, stops the command on that computer too.
    let mut run = client.machine(computer).stream(command);
    while let Some(piece) = run.next().await {
        if piece.stream == OutputStream::Stderr {
            eprint!("{}", piece.data);
        } else {
            print!("{}", piece.data);
            // A piece may end in the middle of a line.
            std::io::stdout().flush()?;
        }
    }
    let result = run.result().await?;

    if result.timed_out {
        eprintln!("--- stopped: it ran too long");
        return Ok(ExitCode::FAILURE);
    }
    let Some(code) = result.exit_code else {
        println!("--- ended by a signal, {} ms", result.duration_ms);
        return Ok(ExitCode::FAILURE);
    };
    println!("--- exit {code}, {} ms", result.duration_ms);
    Ok(if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
