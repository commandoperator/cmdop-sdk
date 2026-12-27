//! Run only what the owner approved: a function of a computer, without access to its commands or files.
//!
//!     cargo run --bin capability                                    lists the approved functions
//!     cargo run --bin capability -- <function> [JSON arguments]     runs one

use std::error::Error;
use std::process::ExitCode;

use cmdop::ErrorCode;
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let client = cmdop::connect()?;
    let [name, rest @ ..] = args.as_slice() else {
        for row in client.capabilities_list().await? {
            println!(
                "{} on {}: {} ({})",
                row.name, row.machine, row.description, row.state
            );
        }
        return Ok(ExitCode::SUCCESS);
    };

    let input: Value = serde_json::from_str(rest.first().map_or("{}", String::as_str))?;
    // It waits up to ten minutes, also when the function takes its time.
    match client.capability(name, input).await {
        Ok(answer) => {
            println!("{answer}");
            Ok(ExitCode::SUCCESS)
        }
        Err(error) if error.code() == Some(&ErrorCode::CapabilityChanged) => {
            // The program behind the function is not the one the owner approved. Trying again does not help.
            println!("{name} has changed; its owner has to approve it again");
            Ok(ExitCode::FAILURE)
        }
        Err(error) => Err(error.into()),
    }
}
