mod robot;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut bot = robot::Robot::new().await?;
    let rx = bot.start_streaming().await?;

    for frame in rx {
        println!(
            "Got frame: {:#?}, size {}, stride {}",
            frame.format,
            frame.buffer.len(),
            frame.stride,
        );
    }

    Ok(())
}
