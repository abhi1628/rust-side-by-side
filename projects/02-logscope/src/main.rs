use std::fs::File;
use std::io::{self, BufReader};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

use logscope::{Stats, report};

/// Summarise web server access logs (Nginx/Apache "combined" format).
///
/// Reads files line by line, so memory stays flat no matter how big they are.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Log files to read. Use - (or nothing) for stdin.
    files: Vec<PathBuf>,

    /// How many top paths and clients to show
    #[arg(long, short = 'n', default_value_t = 5)]
    top: usize,

    /// Print the summary as JSON instead of a table
    #[arg(long)]
    json: bool,
}

fn run(cli: &Cli) -> io::Result<Stats> {
    let mut stats = Stats::default();
    if cli.files.is_empty() {
        stats.read_from(io::stdin().lock())?;
    }
    for path in &cli.files {
        if path.as_os_str() == "-" {
            stats.read_from(io::stdin().lock())?;
        } else {
            let file =
                File::open(path).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
            stats.read_from(BufReader::with_capacity(1 << 16, file))?;
        }
    }
    Ok(stats)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(stats) => {
            let summary = stats.summary(cli.top);
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&summary).expect("summary serializes"));
            } else {
                print!("{}", report::render(&summary));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
