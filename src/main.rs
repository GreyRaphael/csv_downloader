use clap::Parser;
use chrono::{Local, NaiveDate};
use reqwest::blocking::Client;
use std::error::Error;
use std::fs::File;
use std::io::copy;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "Download two CSVs for a given date (defaults to today)")]
struct Args {
    /// Target date in YYYYMMDD or YYYY-MM-DD. If omitted, uses today's date.
    target_date: Option<String>,

    /// Base URL (default: http://myaddress)
    #[arg(short, long)]
    base: Option<String>,
}

fn parse_date(s: &str) -> Result<NaiveDate, Box<dyn Error>> {
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y%m%d") {
        return Ok(d);
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Ok(d);
    }
    Err("invalid date format — use YYYYMMDD or YYYY-MM-DD".into())
}

fn format_date(d: NaiveDate) -> String {
    d.format("%Y%m%d").to_string()
}

fn download_to(path: PathBuf, url: &str, client: &Client) -> Result<(), Box<dyn Error>> {
    println!("Downloading {} -> {}", url, path.display());
    let mut resp = client.get(url).send()?.error_for_status()?;
    let mut out = File::create(&path)?;
    copy(&mut resp, &mut out)?;
    println!("Saved {}", path.display());
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let base = args
        .base
        .unwrap_or_else(|| "http://10.17.30.84:21000/StockCombi".to_string())
        .trim_end_matches('/')
        .to_string();

    let date = match args.target_date {
        Some(s) => parse_date(&s)?,
        None => Local::now().date_naive(),
    };
    let ds = format_date(date);

    let pairs = [
        (format!("{}/i2_stockCombi_{}.csv", base, ds), format!("i2_stockCombi_{}.csv", ds)),
        (format!("{}/o32_stockCombi_{}.csv", base, ds), format!("o32_stockCombi_{}.csv", ds)),
    ];

    let client = Client::builder()
        .user_agent("csv_downloader/0.1")
        .build()?;

    let mut had_error = false;
    for (url, filename) in &pairs {
        if let Err(e) = download_to(PathBuf::from(filename), url, &client) {
            eprintln!("Error downloading {}: {}", url, e);
            had_error = true;
        }
    }

    if had_error {
        std::process::exit(1);
    }
    Ok(())
}
