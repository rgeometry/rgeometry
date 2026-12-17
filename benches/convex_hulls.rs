//! This was partially generated with claude
//! It was trimmed to the bare bone essentials by a human
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rgeometry::algorithms::convex_hull::{chan, gift_wrapping, graham_scan, monotone_chain};
use rgeometry::data::Point;
use std::time::Instant;

fn main() {
  let mut rng = SmallRng::seed_from_u64(637);
  let algorithms = [
    graham_scan::convex_hull as fn(_) -> _,
    monotone_chain::convex_hull,
    chan::convex_hull,
    gift_wrapping::convex_hull,
  ];
  println!("Median time over 100 runs, in microseconds (µs)");
  println!(
    "{:>8} {:>14} {:>14} {:>14} {:>14}",
    "n", "graham_scan", "monotone_chain", "chan", "gift_wrapping"
  );
  for exp in 4..=16 {
    let n = 1 << exp;
    let mut times = vec![Vec::new(); algorithms.len()];

    for _ in 0..100 {
      let points: Vec<Point<i64>> = (0..n)
        .map(|_| {
          Point::new([
            rng.random_range(-1_000_000..1_000_000),
            rng.random_range(-1_000_000..1_000_000),
          ])
        })
        .collect();
      for (i, hull) in algorithms.iter().enumerate() {
        let input = points.clone();
        let start = Instant::now();
        std::hint::black_box(hull(input)).unwrap();
        times[i].push(start.elapsed().as_secs_f64() * 1e6);
      }
    }

    print!("{n:>8}");
    for t in &mut times {
      t.sort_by(|a, b| a.total_cmp(b));
      print!(" {:>14.1}", t[t.len() / 2]);
    }
    println!();
  }
}
