use super::naive::closest_pair as naive_closest_pair;

use crate::data::Point;
use crate::{Error, PolygonScalar};

fn square<T>(num: T) -> T
where
  T: PolygonScalar,
{
  num.clone() * num
}

fn upper_binary_search<T>(pts: &[Point<T>], p: &Point<T>, delta: &T) -> usize
where
  T: PolygonScalar,
{
  let mut lower_index = 0;
  let mut upper_index = pts.len();
  while lower_index < upper_index {
    let middle_index = (lower_index + upper_index) / 2;
    let middle = &pts[middle_index];
    let too_high = middle.y_coord() > p.y_coord()
      && square(middle.y_coord().clone() - p.y_coord().clone()) >= *delta;
    if too_high {
      upper_index = middle_index
    } else {
      lower_index = middle_index + 1
    }
  }
  lower_index
}

pub fn closest_pair<T>(pts: &[Point<T>]) -> Result<(Point<T>, Point<T>), Error>
where
  T: PolygonScalar,
{
  let mut sorted_points = pts.to_vec();
  sorted_points.sort();
  min_dist(&sorted_points)
}

fn min_dist<T>(pts: &[Point<T>]) -> Result<(Point<T>, Point<T>), Error>
where
  T: PolygonScalar,
{
  let n = pts.len();
  if n <= 3 {
    naive_closest_pair(pts.to_vec())
  } else {
    let median = pts.len() / 2;
    let median_x = pts[median].x_coord();
    let left_side = &pts[..median];
    let right_side = &pts[median..];

    let (left_candidate_p1, left_candidate_p2) = min_dist(left_side)?;
    let (right_candidate_p1, right_candidate_p2) = min_dist(right_side)?;

    let left_distance: T = left_candidate_p1.squared_euclidean_distance(&left_candidate_p2);
    let right_distance: T = right_candidate_p1.squared_euclidean_distance(&right_candidate_p2);

    let mut candidate_p1: Point<T>;
    let mut candidate_p2: Point<T>;
    let mut delta: T;

    if left_distance < right_distance {
      candidate_p1 = left_candidate_p1;
      candidate_p2 = left_candidate_p2;
      delta = left_distance;
    } else {
      candidate_p1 = right_candidate_p1;
      candidate_p2 = right_candidate_p2;
      delta = right_distance;
    }

    let band_left: Vec<Point<T>> = left_side
      .iter()
      .filter(|p| {
        let x_distance = p.x_coord().clone() - median_x.clone();
        square(x_distance) < delta
      })
      .cloned()
      .collect();
    let mut band_right: Vec<Point<T>> = right_side
      .iter()
      .filter(|p| {
        let x_distance = p.x_coord().clone() - median_x.clone();
        square(x_distance) < delta
      })
      .cloned()
      .collect();

    band_right.sort_by(|p, q| p.y_coord().partial_cmp(q.y_coord()).unwrap());
    for point in band_left {
      let highest = upper_binary_search(&band_right, &point, &delta);
      // 9 because defensive about colinearity
      for candidate in band_right[..highest].iter().rev().take(9) {
        let candidate_value = candidate.squared_euclidean_distance(&point);
        if candidate_value < delta {
          delta = candidate_value;
          candidate_p1 = point.clone();
          candidate_p2 = candidate.clone();
        }
      }
    }
    Ok((candidate_p1, candidate_p2))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use rand::Rng;
  use rand::SeedableRng;
  use rand::rngs::SmallRng;

  #[test]
  fn one_point() {
    let pts = vec![Point::new([12., 12.])];
    assert!(closest_pair(&pts).is_err());
  }

  #[test]
  fn duplicated() {
    let pts = vec![
      Point::new([12., 12.]),
      Point::new([12., 12.]),
      Point::new([1., 2.]),
      Point::new([45., 7.]),
      Point::new([19., 3.]),
    ];
    assert_eq!(
      closest_pair(&pts).unwrap(),
      (Point::new([12., 12.]), Point::new([12., 12.]))
    )
  }
  #[test]
  fn random_sets_against_naive() {
    let mut rng = SmallRng::seed_from_u64(637);
    for attempt in 0..100 {
      let point_set_size = rng.random_range(2..1000);
      let pts: Vec<Point<i64>> = (0..point_set_size)
        .map(|_| Point::new([rng.random_range(-1000..1000), rng.random_range(-1000..1000)]))
        .collect();
      let (p1, p2) = closest_pair(&pts).unwrap();
      let (naive1, naive2) = naive_closest_pair(pts.clone()).unwrap();

      assert_eq!(
        p1.squared_euclidean_distance::<i64>(&p2),
        naive1.squared_euclidean_distance::<i64>(&naive2),
        "Algorithm did not produce the same points as naive at {attempt}"
      );
    }
  }
}
