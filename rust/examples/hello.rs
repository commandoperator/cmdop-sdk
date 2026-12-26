#[tokio::main]
async fn main() -> Result<(), cmdop::Error> {
    let client = cmdop::connect()?;
    for machine in client.machines().await? {
        let info = client.machine(&machine.id).info().await?;
        println!("{} {} {} {}", info.name, info.state, info.os, info.arch);
    }
    Ok(())
}
