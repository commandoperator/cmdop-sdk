//! Which of your computers has that file? Searches all that are online at the same time.
//!
//!     cargo run --bin files -- <pattern> [folder]        for example: cargo run --bin files -- "*.pdf" Documents

use std::error::Error;
use std::process::ExitCode;

use cmdop::types::{FsSearchArgs, Presence};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (pattern, folder) = match args.as_slice() {
        [pattern] => (pattern.as_str(), "~"),
        [pattern, folder] => (pattern.as_str(), folder.as_str()),
        _ => {
            eprintln!("usage: files <pattern> [folder]");
            return Ok(ExitCode::FAILURE);
        }
    };

    let client = cmdop::connect()?;
    let machines = client.machines_list().await?;
    // Every search starts here; the answers are then taken in the order of the machines.
    let mut searches = Vec::new();
    for machine in &machines {
        let online = machine.state == Presence::Online;
        searches.push(online.then(|| {
            let what = FsSearchArgs::new(folder)
                .name(pattern)
                .max_depth(6)
                .limit(50);
            let search = client.machine(&machine.id).fs_search(what);
            tokio::spawn(search.into_future())
        }));
    }

    let mut files = 0;
    for (machine, search) in machines.iter().zip(searches) {
        let name = &machine.name;
        let Some(search) = search else {
            println!("{name}: {}", machine.state);
            continue;
        };
        let found = match search.await? {
            Ok(found) => found,
            Err(error) => {
                // An error without a code is no refusal, so the program ends with it.
                let Some(code) = error.code() else {
                    return Err(error.into());
                };
                println!("{name}: {code}");
                continue;
            }
        };
        for file in &found.matches {
            println!("{name}: {} ({} bytes)", file.path, file.size);
        }
        files += found.matches.len();
        if found.truncated {
            println!("{name}: there may be more, the search stopped early");
        }
    }
    println!("{files} found");
    Ok(ExitCode::SUCCESS)
}
