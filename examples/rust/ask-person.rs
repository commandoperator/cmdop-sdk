//! Ask whoever is at the computer, and go on with the answer. Needs CMDOP Desktop open on that computer.
//!
//!     cargo run --bin ask-person -- <computer>

use std::error::Error;
use std::process::ExitCode;

use cmdop::types::{PersonAskArgs, PersonOption, PersonOutcome};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [computer] = args.as_slice() else {
        eprintln!("usage: ask-person <computer>");
        return Ok(ExitCode::FAILURE);
    };

    let client = cmdop::connect()?;
    let question = PersonAskArgs::new()
        .question("Which report would you like?")
        .options(vec![
            PersonOption::new("week", "This week"),
            PersonOption::new("month", "This month"),
        ]);
    // The question stays on the screen for five minutes, and this call waits for it.
    let reply = client.machine(computer).person_ask_with(question).await?;

    // An answer is a choice about this question only, never a permission: anybody at the screen may have pressed.
    match reply.outcome {
        PersonOutcome::Answered => println!("chosen: {}", reply.answer.unwrap_or_default()),
        PersonOutcome::Closed => println!("no choice: the person said not now"),
        _ => println!("no choice: nobody answered"),
    }
    Ok(ExitCode::SUCCESS)
}
