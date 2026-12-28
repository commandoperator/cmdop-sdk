//! One page about all your computers, kept on one of them and opened by a link.
//!
//!     cargo run --bin fleet -- <computer that keeps the page>

use std::error::Error;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use cmdop::Client;
use cmdop::types::{FsShareArgs, FsWriteArgs, Lifetime, MachineRow, Presence};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [keeper] = args.as_slice() else {
        eprintln!("usage: fleet <computer that keeps the page>");
        return Ok(ExitCode::FAILURE);
    };

    let client = cmdop::connect()?;
    // All computers are asked at once; the rows keep the order of the list.
    let mut looks = Vec::new();
    for machine in client.machines_list().await? {
        looks.push(tokio::spawn(look(client.clone(), machine)));
    }
    let mut table = String::new();
    for look in looks {
        let row = look.await??;
        println!("{}", row.join("  "));
        // A computer's name is somebody's text: escape it before it becomes a page.
        let cells = row.iter().map(|cell| format!("<td>{}</td>", escape(cell)));
        table += &format!("<tr>{}</tr>\n", cells.collect::<String>());
    }
    let page = format!(
        "<!doctype html><meta charset=utf-8><title>My computers</title>\n<h1>My computers</h1>\n<table>\n{table}</table>\n"
    );

    let server = client.machine(keeper);
    let info = server.sys_info().await?;
    let home = info.home.ok_or("the computer did not name its home")?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let path = format!("{home}/cmdop-examples/fleet-{now}.html");
    let write = FsWriteArgs::new(path, page).create_only(true).mkdirs(true);
    let saved = server.fs_write(write).await?;
    println!("saved: {}", saved.path);

    let share = FsShareArgs::new(keeper, saved.path).expires(Lifetime::OneHour);
    let link = client.fs_share(share).await?;
    println!("open within an hour, signed in to CMDOP: {}", link.url);
    Ok(ExitCode::SUCCESS)
}

/// One row of the page: what a computer says about itself, or a word that says why it does not.
async fn look(client: Client, machine: MachineRow) -> Result<Vec<String>, cmdop::Error> {
    if machine.state != Presence::Online {
        return Ok(vec![machine.name, machine.state.to_string()]);
    }
    let info = match client.machine(&machine.id).sys_info().await {
        Ok(info) => info,
        Err(error) => {
            // An error without a code is no refusal, so the program ends with it.
            let Some(code) = error.code() else {
                return Err(error);
            };
            return Ok(vec![machine.name, code.to_string()]);
        }
    };
    let (free, all) = (gib(info.memory_available), gib(info.memory_total));
    let disks = info.disks.iter();
    let largest = disks.reduce(|a, b| if b.total > a.total { b } else { a });
    Ok(vec![
        machine.name,
        info.os_version.unwrap_or(info.os),
        format!("{} CPUs", info.cpus),
        format!("{free} of {all} memory free"),
        match largest {
            Some(disk) => format!("{} of {} disk free", gb(disk.available), gb(disk.total)),
            None => "no disk".to_owned(),
        },
    ])
}

fn gb(bytes: u64) -> String {
    format!("{} GB", bytes / 1_000_000_000)
}

fn gib(bytes: u64) -> String {
    format!("{} GiB", bytes >> 30)
}

fn escape(text: &str) -> String {
    // `&` goes first, or it would change the others.
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
