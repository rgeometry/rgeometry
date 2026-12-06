use crate::PolygonScalar;
use crate::data::{Point, PolygonConvex};
use std::cmp::Ordering;

pub fn get_all_antipodal_pairs<T>(polygon: &PolygonConvex<T>) -> Vec<(Point<T>, Point<T>)>
where
  T: PolygonScalar,
{
  let pts: Vec<&Point<T>> = polygon
    .iter_boundary()
    .map(|vertex| vertex.point())
    .collect();
  let n = pts.len();

  let mut result = Vec::new();

  for i in 0..n {
    let p1 = &pts[i].array;
    let p2 = &pts[(i + 1) % n].array;
    let mut candidate = (i + 2) % n;
    for j in 0..n {
      if T::cmp_perp_edge_normal_slope(p1, p2, &pts[candidate].array, &pts[j].array)
        == Ordering::Greater
      {
        candidate = j
      }
    }

    for j in 0..n {
      if T::cmp_perp_edge_normal_slope(p1, p2, &pts[candidate].array, &pts[j].array)
        == Ordering::Equal
      {
        result.push((pts[i].clone(), pts[j].clone()));
        result.push((pts[(i + 1) % n].clone(), pts[j].clone()));
      }
    }
  }
  result
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::algorithms::convex_hull;
  use std::collections::HashSet;

  fn normalize_tuple((p1, p2): (Point<i64>, Point<i64>)) -> (Point<i64>, Point<i64>) {
    if p1.array <= p2.array {
      (p1, p2)
    } else {
      (p2, p1)
    }
  }

  #[test]
  fn regular_pointset() {
    let points: Vec<Point<i64>> = vec![
      Point { array: [320, 768] },
      Point { array: [224, 736] },
      Point { array: [256, 640] },
      Point { array: [352, 624] },
      Point { array: [400, 672] },
    ];
    let antipodal_pairs: [(Point<i64>, Point<i64>); 5] = [
      (Point { array: [224, 736] }, Point { array: [400, 672] }),
      (Point { array: [224, 736] }, Point { array: [352, 624] }),
      (Point { array: [256, 640] }, Point { array: [400, 672] }),
      (Point { array: [320, 768] }, Point { array: [352, 624] }),
      (Point { array: [256, 640] }, Point { array: [320, 768] }),
    ];
    let solution: HashSet<(Point<i64>, Point<i64>)> =
      antipodal_pairs.into_iter().map(normalize_tuple).collect();
    let algorithm = get_all_antipodal_pairs(&convex_hull(points).unwrap());
    let result: HashSet<(Point<i64>, Point<i64>)> =
      algorithm.into_iter().map(normalize_tuple).collect();
    assert_eq!(solution, result)
  }
  #[test]
  fn square() {
    let points: Vec<Point<i64>> = vec![
      Point { array: [0, 0] },
      Point { array: [1, 0] },
      Point { array: [1, 1] },
      Point { array: [0, 1] },
    ];
    let antipodal_pairs: [(Point<i64>, Point<i64>); 6] = [
      (Point { array: [0, 0] }, Point { array: [1, 1] }),
      (Point { array: [0, 0] }, Point { array: [0, 1] }),
      (Point { array: [0, 0] }, Point { array: [1, 0] }),
      (Point { array: [1, 0] }, Point { array: [0, 1] }),
      (Point { array: [1, 0] }, Point { array: [1, 1] }),
      (Point { array: [1, 1] }, Point { array: [0, 1] }),
    ];
    let solution: HashSet<(Point<i64>, Point<i64>)> =
      antipodal_pairs.into_iter().map(normalize_tuple).collect();
    let algorithm = get_all_antipodal_pairs(&convex_hull(points).unwrap());
    let result: HashSet<(Point<i64>, Point<i64>)> =
      algorithm.into_iter().map(normalize_tuple).collect();
    assert_eq!(solution, result)
  }

  #[test]
  fn big_triangle() {
    let points: Vec<Point<i64>> = vec![
      Point { array: [0, 0] },
      Point {
        array: [4_213_412_232, 0],
      },
      Point {
        array: [0, 4_212_342_341],
      },
    ];
    let antipodal_pairs: [(Point<i64>, Point<i64>); 3] = [
      (
        Point { array: [0, 0] },
        Point {
          array: [4_213_412_232, 0],
        },
      ),
      (
        Point { array: [0, 0] },
        Point {
          array: [0, 4_212_342_341],
        },
      ),
      (
        Point {
          array: [4_213_412_232, 0],
        },
        Point {
          array: [0, 4_212_342_341],
        },
      ),
    ];
    let solution: HashSet<(Point<i64>, Point<i64>)> =
      antipodal_pairs.into_iter().map(normalize_tuple).collect();
    let algorithm = get_all_antipodal_pairs(&convex_hull(points).unwrap());
    let result: HashSet<(Point<i64>, Point<i64>)> =
      algorithm.into_iter().map(normalize_tuple).collect();
    assert_eq!(solution, result)
  }
  #[test]
  fn quadrilateral() {
    let points: Vec<Point<i64>> = vec![
      Point { array: [-1, 0] },
      Point { array: [2, 0] },
      Point { array: [2, 2] },
      Point { array: [0, 3] },
    ];
    let antipodal_pairs: [(Point<i64>, Point<i64>); 4] = [
      (Point { array: [-1, 0] }, Point { array: [2, 0] }),
      (Point { array: [-1, 0] }, Point { array: [0, 3] }),
      (Point { array: [-1, 0] }, Point { array: [2, 2] }),
      (Point { array: [2, 0] }, Point { array: [0, 3] }),
    ];
    let solution: HashSet<(Point<i64>, Point<i64>)> =
      antipodal_pairs.into_iter().map(normalize_tuple).collect();
    let algorithm = get_all_antipodal_pairs(&convex_hull(points).unwrap());
    let result: HashSet<(Point<i64>, Point<i64>)> =
      algorithm.into_iter().map(normalize_tuple).collect();
    assert_eq!(solution, result)
  }
}
