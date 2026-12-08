//! Lesson 16: async/await with Tokio. Thousands of waiting tasks, few threads.

use std::time::{Duration, Instant};

use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

#[derive(Debug)]
struct Response {
    url: String,
    status: u16,
    ms: u64,
}

/// Pretend to fetch a URL. `sleep` stands in for waiting on the network.
/// While this task sleeps, the runtime runs other tasks on the same thread.
async fn fetch(url: &str, ms: u64) -> Response {
    sleep(Duration::from_millis(ms)).await;
    let status = if url.ends_with("/missing") { 404 } else { 200 };
    Response { url: url.to_string(), status, ms }
}

const JOBS: [(&str, u64); 5] = [
    ("https://example.com/a", 300),
    ("https://example.com/b", 200),
    ("https://example.com/missing", 100),
    ("https://example.com/c", 250),
    ("https://example.com/d", 150),
];

#[tokio::main]
async fn main() {
    // One after another: total time is the sum.
    let t = Instant::now();
    for (url, ms) in JOBS {
        fetch(url, ms).await;
    }
    println!("sequential: {:>4} ms", t.elapsed().as_millis());

    // All at once: total time is roughly the slowest one.
    let t = Instant::now();
    let mut set = JoinSet::new();
    for (url, ms) in JOBS {
        set.spawn(fetch(url, ms));
    }
    let mut responses = Vec::new();
    while let Some(res) = set.join_next().await {
        responses.push(res.expect("task panicked"));
    }
    println!("concurrent: {:>4} ms", t.elapsed().as_millis());

    responses.sort_by_key(|r| r.ms);
    for r in &responses {
        println!("  {} {} ({} ms)", r.status, r.url, r.ms);
    }

    // Timeouts wrap any future.
    match timeout(Duration::from_millis(120), fetch("https://example.com/slow", 500)).await {
        Ok(r) => println!("slow request finished: {}", r.status),
        Err(_) => println!("slow request timed out after 120 ms"),
    }

    // select!: whichever finishes first wins, the other is cancelled.
    tokio::select! {
        r = fetch("https://mirror-1.example.com", 180) => println!("winner: {}", r.url),
        r = fetch("https://mirror-2.example.com", 90) => println!("winner: {}", r.url),
    }
}
