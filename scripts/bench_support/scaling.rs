//! Common measurement for developer-run scaling checks. Each caller quadruples
//! its input; a quadratic implementation would need about 16x the time.
use std::time::{Duration, Instant};

pub fn median(mut run: impl FnMut()) -> Duration {
    run();
    let mut samples = [Duration::ZERO; 5];
    for elapsed in &mut samples {
        let start = Instant::now();
        run();
        *elapsed = start.elapsed();
    }
    samples.sort();
    samples[2]
}

pub fn check_growth(small: Duration, large: Duration) {
    let ratio = large.as_secs_f64() / small.as_secs_f64();
    println!("4x input: {small:?} -> {large:?} ({ratio:.1}x)");
    assert!(
        ratio < 9.0,
        "expected substantially less than quadratic growth"
    );
}
