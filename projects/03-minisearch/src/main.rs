use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use clap::{Parser, Subcommand};

use minisearch::{Index, snippet};

/// A small full-text search engine for folders of text and code.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build an index of every text/code file under DIR
    Index {
        dir: PathBuf,
        /// Where to write the index
        #[arg(long, short, default_value = "index.json")]
        output: PathBuf,
        /// Worker threads [default: number of CPUs]
        #[arg(long, short = 'j')]
        threads: Option<usize>,
    },
    /// Search an index
    Search {
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
        /// Index file to read
        #[arg(long, short, default_value = "index.json")]
        index: PathBuf,
        /// Number of results
        #[arg(long, short = 'n', default_value_t = 10)]
        limit: usize,
    },
}

fn run(cli: Cli) -> std::io::Result<()> {
    match cli.command {
        Command::Index { dir, output, threads } => {
            let threads =
                threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, usize::from));
            let start = Instant::now();
            let index = Index::build(&dir, threads)?;
            let built = start.elapsed();
            index.save(&output)?;
            println!(
                "Indexed {} files ({} distinct terms) in {:.2?} using {threads} threads -> {}",
                index.docs.len(),
                index.term_count(),
                built,
                output.display()
            );
        }
        Command::Search { query, index, limit } => {
            let index = Index::load(&index)?;
            let query = query.join(" ");
            let hits = index.search(&query, limit);
            if hits.is_empty() {
                println!("No results for {query:?}");
            }
            for (rank, hit) in hits.iter().enumerate() {
                println!("{:>2}. {:<7.3} {}", rank + 1, hit.score, hit.path);
                let text =
                    fs::read(index.root.join(&hit.path)).map(|b| String::from_utf8_lossy(&b).into_owned());
                if let Some(line) = text.ok().and_then(|t| snippet(&t, &query, 100)) {
                    println!("              {line}");
                }
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
