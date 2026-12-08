use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;
use minisearch::Index;
use searchd::{AppState, router};

/// Serve a minisearch index over HTTP.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Index file built with `minisearch index`
    #[arg(long, short, default_value = "index.json")]
    index: PathBuf,
    /// Address to listen on
    #[arg(long, short, default_value = "127.0.0.1:3000")]
    addr: SocketAddr,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let cli = Cli::parse();

    // Loading a big JSON file is blocking work, so keep it off the async threads.
    let path = cli.index.clone();
    let index =
        tokio::task::spawn_blocking(move || Index::load(&path)).await.expect("loader thread panicked")?;
    println!("loaded {} docs from {}", index.docs.len(), cli.index.display());

    let listener = tokio::net::TcpListener::bind(cli.addr).await?;
    println!("listening on http://{}", listener.local_addr()?);

    axum::serve(listener, router(AppState::new(index)))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            println!("\nshutting down");
        })
        .await
}
