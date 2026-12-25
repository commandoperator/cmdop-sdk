#[tokio::main]
async fn main() -> Result<(), cmdop::Error> {
    let client = cmdop::connect()?;
    let info = client.only_machine().sys().info().await?;
    println!("{} {} {}", info.os, info.arch, info.cpus);
    Ok(())
}
