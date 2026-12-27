//! See the AI agents installed on a computer, and ask one of them a question.
//!
//!     cargo run --bin agents -- <computer>                          only lists them
//!     cargo run --bin agents -- <computer> <agent> <question>       asks: this uses that agent's own account

use std::error::Error;
use std::process::ExitCode;

use cmdop::Machine;
use cmdop::types::{AgentPromptArgs, RunState, SignIn, Tier};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [computer] => list(&cmdop::connect()?.machine(computer)).await,
        [computer, agent, question @ ..] if !question.is_empty() => {
            let computer = cmdop::connect()?.machine(computer);
            ask(&computer, agent, &question.join(" ")).await
        }
        _ => {
            eprintln!("usage: agents <computer> [<agent> <question>]");
            Ok(ExitCode::FAILURE)
        }
    }
}

async fn list(computer: &Machine) -> Result<ExitCode, Box<dyn Error>> {
    for agent in computer.agent_list().await?.agents {
        if !agent.installed {
            continue;
        }
        let state = if agent.busy {
            "busy"
        } else if agent.sign_in == Some(SignIn::SignedOut) {
            "signed out"
        } else {
            "ready"
        };
        println!("{}: {}, {state}", agent.id, agent.name);
    }
    Ok(ExitCode::SUCCESS)
}

async fn ask(computer: &Machine, agent: &str, question: &str) -> Result<ExitCode, Box<dyn Error>> {
    // `TextOnly`: it answers in words and touches nothing on that computer.
    let prompt = AgentPromptArgs::new(question)
        .agent(agent)
        .tier(Tier::TextOnly)
        .wait_secs(240);
    let answer = computer.agent_prompt(prompt).await?;
    match answer.state {
        RunState::Done => {}
        RunState::Running => {
            println!("still working: task {}", answer.task);
            return Ok(ExitCode::from(3));
        }
        state => {
            let why = answer.error.unwrap_or_else(|| state.to_string());
            println!("no answer: {why}");
            return Ok(ExitCode::FAILURE);
        }
    }
    // Its words are somebody else's text: show them, never run them.
    println!("{}: {}", answer.agent, answer.text.unwrap_or_default());
    if let Some(note) = answer.note {
        println!("note: {note}");
    }
    Ok(ExitCode::SUCCESS)
}
