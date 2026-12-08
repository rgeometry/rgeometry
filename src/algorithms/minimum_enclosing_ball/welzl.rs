use std::cmp::Ordering;

use crate::data::Point;
use crate::{Error, Orientation, PolygonScalar};
use rand::SeedableRng;
use rand::rngs::SmallRng;
use rand::seq::SliceRandom;

pub fn minimum_enclosing_ball<T>(pts: &[Point<T>]) -> Result<Vec<Point<T>>, Error>
where
  T: PolygonScalar,
{
  if pts.is_empty() {
    return Err(Error::InsufficientVertices);
  }
  let mut pts = pts.to_vec();
  let mut rng = SmallRng::seed_from_u64(637);
  pts.shuffle(&mut rng);
  welzl(&pts, &mut Vec::new())
}

fn welzl<T>(pts: &[Point<T>], r: &mut Vec<Point<T>>) -> Result<Vec<Point<T>>, Error>
where
  T: PolygonScalar,
{
  let mut d = r.clone();
  if r.len() == 3 {
    return Ok(d);
  }

  for (i, p) in pts.iter().enumerate() {
    if !circle_containement(&d, p)? {
      r.push(p.clone());
      d = welzl(&pts[..i], r)?;
      r.pop();
    }
  }
  Ok(d)
}

pub(super) fn circle_containement<T>(circle: &[Point<T>], p: &Point<T>) -> Result<bool, Error>
where
  T: PolygonScalar,
{
  debug_assert!(circle.len() <= 3);
  Ok(match circle {
    [] => false,
    [a] => a == p,
    [a, b] => T::cmp_edge_normals_dot(&p.array, &a.array, &p.array, &b.array) != Ordering::Greater,
    [a, b, c, ..] => {
      let mut b = b;
      let mut c = c;
      match Point::orient(a, b, c) {
        Orientation::ClockWise => (b, c) = (c, b),
        Orientation::CounterClockWise => {}
        Orientation::CoLinear => return Err(Error::CoLinearViolation),
      }
      T::incircle(&a.array, &b.array, &c.array, &p.array) != Ordering::Less
    }
  })
}

#[cfg(test)]
mod tests {
  use super::super::naive::naive;
  use super::*;
  use rand::Rng;

  #[test]
  fn pointless() {
    let pts: Vec<Point<i64>> = vec![];
    assert!(minimum_enclosing_ball(&pts).is_err());
  }

  #[test]
  fn one_point() {
    let pts = vec![Point::new([1., 1.])];
    assert_eq!(minimum_enclosing_ball(&pts).unwrap(), pts);
  }

  #[test]
  fn duplicate() {
    let pts = vec![
      Point::new([1., 1.]),
      Point::new([1., 1.]),
      Point::new([1., 1.]),
    ];
    assert_eq!(
      minimum_enclosing_ball(&pts).unwrap(),
      vec![Point::new([1., 1.])]
    );
  }

  #[test]
  fn duplicate_two() {
    let pts = vec![
      Point::new([1., 1.]),
      Point::new([1., 1.]),
      Point::new([1., 1.]),
      Point::new([2., 2.]),
    ];
    let circle = minimum_enclosing_ball(&pts).unwrap();
    assert_eq!(circle.len(), 2);
    assert!(circle.contains(&Point::new([1., 1.])));
    assert!(circle.contains(&Point::new([2., 2.])));
  }

  #[test]
  fn line() {
    let pts = vec![
      Point::new([0., 1.]),
      Point::new([0., 2.]),
      Point::new([0., 3.]),
      Point::new([0., 4.]),
      Point::new([0., 5.]),
    ];
    let circle = minimum_enclosing_ball(&pts).unwrap();
    assert_eq!(circle.len(), 2);
    assert!(circle.contains(&Point::new([0., 1.])));
    assert!(circle.contains(&Point::new([0., 5.])));
  }

  #[test]
  fn diameter() {
    let pts = vec![
      Point::new([0., -100.]),
      Point::new([0., 100.]),
      Point::new([1., 0.]),
      Point::new([0., 4.]),
      Point::new([0., 5.]),
    ];
    let circle = minimum_enclosing_ball(&pts).unwrap();
    assert_eq!(circle.len(), 2);
    assert!(circle.contains(&Point::new([0., -100.])));
    assert!(circle.contains(&Point::new([0., 100.])));
  }

  #[test]
  fn obtuse() {
    let pts = vec![
      Point::new([0, 0]),
      Point::new([100, 0]),
      Point::new([50, -10]),
      Point::new([50, 60]),
    ];
    let circle = minimum_enclosing_ball(&pts).unwrap();
    assert_eq!(circle.len(), 3);
    assert!(circle.contains(&Point::new([0, 0])));
    assert!(circle.contains(&Point::new([100, 0])));
    assert!(circle.contains(&Point::new([50, 60])));
  }

  #[test]
  fn big_set() {
    let pts = vec![
      Point::new([256, 800]),
      Point::new([160, 816]),
      Point::new([112, 784]),
      Point::new([176, 768]),
      Point::new([224, 752]),
      Point::new([240, 704]),
      Point::new([288, 672]),
      Point::new([208, 656]),
      Point::new([192, 688]),
      Point::new([176, 720]),
      Point::new([128, 720]),
      Point::new([96, 720]),
      Point::new([144, 688]),
      Point::new([160, 640]),
      Point::new([128, 624]),
      Point::new([128, 656]),
      Point::new([96, 656]),
      Point::new([192, 820]),
      Point::new([192, 820]),
    ];
    let circle = minimum_enclosing_ball(&pts).unwrap();
    assert_eq!(circle.len(), 3);
    assert!(circle.contains(&Point::new([96, 656])));
    assert!(circle.contains(&Point::new([256, 800])));
    assert!(circle.contains(&Point::new([288, 672])));
  }

  fn circle_equality<T: PolygonScalar>(a: &[Point<T>], b: &[Point<T>]) -> bool {
    a.iter().all(|p| circle_containement(b, p).unwrap())
      && b.iter().all(|p| circle_containement(a, p).unwrap())
  }

  #[test]
  fn random_sets_against_naive() {
    let mut rng = SmallRng::seed_from_u64(637);
    for attempt in 0..100 {
      let point_set_size = rng.random_range(3..100);
      let pts: Vec<Point<i64>> = (0..point_set_size)
        .map(|_| Point::new([rng.random_range(-1000..1000), rng.random_range(-1000..1000)]))
        .collect();

      let circle = minimum_enclosing_ball(&pts).unwrap();
      let ground_truth = naive(&pts).unwrap();

      assert!(
        pts.iter().all(|p| circle_containement(&circle, p).unwrap()),
        "Circle does not contain every point at {attempt}"
      );

      assert!(
        circle_equality(&circle, &ground_truth),
        "minimum_enclosing_ball and naive disagree at {attempt}"
      );
    }
  }

  #[test]
  fn huge_input() {
    let mut rng = SmallRng::seed_from_u64(637);
    let pts: Vec<Point<i64>> = (0..100_000)
      .map(|_| Point::new([rng.random_range(-1000..1000), rng.random_range(-1000..1000)]))
      .collect();
    let circle = minimum_enclosing_ball(&pts).unwrap();
    assert!(
      pts.iter().all(|p| circle_containement(&circle, p).unwrap()),
      "Circle does not contain every point at huge input"
    );
  }
}
