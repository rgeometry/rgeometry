use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rgeometry::algorithms::delaunay;
use rgeometry::data::Point;
use std::time::Instant;

/// Benchmarks the Delaunay triangulation
fn main() {
  let mut rng = SmallRng::seed_from_u64(637);
  println!("Median time over 10 runs, in milliseconds (ms)");
  println!("{:>8} {:>10}", "n", "random");

  for exp in 4..=20 {
    let n = 2_usize.pow(exp);

    // Random points in a square
    let points: Vec<Point<i64>> = (0..n)
      .map(|_| {
        Point::new([
          rng.random_range(-1_000_000..1_000_000),
          rng.random_range(-1_000_000..1_000_000),
        ])
      })
      .collect();

    // Median of 10 runs
    let mut times: Vec<f64> = (0..10)
      .map(|_| {
        let start = Instant::now();
        std::hint::black_box(delaunay(&points)).unwrap();
        start.elapsed().as_secs_f64() * 1e3
      })
      .collect();

    times.sort_by(|a, b| a.total_cmp(b));
    println!("{n:>8} {:>10.2}", times[times.len() / 2]);
  }
}
