use tokio::runtime::Handle;

mod aoc_2025;
mod aoc_2026;
mod meta;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc_2026::day1::solution().await?;
    Ok(())
}
