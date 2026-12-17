use crate::data::Point;
use crate::{Orientation, PolygonScalar};
use std::cmp::Ordering;

pub fn delaunay<T>(pts: &[Point<T>]) -> Vec<[usize; 3]>
where
  T: PolygonScalar,
{
  let n = pts.len();
  let mut triangles = Vec::new();
  for i in 0..n {
    for j in i + 1..n {
      for k in j + 1..n {
        let [p1, p2, p3] = match Point::orient(&pts[i], &pts[j], &pts[k]) {
          Orientation::CounterClockWise => [i, j, k],
          Orientation::ClockWise => [i, k, j],
          Orientation::CoLinear => continue,
        };
        let mut local_delaunay = true;
        for q in pts {
          if T::incircle(&pts[p1].array, &pts[p2].array, &pts[p3].array, &q.array)
            == Ordering::Greater
          {
            local_delaunay = false;
            break;
          }
        }
        if local_delaunay {
          triangles.push([p1, p2, p3]);
        }
      }
    }
  }
  triangles
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn one_triangle() {
    let pts = vec![Point::new([0, 0]), Point::new([1, 0]), Point::new([0, 1])];
    assert_eq!(delaunay(&pts), vec![[0, 1, 2]]);
  }

  #[test]
  fn collinear_x_and_ys() {
    let pts = vec![
      Point::new([208, 784]), // 0
      Point::new([272, 752]), // 1
      Point::new([208, 752]), // 2
      Point::new([288, 784]), // 3
      Point::new([320, 720]), // 4
      Point::new([320, 784]), // 5
      Point::new([352, 720]), // 6
      Point::new([256, 720]), // 7
      Point::new([256, 688]), // 8
      Point::new([208, 720]), // 9
    ];
    assert_eq!(
      delaunay(&pts),
      vec![
        [0, 2, 1],
        [0, 1, 3],
        [1, 2, 7],
        [1, 5, 3],
        [1, 4, 5],
        [1, 7, 4],
        [2, 9, 7],
        [4, 6, 5],
        [4, 8, 6],
        [4, 7, 8],
        [7, 9, 8],
      ]
    );
  }

  #[test]
  fn points_on_a_line() {
    let pts = vec![
      Point::new([0, 0]),
      Point::new([1, 1]),
      Point::new([2, 2]),
      Point::new([3, 3]),
    ];
    assert!(delaunay(&pts).is_empty());
  }

  #[test]
  fn high_degree_vertex() {
    let pts = vec![
      Point::new([0, 0]),
      Point::new([1, 0]),
      Point::new([2, 0]),
      Point::new([3, 0]),
      Point::new([2, 2]),
    ];
    assert_eq!(delaunay(&pts), vec![[0, 1, 4], [1, 2, 4], [2, 3, 4]]);
  }
}
