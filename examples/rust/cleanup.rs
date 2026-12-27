//! Free disk space: look first, ask the person at that computer, then clean.
//!
//!     cargo run --bin cleanup -- <computer>              only looks
//!     cargo run --bin cleanup -- <computer> --apply      asks on that computer's screen, then removes old caches

use std::error::Error;
use std::process::ExitCode;

use cmdop::types::{DiskCleanArgs, DiskUsageArgs, PersonAskArgs, PersonOption, PersonOutcome};

// Caches that npm, pnpm and Cargo download again when they need them. Nothing else is ever touched.
const CACHES: [&str; 3] = ["cache:npm", "cache:pnpm", "cache:cargo"];
const OLDER_THAN_DAYS: u32 = 30;

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let (flags, names): (Vec<String>, Vec<String>) =
        std::env::args().skip(1).partition(|arg| arg == "--apply");
    let [computer] = names.as_slice() else {
        eprintln!("usage: cleanup <computer> [--apply]");
        return Ok(ExitCode::FAILURE);
    };

    let client = cmdop::connect()?;
    let server = client.machine(computer);
    let caches = CACHES.map(String::from).to_vec();
    let look = DiskUsageArgs::new()
        .targets(caches.clone())
        .older_than_days(OLDER_THAN_DAYS);
    let usage = server.disk_usage_with(look).await?;
    for target in &usage.targets {
        let (old, all) = (mb(target.cleanable_bytes), mb(target.bytes));
        println!(
            "{}: {old} of {all} not used for {OLDER_THAN_DAYS} days",
            target.label
        );
    }
    if flags.is_empty() {
        println!("nothing removed; add --apply to ask and clean");
        return Ok(ExitCode::SUCCESS);
    }

    // You gave the permission with --apply and the token's access. The person can only stop it.
    let old = mb(usage.cleanable_bytes);
    let question = PersonAskArgs::new()
        .question(format!("Remove {old} of old caches?"))
        .options(vec![
            PersonOption::new("clean", "Remove them"),
            PersonOption::new("keep", "Keep them"),
        ]);
    let reply = server.person_ask_with(question).await?;
    if reply.outcome != PersonOutcome::Answered || reply.answer.as_deref() != Some("clean") {
        println!("nothing removed; nobody agreed on that computer");
        return Ok(ExitCode::SUCCESS);
    }

    let clean = DiskCleanArgs::new()
        .targets(caches)
        .older_than_days(OLDER_THAN_DAYS)
        .dry_run(false);
    let done = server.disk_clean_with(clean).await?;
    for target in &done.targets {
        if let Some(why) = &target.left {
            println!("{}: left, {why}", target.target);
        }
    }
    println!("removed: {}", mb(done.freed_bytes));
    Ok(ExitCode::SUCCESS)
}

fn mb(bytes: u64) -> String {
    format!("{} MB", bytes / 1_000_000)
}
