use crate::TotalOrd;
use crate::data::Point;
use crate::{Error, Orientation, PolygonScalar};
use std::cmp::Ordering;
//use std::collections::HashMap;

//for later:
//type Edges = HashMap<(usize, usize), usize>;

/// Vertex id for the made-up corner outside the hull.
const GHOST: usize = usize::MAX;

struct Tri {
  verts: [usize; 3],
}

/// A fake triangle is a hull edge plus GHOST. Return that edge, oriented so the
/// fake triangle's region (outside the hull) is on its left.
fn real_edge([a, b, c]: [usize; 3]) -> (usize, usize) {
  if a == GHOST {
    (b, c)
  } else if b == GHOST {
    (c, a)
  } else {
    (a, b)
  }
}

fn locate<T: PolygonScalar>(tris: &[Tri], pts: &[Point<T>], p: &Point<T>) -> usize {
  tris
    .iter()
    .position(|t| {
      if is_ghost(t) {
        let (u, v) = real_edge(t.verts);
        Point::orient(&pts[u], &pts[v], p) == Orientation::CounterClockWise
      } else {
        let [a, b, c] = t.verts;
        Point::orient(&pts[a], &pts[b], p) != Orientation::ClockWise
          && Point::orient(&pts[b], &pts[c], p) != Orientation::ClockWise
          && Point::orient(&pts[c], &pts[a], p) != Orientation::ClockWise
      }
    })
    .unwrap()
}

/// A fake triangle outside the hull.
fn is_ghost(t: &Tri) -> bool {
  t.verts.contains(&GHOST)
}

/// Is edge a-b legal? p and d are the points on either side of it.
///      p
///     / \
///    a---b
///     \ /
///      d
/// a-b is legal iff d is not inside the circle through a, b, p (same if you swap p and d).
/// (a, b, p) must be counterclockwise.
fn is_legal<T: PolygonScalar>(pts: &[Point<T>], a: usize, b: usize, p: usize, d: usize) -> bool {
  if d == GHOST {
    !in_circle(pts, [b, a, d], p) // d has no position, so test p against the other side
  } else {
    !in_circle(pts, [a, b, p], d)
  }
}

/// Index of the triangle with these corners
fn find_triangle(tris: &[Tri], [a, b, c]: [usize; 3]) -> usize {
  tris
    .iter()
    .position(|t| t.verts == [a, b, c] || t.verts == [b, c, a] || t.verts == [c, a, b])
    .unwrap()
}

/// Flip edge a-b to p-d.
///
///'''     before              after
///      p                   p
///     / \                 /|\
///    a---b               a | b
///     \ /                 \|/
///      d                   d
/// '''
fn flip(tris: &mut [Tri], a: usize, b: usize, p: usize, d: usize) {
  let t1 = find_triangle(tris, [a, b, p]);
  let t2 = find_triangle(tris, [b, a, d]);
  tris[t1].verts = [a, d, p];
  tris[t2].verts = [d, b, p];
}

/// Third corner of the triangle on the other side of edge a-b
fn vertex_across(tris: &[Tri], a: usize, b: usize) -> Option<usize> {
  tris.iter().find_map(|t| {
    let [c0, c1, c2] = t.verts;
    if (c0, c1) == (b, a) {
      Some(c2)
    } else if (c1, c2) == (b, a) {
      Some(c0)
    } else if (c2, c0) == (b, a) {
      Some(c1)
    } else {
      None
    }
  })
}

fn make_ccw<T: PolygonScalar>(
  pts: &[Point<T>],
  [a, b, c]: [usize; 3],
) -> Result<[usize; 3], Error> {
  match Point::orient(&pts[a], &pts[b], &pts[c]) {
    Orientation::CounterClockWise => Ok([a, b, c]),
    Orientation::ClockWise => Ok([a, c, b]),
    Orientation::CoLinear => Err(Error::CoLinearViolation),
  }
}

/// Make edge a-b legal, where (a, b, p) is a triangle and p is the point just inserted.
/// If a-b gets flipped, the two edges now facing p (a-d and d-b) are checked too.
fn legalize<T: PolygonScalar>(tris: &mut [Tri], pts: &[Point<T>], a: usize, b: usize, p: usize) {
  if let Some(d) = vertex_across(tris, a, b) {
    if !is_legal(pts, a, b, p, d) {
      flip(tris, a, b, p, d);
      legalize(tris, pts, a, d, p);
      legalize(tris, pts, d, b, p);
    }
  }
}

/// For q on the line through u and v: is q strictly between them?
fn strictly_between<T: PolygonScalar>(pts: &[Point<T>], u: usize, q: usize, v: usize) -> bool {
  let (u, q, v) = (&pts[u], &pts[q], &pts[v]);
  (u.total_cmp(q) == Ordering::Less && q.total_cmp(v) == Ordering::Less)
    || (v.total_cmp(q) == Ordering::Less && q.total_cmp(u) == Ordering::Less)
}

/// Is q strictly inside the circle of triangle tri?
/// For a fake triangle, the "circle" is everything beyond its edge.
fn in_circle<T: PolygonScalar>(pts: &[Point<T>], tri: [usize; 3], q: usize) -> bool {
  if tri.contains(&GHOST) {
    let (u, v) = real_edge(tri);
    match Point::orient(&pts[u], &pts[v], &pts[q]) {
      Orientation::CounterClockWise => true, // beyond the edge
      Orientation::ClockWise => false,       // inside the hull
      Orientation::CoLinear => strictly_between(pts, u, q, v), // on the edge itself
    }
  } else {
    let [a, b, c] = tri;
    T::incircle(&pts[a].array, &pts[b].array, &pts[c].array, &pts[q].array) == Ordering::Greater
  }
}

pub fn delaunay<T>(pts: &[Point<T>]) -> Result<Vec<[usize; 3]>, Error>
where
  T: PolygonScalar,
{
  if pts.len() < 3 {
    return Err(Error::InsufficientVertices);
  }

  let mut tris: Vec<Tri> = Vec::new();

  // first triangle, plus a fake triangle outside each of its edges
  let mut c = 2;
  for p in 2..pts.len() {
    if !Point::orient(&pts[0], &pts[1], &pts[p]).is_colinear() {
      c = p;
      break;
    }
  }
  let [a, b, c] = make_ccw(pts, [0, 1, c])?;
  tris.push(Tri { verts: [a, b, c] });
  tris.push(Tri {
    verts: [b, a, GHOST],
  }); // outside edge a-b
  tris.push(Tri {
    verts: [c, b, GHOST],
  }); // outside edge b-c
  tris.push(Tri {
    verts: [a, c, GHOST],
  }); // outside edge c-a

  for p in 0..pts.len() {
    let t = locate(&tris, pts, &pts[p]);
    let [c0, c1, c2] = tris[t].verts;

    // Don't insert a point in the first triangle
    if p == a || p == b || p == c {
      continue;
    }

    // Make a naive triangulation from inserting p
    // (if p is on an edge, the flat triangle gets flipped away by legalize)
    tris[t].verts = [c0, c1, p];
    tris.push(Tri { verts: [c1, c2, p] });
    tris.push(Tri { verts: [c2, c0, p] });

    // check the three old edges
    for (a, b) in [(c0, c1), (c1, c2), (c2, c0)] {
      legalize(&mut tris, pts, a, b, p);
    }
  }

  Ok(
    tris
      .into_iter()
      .filter(|t| !is_ghost(t))
      .map(|t| t.verts)
      .collect(),
  )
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
}
