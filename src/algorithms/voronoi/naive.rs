use crate::PolygonScalar;
use crate::algorithms::delaunay::naive::delaunay;
use crate::data::{DelaunayDcel, FaceId, Point, Vector, VertexPosition, VoronoiDcel};

///! The corners of each cell, ccw. Slow, for testing
///! Includes the corners at infinity
///! Assumes no three sites on a line and
pub fn voronoi<T>(pts: &[Point<T>]) -> Vec<Vec<VertexPosition>>
where
  T: PolygonScalar + Into<f64>,
{
  // One bucket of corners per site
  let mut buckets = vec![vec![]; pts.len()];

  // Every three sites with no other site inside their circle, this uses naive delaunay
  for [a, b, c] in delaunay(pts) {
    let t = DelaunayDcel::from_triangle([pts[a].clone(), pts[b].clone(), pts[c].clone()]).unwrap();
    let corner = VoronoiDcel::circumcenter(&t, FaceId(0));
    buckets[a].push(VertexPosition::Finite(corner));
    buckets[b].push(VertexPosition::Finite(corner));
    buckets[c].push(VertexPosition::Finite(corner));
  }

  // The edges that go on forever
  for a in 0..pts.len() {
    for b in 0..pts.len() {
      // Are all the other sites on the left of a -> b?
      let on_the_hull = a != b
        && (0..pts.len())
          .filter(|&p| p != a && p != b)
          .all(|p| Point::orient(&pts[a], &pts[b], &pts[p]).is_ccw());

      // Then the edge between a and b goes off to the right
      // It's on the bisecting line of ab, so its direction is ab turned right
      if on_the_hull {
        let [ax, ay] = pts[a].to_float().array;
        let [bx, by] = pts[b].to_float().array;
        let (dx, dy) = (bx - ax, by - ay);
        let length = dx.hypot(dy);
        let direction = Vector([dy / length, -dx / length]);
        buckets[a].push(VertexPosition::Infinite(direction.clone()));
        buckets[b].push(VertexPosition::Infinite(direction));
      }
    }
  }

  // Put each bucket in ccw order around its site
  for (site, bucket) in pts.iter().zip(&mut buckets) {
    let site = site.to_float();
    // Where to look from the site to see the corner
    let towards = |corner: &VertexPosition| match corner {
      VertexPosition::Finite(point) => *point,
      VertexPosition::Infinite(direction) => site + direction,
    };
    bucket.sort_by(|p, q| site.ccw_cmp_around(&towards(p), &towards(q)));
  }
  buckets
}
