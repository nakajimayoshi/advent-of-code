use std::{env, io::ErrorKind, path::PathBuf};

use reqwest::{StatusCode, header};
use tokio::fs;

const APP_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);

pub async fn get_puzzle_input(year: u16, day: u8) -> Result<String, Box<dyn std::error::Error>> {
    if year < 2015 {
        return Err(format!("year must be on or after 2015. Found: {year}").into());
    }

    let last_day = if year >= 2025 { 12 } else { 25 };
    if !(1..=last_day).contains(&day) {
        return Err(format!("day must be in 1..={last_day} for {year}. Found: {day}").into());
    }

    let path: PathBuf = ["inputs", &year.to_string(), &format!("{day:02}.txt")]
        .iter()
        .collect();

    match fs::read_to_string(&path).await {
        Ok(cached) => return Ok(cached),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }

    let session = env::var("AOC_SESSION")
        .map_err(|_| "AOC_SESSION not set (copy the `session` cookie from adventofcode.com)")?;

    let resp = reqwest::Client::new()
        .get(format!("https://adventofcode.com/{year}/day/{day}/input"))
        .header(header::COOKIE, format!("session={}", session.trim()))
        .header(header::USER_AGENT, APP_USER_AGENT)
        .send()
        .await?;

    match resp.status() {
        StatusCode::OK => {}
        StatusCode::NOT_FOUND => return Err(format!("{year} day {day} isn't unlocked yet").into()),
        StatusCode::BAD_REQUEST => return Err("session cookie missing or expired".into()),
        s => return Err(format!("unexpected status from AoC: {s}").into()),
    }
    let body = resp.text().await?;

    fs::create_dir_all(path.parent().expect("path has a parent")).await?;
    fs::write(&path, &body).await?;
    Ok(body)
}
