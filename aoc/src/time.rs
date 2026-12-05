use std::hint::black_box;
use std::time::{Duration, Instant};

/// Time budget spent benchmarking in [`bench`].
const BENCH_BUDGET: Duration = Duration::from_secs(1);

/// Setting this environment variable (to anything) makes [`bench`] run `f`
/// exactly once, which is all that's needed when only the answers matter.
const NO_BENCH_ENV: &str = "AOC_NO_BENCH";

/// Benchmark `f` by running it repeatedly for approximately one second and
/// printing the average time per iteration. Returns the result of the first
/// (warm-up) run so the answer can still be printed.
///
/// Iterations run in batches that grow geometrically, so the timer overhead
/// stays negligible even for very fast functions. If the first run alone
/// already takes longer than the budget, no further runs are made and that
/// single run's time is reported.
pub fn bench<T>(label: &str, f: impl Fn() -> T) -> T {
    let start = Instant::now();
    let result = f(); // warm-up, and gives us the answer
    let first = start.elapsed();
    if first >= BENCH_BUDGET || std::env::var_os(NO_BENCH_ENV).is_some() {
        println!("{label}: {first:?} (1 run)");
        return result;
    }

    let mut iters: u32 = 0;
    let mut elapsed = Duration::ZERO;
    let mut batch: u32 = 1;

    while elapsed < BENCH_BUDGET {
        let start = Instant::now();
        for _ in 0..batch {
            black_box(f());
        }
        elapsed += start.elapsed();
        iters = iters.saturating_add(batch);

        // Aim to fill the remaining budget, but grow at most 2x per round so a
        // bad estimate can't blow far past the budget.
        let per_iter = elapsed.as_secs_f64() / f64::from(iters);
        let remaining = BENCH_BUDGET.saturating_sub(elapsed).as_secs_f64();
        let wanted = (remaining / per_iter.max(1e-9)) as u32;
        batch = wanted.clamp(1, batch.saturating_mul(2));
    }

    println!("{label}: {:?}/iter ({iters} runs)", elapsed / iters);
    result
}
