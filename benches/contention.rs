//! The verbs under contention, with a reporter installed: one thread up to
//! every core, all calling at once (dev/PLAN.md 11.1, D-105). Each figure is
//! the mean time of one call on one thread, so a flat row means the facade
//! adds no contention as threads are added. The reporter does nothing, so
//! what is measured is the facade, not a sink. Results: docs/PERFORMANCE.md.

use std::{
    hint::black_box,
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use define_err::{define_errors, Event, Kinds, Reporter, Severity};

define_errors! {
    namespace = "DB";

    pub enum DbError {
        #[code(1, help = "Raise pool.size.")]
        #[category(DeadlineExceeded)]
        Timeout { after_ms: u64 } => "query timed out after {after_ms} ms",
    }
}

struct NoOp;

impl Reporter for NoOp {
    fn receive(&self, event: &Event<'_>) {
        let _ = black_box(event.severity());
    }
}

static NO_OP: NoOp = NoOp;

/// 1, 2, 4, ... up to the core count, and the core count itself.
fn thread_counts() -> Vec<usize> {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let mut counts: Vec<usize> = (0..)
        .map(|shift| 1usize << shift)
        .take_while(|&n| n < cores)
        .collect();
    counts.push(cores);
    counts
}

/// Runs `call` `iters` times on each of `threads` threads, released together,
/// and returns the mean time one thread took.
fn run(threads: usize, iters: u64, call: fn()) -> Duration {
    let barrier = Barrier::new(threads);
    let total: Duration = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let _ = barrier.wait();
                    let start = Instant::now();
                    for _ in 0..iters {
                        call();
                    }
                    start.elapsed()
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .sum()
    });
    total / threads as u32
}

fn report_coded() {
    define_err::report(black_box(&DbError::Timeout { after_ms: 5 }));
}

fn notice() {
    define_err::notice(black_box("cache warmed"));
}

fn trigger() {
    define_err::trigger(Kinds::SECURITY, black_box("login throttled"));
}

fn warn_macro() {
    define_err::warn!("cache file is stale");
}

fn group(c: &mut Criterion, name: &str, call: fn()) {
    let mut group = c.benchmark_group(name);
    for threads in thread_counts() {
        group.bench_with_input(
            BenchmarkId::from_parameter(threads),
            &threads,
            |b, &threads| b.iter_custom(|iters| run(threads, iters, call)),
        );
    }
    group.finish();
}

fn contention(c: &mut Criterion) {
    define_err::set_reporter(&NO_OP).unwrap();
    warn_macro();
    group(c, "contended_report_delivered", report_coded);
    group(c, "contended_notice_delivered", notice);
    group(c, "contended_trigger_delivered", trigger);
    group(c, "contended_warn_macro_after_first", warn_macro);
    define_err::set_min_severity(Some(Severity::FATAL));
    group(c, "contended_report_filtered", report_coded);
    define_err::set_min_severity(None);
}

criterion_group!(benches, contention);
criterion_main!(benches);
