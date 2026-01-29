use std::sync::Arc;

use clap::Parser;
use colored::Colorize;
use uf_fuzzer::{
    application::FuzzPaths,
    infrastructure::http::ReqwestHttpClient,
};

#[derive(Parser)]
#[command(name = "url-fuzzer")]
#[command(about = "Fuzz URLs to discover paths on a target domain")]
struct Cli {
    /// Target base URL (e.g. https://example.com)
    #[arg(short, long)]
    url: String,

    /// Path to the wordlist file
    #[arg(short, long)]
    wordlist: String,

    /// Number of concurrent requests
    #[arg(short, long, default_value_t = 20)]
    concurrency: usize,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let paths = match std::fs::read_to_string(&cli.wordlist) {
        Ok(content) => content
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(String::from)
            .collect::<Vec<_>>(),
        Err(e) => {
            eprintln!("{} failed to read wordlist: {}", "error:".red().bold(), e);
            std::process::exit(1);
        }
    };

    println!(
        "{} target={} paths={} concurrency={}",
        "starting fuzzer".cyan().bold(),
        cli.url,
        paths.len(),
        cli.concurrency
    );
    println!();

    let http_client = Arc::new(ReqwestHttpClient::new());
    let fuzz_paths = FuzzPaths::new(http_client);

    let results = fuzz_paths
        .execute(&cli.url, paths, cli.concurrency)
        .await;

    for result in &results {
        let status = result.status_code;
        let status_text = format!("[{}]", status);

        let colored_status = match status {
            301 => status_text.yellow().bold(),
            302 | 307 | 308 => status_text.yellow(),
            200 => status_text.green().bold(),
            403 => status_text.magenta(),
            404 => continue,
            _ => status_text.white(),
        };

        println!("{} {}", colored_status, result.url);
    }

    let total = results.len();
    let redirects = results.iter().filter(|r| r.is_redirect()).count();

    println!();
    println!(
        "{} total={} redirects(3xx)={}",
        "done".green().bold(),
        total,
        redirects
    );
}
