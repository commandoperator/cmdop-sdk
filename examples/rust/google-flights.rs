//! Find nonstop flights from Bali to Bangkok with a tool that runs on your computer.
//!
//!     cargo run --bin google-flights -- <computer> <YYYY-MM-DD> [path of uvx on that computer]

use std::error::Error;
use std::process::ExitCode;

use cmdop::types::ExecRunArgs;
use serde_json::Value;

// The helper goes in as standard input: nothing is written to that computer but uv's own cache.
const HELPER: &str = include_str!("../shared/search_flights.py");

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (computer, date, uvx) = match args.as_slice() {
        [computer, date] => (computer, date, "uvx"),
        [computer, date, uvx] => (computer, date, uvx.as_str()),
        _ => {
            eprintln!("usage: google-flights <computer> <YYYY-MM-DD> [path of uvx]");
            return Ok(ExitCode::FAILURE);
        }
    };

    let client = cmdop::connect()?;
    let argv = [uvx, "--from", "flights[mcp]==0.11.1", "python", "-", date];
    let search = ExecRunArgs::new()
        .argv(argv.map(String::from).to_vec())
        .stdin(HELPER)
        .timeout_secs(120);
    let result = client.machine(computer).exec_run_with(search).await?;
    if result.exit_code != Some(0) {
        eprintln!("{}", result.stderr);
        println!("the search did not work on that computer");
        return Ok(ExitCode::FAILURE);
    }

    let answer: Value = serde_json::from_str(&result.stdout)?;
    let flights = answer["flights"].as_array().ok_or("no list of flights")?;
    for flight in flights {
        let text = |key: &str| {
            let value = flight[key].as_str();
            value.ok_or_else(|| format!("a flight has no {key}"))
        };
        // 2027-02-15T12:05:00: only the hours and minutes.
        let time = text("departure")?.get(11..16).ok_or("no time of day")?;
        let price = flight["price"].as_f64().ok_or("a flight has no price")?;
        println!(
            "{}  {time}  to {}  {price:.0} {}",
            text("flight")?,
            text("arrival_airport")?,
            text("currency")?
        );
    }
    println!("{} cheapest nonstop flights on {date}", flights.len());
    Ok(ExitCode::SUCCESS)
}
