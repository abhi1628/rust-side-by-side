//! Lesson 15: threads. Real parallelism, with data races ruled out at compile time.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Instant;

const LIMIT: u32 = 300_000;

fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn count_primes(range: std::ops::Range<u32>) -> usize {
    range.filter(|&n| is_prime(n)).count()
}

/// Split 0..limit into `workers` chunks and count each chunk on its own thread.
/// `thread::scope` guarantees every thread finishes before the scope ends,
/// so the threads may borrow local data safely.
fn count_parallel(limit: u32, workers: u32) -> usize {
    let chunk = limit.div_ceil(workers);
    thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|i| {
                let start = i * chunk;
                let end = (start + chunk).min(limit);
                s.spawn(move || count_primes(start..end))
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("worker panicked")).sum()
    })
}

fn main() {
    let workers = thread::available_parallelism().map_or(4, |n| u32::try_from(n.get()).unwrap_or(4));

    let t = Instant::now();
    let single = count_primes(0..LIMIT);
    let single_time = t.elapsed();

    let t = Instant::now();
    let multi = count_parallel(LIMIT, workers);
    let multi_time = t.elapsed();

    println!("primes below {LIMIT}: {single}");
    println!("  1 thread : {single_time:>10.2?}");
    println!("  {workers} threads: {multi_time:>10.2?}  (same answer: {})", single == multi);

    // Shared mutable state: Arc (shared ownership across threads) + Mutex.
    let log = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<_> = (0..3)
        .map(|id| {
            let log = Arc::clone(&log);
            thread::spawn(move || {
                log.lock().expect("lock poisoned").push(format!("worker {id} done"));
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker panicked");
    }
    let mut lines = log.lock().expect("lock poisoned").clone();
    lines.sort();
    println!("log: {lines:?}");

    // For a plain counter, an atomic is simpler and faster than a Mutex.
    let hits = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    hits.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("atomic counter: {} (expected 40000)", hits.load(Ordering::Relaxed));

    // Channels: send results to a single receiver instead of sharing state.
    let (tx, rx) = mpsc::channel();
    for id in 0..3_u32 {
        let tx = tx.clone();
        thread::spawn(move || tx.send((id, count_primes(id * 1000..(id + 1) * 1000))));
    }
    drop(tx); // close our copy so the receiver loop knows when to stop
    let mut results: Vec<(u32, usize)> = rx.iter().collect();
    results.sort_unstable();
    println!("primes per thousand: {results:?}");
}
