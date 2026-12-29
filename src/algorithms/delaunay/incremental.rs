use crate::data::Point;
use crate::data::delaunay_dcel::{DelaunayDcel, FaceId, HalfEdgeId, VertexId};
use crate::{Error, PolygonScalar};
use std::cmp::Ordering;

/// Make edge e =  ab legal, where abp is a triangle and p is the point just inserted.
/// If ab gets flipped, the two edges now facing p, ad and db are checked.
fn legalize<T: PolygonScalar>(t: &mut DelaunayDcel<T>, e: HalfEdgeId, p: VertexId) {
  let twin = t.twin(e);
  if in_circle(t, twin, p) {
    let (ad, db) = (t.next(twin), t.prev(twin));
    t.flip(e);
    legalize(t, ad, p);
    legalize(t, db, p);
  }
}

/// Is p strictly inside the circle of the triangle that e belongs to?
/// For a ghost triangle, the "circle" is everything beyond its hull edge.
fn in_circle<T: PolygonScalar>(t: &DelaunayDcel<T>, e: HalfEdgeId, p: VertexId) -> bool {
  let p = t.point(p);

  // ghost triangle
  if t.is_external(t.face(e)) {
    return t.in_triangle(t.face(e), p);
  }

  // Real triangle
  let a = t.point(t.origin(e));
  let b = t.point(t.origin(t.next(e)));
  let c = t.point(t.origin(t.prev(e)));
  T::incircle(&a.array, &b.array, &c.array, &p.array) == Ordering::Greater
}

/// Reorder the points so that each one is close to the next one inserted
fn sort_nearby<T: PolygonScalar>(pts: &[Point<T>], indexes: &mut [usize], axis: usize) {
  if indexes.len() < 2 {
    return;
  }
  let mid = indexes.len() / 2;

  // Split around a pivot
  indexes.select_nth_unstable_by(mid, |&i, &j| {
    pts[i].array[axis].total_cmp(&pts[j].array[axis])
  });

  let (left, right) = indexes.split_at_mut(mid);
  sort_nearby(pts, left, 1 - axis);
  sort_nearby(pts, right, 1 - axis);
}

pub fn delaunay<T>(pts: &[Point<T>]) -> Result<Vec<[usize; 3]>, Error>
where
  T: PolygonScalar,
{
  let (t, point_ids) = delaunay_dcel(pts)?;
  Ok(
    t.triangles()
      .into_iter()
      .map(|corners| corners.map(|v| point_ids[v.0]))
      .collect(),
  )
}

/// The triangulation as a DCEL, and which point each vertex is
/// Vertex i is pts[point_ids[i]]
pub(crate) fn delaunay_dcel<T>(pts: &[Point<T>]) -> Result<(DelaunayDcel<T>, Vec<usize>), Error>
where
  T: PolygonScalar,
{
  if pts.len() < 3 {
    return Err(Error::InsufficientVertices);
  }

  // first triangle, plus a fake triangle outside each of its edges
  let mut c = 2;
  for p in 2..pts.len() {
    if !Point::orient(&pts[0], &pts[1], &pts[p]).is_colinear() {
      c = p;
      break;
    }
  }

  let mut t = DelaunayDcel::from_triangle([pts[0].clone(), pts[1].clone(), pts[c].clone()])?;

  // Point_ids are the vertex indexes
  let mut point_ids = vec![0, 1, c];
  let mut f = FaceId(0);

  // Put the points in a nice order for insertion
  let mut indexes: Vec<usize> = (0..pts.len()).collect();
  sort_nearby(pts, &mut indexes, 0);

  for i in indexes {
    let point = &pts[i];
    // Don't insert a point in the first triangle
    if i == 0 || i == 1 || i == c {
      continue;
    }

    // Find the triangle the point is in and split it
    f = t.locate(point, f);
    let p = t.split_face(f, point.clone())?;
    point_ids.push(i);

    // check the edges across from p
    for e in t.edges_across(p) {
      legalize(&mut t, e, p);
    }
  }

  Ok((t, point_ids))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::algorithms::delaunay::naive;
  use rand::rngs::SmallRng;
  use rand::{Rng, SeedableRng};

  fn sort_triangles(mut tris: Vec<[usize; 3]>) -> Vec<[usize; 3]> {
    for t in &mut tris {
      t.sort();
    }
    tris.sort();
    tris
  }

  #[test]
  fn matches_naive() {
    let mut rng = SmallRng::seed_from_u64(637);
    for _ in 0..100 {
      let n = rng.random_range(3..25);
      let pts: Vec<Point<i64>> = (0..n)
        .map(|_| {
          Point::new([
            rng.random_range(-1000000..1000000),
            rng.random_range(-1000000..1000000),
          ])
        })
        .collect();
      assert_eq!(
        sort_triangles(delaunay(&pts).unwrap()),
        sort_triangles(naive::delaunay(&pts))
      );
    }
  }

  #[test]
  fn one_triangle() {
    let pts = vec![Point::new([0, 0]), Point::new([1, 0]), Point::new([0, 1])];
    assert_eq!(
      sort_triangles(delaunay(&pts).unwrap()),
      sort_triangles(naive::delaunay(&pts))
    );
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
      sort_triangles(delaunay(&pts).unwrap()),
      sort_triangles(naive::delaunay(&pts))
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
    assert!(delaunay(&pts).is_err());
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
    assert_eq!(
      sort_triangles(delaunay(&pts).unwrap()),
      vec![[0, 1, 4], [1, 2, 4], [2, 3, 4]]
    );
  }
  #[test]
  fn duplicate_points() {
    let pts = vec![
      Point::new([0, 0]),
      Point::new([1, 0]),
      Point::new([0, 1]),
      Point::new([0, 1]),
    ];
    assert_eq!(delaunay(&pts), Err(Error::DuplicatePoints));
  }
}
