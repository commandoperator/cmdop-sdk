//! Run one command on every computer that is online: a small test matrix on your own hardware.
//!
//!     cargo run --bin check-everywhere -- <program> [arguments]
//!     for example: cargo run --bin check-everywhere -- git --version

use std::error::Error;
use std::process::ExitCode;

use cmdop::Client;
use cmdop::types::{ExecRunArgs, MachineRow, Presence};

enum Check {
    Passed(String),
    Failed(String),
    NotRun(String),
}

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        eprintln!("usage: check-everywhere <program> [arguments]");
        return Ok(ExitCode::FAILURE);
    }

    let client = cmdop::connect()?;
    let machines = client.machines_list().await?;
    // Every check starts here; the answers are then taken in the order of the machines.
    let mut checks = Vec::new();
    for machine in &machines {
        let check = check(client.clone(), machine.clone(), argv.clone());
        checks.push(tokio::spawn(check));
    }

    let (mut passed, mut failed, mut not_run) = (0, 0, 0);
    for (machine, check) in machines.iter().zip(checks) {
        let (word, count, said) = match check.await?? {
            Check::Passed(said) => ("ok", &mut passed, said),
            Check::Failed(said) => ("FAILED", &mut failed, said),
            Check::NotRun(why) => ("not run", &mut not_run, why),
        };
        *count += 1;
        println!(
            "{word}  {} ({} {}): {said}",
            machine.name, machine.os, machine.arch
        );
    }
    println!("{passed} passed, {failed} failed, {not_run} not run");
    Ok(if passed > 0 && failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

async fn check(
    client: Client,
    machine: MachineRow,
    argv: Vec<String>,
) -> Result<Check, cmdop::Error> {
    if machine.state != Presence::Online {
        return Ok(Check::NotRun(machine.state.to_string()));
    }
    // `argv` runs the program itself: no shell, so nothing in the arguments is interpreted.
    let command = ExecRunArgs::new().argv(argv).timeout_secs(60);
    match client.machine(&machine.id).exec_run_with(command).await {
        Ok(result) if result.exit_code == Some(0) => {
            let first = result.stdout.trim().lines().next();
            Ok(Check::Passed(first.unwrap_or_default().to_owned()))
        }
        Ok(result) => {
            let last = result.stderr.trim().lines().last();
            Ok(Check::Failed(last.unwrap_or_default().to_owned()))
        }
        Err(error) => match error.code() {
            Some(code) => Ok(Check::NotRun(code.to_string())),
            // An error without a code is no refusal, so the program ends with it.
            None => Err(error),
        },
    }
}
