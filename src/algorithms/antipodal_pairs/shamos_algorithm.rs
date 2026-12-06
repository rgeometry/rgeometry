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
  let mut i = n - 1;
  let mut j = 0;
  while T::cmp_perp_edge_normal_slope(
    &pts[i].array,
    &pts[(i + 1) % n].array,
    &pts[j].array,
    &pts[(j + 1) % n].array,
  ) == Ordering::Greater
  {
    j = (j + 1) % n;
  }

  let j0 = j;

  while j != 0 {
    i = (i + 1) % n;
    result.push((pts[i].clone(), pts[j].clone()));
    while T::cmp_perp_edge_normal_slope(
      &pts[i].array,
      &pts[(i + 1) % n].array,
      &pts[j].array,
      &pts[(j + 1) % n].array,
    ) == Ordering::Greater
    {
      j = (j + 1) % n;
      if i != j0 || j != 0 {
        result.push((pts[i].clone(), pts[j].clone()));
      } else {
        return result;
      }
    }
    if T::cmp_perp_edge_normal_slope(
      &pts[i].array,
      &pts[(i + 1) % n].array,
      &pts[j].array,
      &pts[(j + 1) % n].array,
    ) == Ordering::Equal
    {
      if i != j0 || j != n - 1 {
        result.push((pts[i].clone(), pts[(j + 1) % n].clone()));
      } else {
        result.push((pts[(i + 1) % n].clone(), pts[j].clone()));
        return result;
      }
    }
  }

  result
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::algorithms::antipodal_pairs::naive::get_all_antipodal_pairs as naive_get_all_antipodal_pairs;
  use crate::algorithms::convex_hull;
  use rand::Rng;
  use rand::SeedableRng;
  use rand::rngs::SmallRng;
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
    assert_eq!(algorithm.len(), antipodal_pairs.len());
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
    assert_eq!(algorithm.len(), antipodal_pairs.len());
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
    assert_eq!(algorithm.len(), antipodal_pairs.len());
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
    assert_eq!(algorithm.len(), antipodal_pairs.len());
    let result: HashSet<(Point<i64>, Point<i64>)> =
      algorithm.into_iter().map(normalize_tuple).collect();
    assert_eq!(solution, result)
  }

  #[test]
  fn random_sets_against_naive() {
    let mut rng = SmallRng::seed_from_u64(637);
    for attempt in 0..100 {
      let point_set_size = rng.random_range(3..1000);
      let pts: Vec<Point<i64>> = (0..point_set_size)
        .map(|_| Point::new([rng.random_range(-1000..1000), rng.random_range(-1000..1000)]))
        .collect();
      let Ok(hull) = convex_hull(pts) else {
        continue;
      };
      let shamos = get_all_antipodal_pairs(&hull);
      let length = shamos.len();
      let naive = naive_get_all_antipodal_pairs(&hull);
      let algorithm: HashSet<(Point<i64>, Point<i64>)> =
        shamos.into_iter().map(normalize_tuple).collect();
      let correct: HashSet<(Point<i64>, Point<i64>)> =
        naive.into_iter().map(normalize_tuple).collect();

      assert_eq!(length, algorithm.len(), "repeated pair at {attempt}");
      assert_eq!(algorithm, correct, "shamos and naive disagree at {attempt}")
    }
  }
}
