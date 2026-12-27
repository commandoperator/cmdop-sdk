//! All your screens on one page. The pictures stay on this computer, in a new folder.
//!
//!     cargo run --bin screen-wall -- [folder]

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use cmdop::types::{MachineRow, Presence};
use cmdop::{Client, DecodedImage};

const STYLE: &str =
    "body{display:grid;grid-template-columns:repeat(auto-fill,minmax(24rem,1fr))}img{width:100%}";

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let folder = std::env::args().nth(1);
    let folder = PathBuf::from(folder.as_deref().unwrap_or("screen-wall"));
    if folder.exists() {
        eprintln!("{} is already there; name a new folder", folder.display());
        return Ok(ExitCode::FAILURE);
    }

    let client = cmdop::connect()?;
    let machines = client.machines_list().await?;
    // All screens are asked at once; the pictures keep the order of the machines.
    let mut looks = Vec::new();
    for machine in &machines {
        looks.push(tokio::spawn(look(client.clone(), machine.clone())));
    }
    let mut pictures = Vec::new();
    for look in looks {
        pictures.push(look.await??);
    }

    fs::create_dir_all(&folder)?;
    let mut page = format!(
        "<!doctype html><meta charset=utf-8><title>Screens</title><style>{STYLE}</style>\n"
    );
    for (number, (machine, picture)) in (1..).zip(machines.iter().zip(pictures)) {
        let name = &machine.name;
        let tile = match picture {
            Ok(image) => {
                // A number, not the computer's name: a name is somebody's text and no safe file name.
                let file = format!("{number}.png");
                fs::write(folder.join(&file), &image.bytes)?;
                println!("{name}: {file}, {}x{}", image.width, image.height);
                format!("<img src={file}>")
            }
            Err(why) => {
                println!("{name}: {why}");
                format!("<p>{}</p>", escape(&why))
            }
        };
        let caption = escape(name);
        page += &format!("<figure>{tile}<figcaption>{caption}</figcaption></figure>\n");
    }
    fs::write(folder.join("index.html"), page)?;
    println!("open {}/index.html", folder.display());
    Ok(ExitCode::SUCCESS)
}

/// The picture of one screen, or a word that says why there is none.
async fn look(
    client: Client,
    machine: MachineRow,
) -> Result<Result<DecodedImage, String>, cmdop::Error> {
    if machine.state != Presence::Online {
        return Ok(Err(machine.state.to_string()));
    }
    match client.machine(&machine.id).screenshot().await {
        Ok(screen) => Ok(Ok(screen.image)),
        Err(error) => match error.code() {
            // screen_locked, permission_missing, denied, or unknown_tool: no screen there
            Some(code) => Ok(Err(code.to_string())),
            // An error without a code is no refusal, so the program ends with it.
            None => Err(error),
        },
    }
}

fn escape(text: &str) -> String {
    // `&` goes first, or it would change the others.
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
