use reqwest::blocking::Client;
use std::error::Error;
use std::time::Duration;

pub fn fetch_input(year: u32, day: u32) -> Result<String, Box<dyn Error>> {
    let session = crate::session::get_session_token()?;

    let client = Client::builder().timeout(Duration::from_secs(15)).build()?;

    let url = format!("https://adventofcode.com/{year}/day/{day}/input");

    let response = client
        .get(&url)
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", "AdventOfCode Rust Runner")
        .send()?
        .error_for_status()?;

    Ok(response.text()?)
}
