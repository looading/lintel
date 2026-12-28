//! Deterministic micro-benchmarks for the local UI metrics hot path.
//!
//! These numbers are not frame-time evidence; they compare framework overhead
//! between revisions on the same machine. Run with `--release`.
use std::time::{Duration, Instant};

use lintel::iced::ui_perf;

fn bench<F>(name: &str, iterations: u64, mut operation: F)
where
  F: FnMut(),
{
  for _ in 0..iterations / 10 {
    operation();
  }
  let start = Instant::now();
  for _ in 0..iterations {
    operation();
  }
  let elapsed = start.elapsed();
  let per_op = elapsed.as_nanos() as f64 / iterations as f64;
  println!("{name:<36} {per_op:>10.1} ns/op  total {elapsed:?}");
}

fn main() {
  ui_perf::set_enabled(true);
  ui_perf::reset();

  const ITERATIONS: u64 = 20_000;

  bench("record_update", ITERATIONS, || {
    ui_perf::record_update("bench::update", Duration::from_micros(25));
  });

  ui_perf::reset();
  bench("queue_depth_update", ITERATIONS, || {
    ui_perf::set_queue_depth("main_task_queue", 12);
  });

  ui_perf::reset();
  bench("counter_increment", ITERATIONS, || {
    ui_perf::increment_counter("bridge_bench");
  });

  // Drain in batches matching the bounded sample buffer, then aggregate.
  ui_perf::reset();
  let start = Instant::now();
  let batches = 20_u64;
  for _ in 0..batches {
    for _ in 0..4096 {
      ui_perf::record_view("bench::view", Duration::from_micros(40));
    }
    let snapshot = ui_perf::snapshot();
    std::hint::black_box(snapshot.entries.len());
  }
  let elapsed = start.elapsed();
  println!(
    "aggregate_4096_samples              {:>10.1} ms/batch  total {elapsed:?}",
    elapsed.as_secs_f64() * 1000.0 / batches as f64
  );

  ui_perf::set_enabled(false);
}
