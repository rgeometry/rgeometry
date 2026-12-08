use std::cmp::Ordering;

use super::welzl::circle_containement;
use crate::data::Point;
use crate::{Error, PolygonScalar};

pub fn naive<T>(pts: &[Point<T>]) -> Result<Vec<Point<T>>, Error>
where
  T: PolygonScalar,
{
  if pts.is_empty() {
    return Err(Error::InsufficientVertices);
  }

  let mut pts = pts.to_vec();
  pts.sort();
  pts.dedup();

  let n = pts.len();

  if n == 1 {
    return Ok(vec![pts[0].clone()]);
  }

  if n == 2 {
    return Ok(vec![pts[0].clone(), pts[1].clone()]);
  }

  for (i, a) in pts.iter().enumerate() {
    for b in &pts[i + 1..] {
      let mut done = true;
      let circle = vec![a.clone(), b.clone()];
      for p in &pts {
        if !circle_containement(&circle, p)? {
          done = false;
          break;
        }
      }
      if done {
        return Ok(circle);
      }
    }
  }

  for (i, a) in pts.iter().enumerate() {
    for (j, b) in pts.iter().enumerate().skip(i + 1) {
      for c in &pts[j + 1..] {
        if filter_obtuse(a, b, c) {
          continue;
        }
        let mut done = true;
        let circle = vec![a.clone(), b.clone(), c.clone()];
        for p in &pts {
          if !circle_containement(&circle, p)? {
            done = false;
            break;
          }
        }
        if done {
          return Ok(circle);
        }
      }
    }
  }
  unreachable!("One of the above loops always returns")
}

fn filter_obtuse<T>(a: &Point<T>, b: &Point<T>, c: &Point<T>) -> bool
where
  T: PolygonScalar,
{
  T::cmp_edge_normals_dot(&a.array, &b.array, &a.array, &c.array) == Ordering::Less
    || T::cmp_edge_normals_dot(&b.array, &a.array, &b.array, &c.array) == Ordering::Less
    || T::cmp_edge_normals_dot(&c.array, &a.array, &c.array, &b.array) == Ordering::Less
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn pointless() {
    let pts: Vec<Point<i64>> = vec![];
    assert!(naive(&pts).is_err());
  }

  #[test]
  fn one_point() {
    let pts = vec![Point::new([1., 1.])];
    assert_eq!(naive(&pts).unwrap(), pts);
  }

  #[test]
  fn duplicate() {
    let pts = vec![
      Point::new([1., 1.]),
      Point::new([1., 1.]),
      Point::new([1., 1.]),
    ];
    assert_eq!(naive(&pts).unwrap(), vec![Point::new([1., 1.])]);
  }

  #[test]
  fn duplicate_two() {
    let pts = vec![
      Point::new([1., 1.]),
      Point::new([1., 1.]),
      Point::new([1., 1.]),
      Point::new([2., 2.]),
    ];
    let circle = naive(&pts).unwrap();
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
    let circle = naive(&pts).unwrap();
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
    let circle = naive(&pts).unwrap();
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
    let circle = naive(&pts).unwrap();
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
    let circle = naive(&pts).unwrap();
    assert_eq!(circle.len(), 3);
    assert!(circle.contains(&Point::new([96, 656])));
    assert!(circle.contains(&Point::new([256, 800])));
    assert!(circle.contains(&Point::new([288, 672])));
  }
}
