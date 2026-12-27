//! Put one file on several computers, each in ~/cmdop-examples.
//!
//!     cargo run --bin send-file -- <file> <computer> [<computer> ...]

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use cmdop::Machine;
use cmdop::types::FsWriteOut;

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (source, computers) = match args.as_slice() {
        [source, computers @ ..] if !computers.is_empty() => (Path::new(source), computers),
        _ => {
            eprintln!("usage: send-file <file> <computer> [<computer> ...]");
            return Ok(ExitCode::FAILURE);
        }
    };

    let client = cmdop::connect()?;
    let mut code = ExitCode::SUCCESS;
    for name in computers {
        match send(&client.machine(name), source).await {
            Ok(sent) => println!(
                "{name}: {}, {} bytes, checksum verified",
                sent.path, sent.size
            ),
            Err(error) => {
                code = ExitCode::FAILURE;
                println!("{name}: not sent");
                eprintln!("  {error}");
            }
        }
    }
    Ok(code)
}

async fn send(computer: &Machine, source: &Path) -> Result<FsWriteOut, Box<dyn Error>> {
    let file = source.file_name().ok_or("this is not a file")?;
    let info = computer.sys_info().await?;
    let home = info.home.ok_or("the computer did not name its home")?;
    let target = format!("{home}/cmdop-examples/{}", file.display());
    // The file is only created: when one is there already, it stays and the upload is refused.
    Ok(computer.upload_file(source, target).mkdirs(true).await?)
}
