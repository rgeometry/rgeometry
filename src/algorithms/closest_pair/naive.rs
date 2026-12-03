use crate::data::Point;
use crate::{Error, PolygonScalar};

pub fn closest_pair<T>(pts: &[Point<T>]) -> Result<(Point<T>, Point<T>), Error>
where
  T: PolygonScalar,
{
  let n = pts.len();
  if n < 2 {
    return Err(Error::InsufficientVertices);
  }

  let mut best = (0, 1);
  let mut winning_distance: T = pts[0].squared_euclidean_distance(&pts[1]);

  for i in 0..pts.len() {
    for j in (i + 1)..pts.len() {
      let dist: T = pts[i].squared_euclidean_distance(&pts[j]);
      if dist < winning_distance {
        best = (i, j);
        winning_distance = dist;
      }
    }
  }
  Ok((pts[best.0].clone(), pts[best.1].clone()))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn one_point() {
    let pts = vec![Point::new([12., 12.])];
    assert!(closest_pair(&pts).is_err());
  }

  #[test]
  fn duplicate() {
    let pts = vec![
      Point::new([12., 12.]),
      Point::new([12., 12.]),
      Point::new([45., 7.]),
      Point::new([19., 3.]),
    ];
    assert_eq!(
      closest_pair(&pts).unwrap(),
      (Point::new([12., 12.]), Point::new([12., 12.]))
    )
  }

  #[test]
  fn point_set() {
    let pts = vec![
      Point::new([12., 12.]),
      Point::new([1., 2.]),
      Point::new([45., 7.]),
      Point::new([19., 3.]),
    ];
    assert_eq!(
      closest_pair(&pts).unwrap(),
      (Point::new([12., 12.]), Point::new([19., 3.]))
    )
  }
}
