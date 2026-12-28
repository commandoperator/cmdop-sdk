//! Send a source file to the strong computer, build it there, get a link to the result.
//!
//!     cargo run --bin build-elsewhere -- <computer> <file> <build command> <result file>
//!     for example: cargo run --bin build-elsewhere -- studio main.c "cc -O2 -o hello main.c" hello

use std::error::Error;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use cmdop::types::{ExecRunArgs, FsShareArgs, FsStatArgs, Lifetime};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [computer, source, command, result] = args.as_slice() else {
        eprintln!("usage: build-elsewhere <computer> <file> <build command> <result file>");
        return Ok(ExitCode::FAILURE);
    };
    let name = Path::new(source).file_name().ok_or("this is not a file")?;
    let name = name.display();

    let client = cmdop::connect()?;
    let server = client.machine(computer);
    let info = server.sys_info().await?;
    let home = info.home.ok_or("the computer did not name its home")?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let folder = format!("{home}/cmdop-examples/build-{now}");
    let target = format!("{folder}/{name}");
    server.upload_file(source, target).mkdirs(true).await?;
    println!("sent {name} to {folder}");

    let build = ExecRunArgs::new()
        .command(command)
        .cwd(&folder)
        .timeout_secs(600);
    let mut run = server.stream_with(build);
    while let Some(piece) = run.next().await {
        print!("{}", piece.data);
        // A piece may end in the middle of a line.
        std::io::stdout().flush()?;
    }
    let build = run.result().await?;
    if build.exit_code != Some(0) {
        println!("the build failed; its folder stays: {folder}");
        return Ok(ExitCode::FAILURE);
    }

    let file = FsStatArgs::new(format!("{folder}/{result}"));
    let built = server.fs_stat(file).await?;
    let (size, ms) = (built.size, build.duration_ms);
    println!("built {result}: {size} bytes in {ms} ms");

    let share = FsShareArgs::new(computer, built.path).expires(Lifetime::OneHour);
    let link = client.fs_share(share).await?;
    println!("download within an hour, signed in to CMDOP: {}", link.url);
    Ok(ExitCode::SUCCESS)
}
