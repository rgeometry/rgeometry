//! A Voronoi diagram, the dual of a Delaunay triangulation
//!
//! Each site has a cell that represents the points closer to it
//! than to any other site.
//!
//! Vertices are rounded they are f64, i64 does not work yet
//! Because I can't convert it exactly to f64 without loss
//! Match cells to points where cell i is points i
//! If all the points are in a line it returns an error

use crate::PolygonScalar;
use crate::data::dcel::{Dcel, Face, FaceId, HalfEdgeId, Vertex, VertexId};
use crate::data::{DelaunayDcel, Point, Vector};

#[derive(Debug, Clone, PartialEq)]
/// Where a corner of a Voronoi cell is
pub enum VertexPosition {
  /// The circumcenter of a real triangle
  Finite(Point<f64>),
  /// At infinity, in this direction
  Infinite(Vector<f64, 2>),
}

/// A Voronoi diagram stored as a DCEL
/// Face i is the cell of the i-th input point
pub type VoronoiDcel = Dcel<VertexPosition>;

impl VoronoiDcel {
  /// The face past infinity, the dual of the ghost vertex
  pub const GHOST_FACE: FaceId = FaceId(usize::MAX);

  /// Where a vertex is
  pub fn position(&self, v: VertexId) -> &VertexPosition {
    &self.vertices[v.0].data
  }

  /// Every cell, as the half-edges around it ccw
  /// Cell i belongs to the i-th input point
  pub fn cells(&self) -> Vec<Vec<HalfEdgeId>> {
    (0..self.faces.len())
      .map(|i| self.cell(FaceId(i)))
      .collect()
  }

  /// The half-edges around a cell ccw
  pub fn cell(&self, f: FaceId) -> Vec<HalfEdgeId> {
    assert_ne!(f, Self::GHOST_FACE, "the outside isn't a cell");
    let start = self.faces[f.0].edge;
    let mut edges = vec![];
    let mut e = start;
    // A cell can't have more half-edges than the whole diagram
    // This is to safeguard against infinite loops
    for _ in 0..self.half_edges.len() {
      edges.push(e);
      e = self.next(e);
      if e == start {
        return edges;
      }
    }
    panic!("never got back to the start of {f:?}, are the links valid?");
  }

  /// Build the Voronoi from the Delaunay Triangulation
  /// The cell of Delaunay vertex i becomes face point_ids[i]
  pub(crate) fn from_delaunay<T>(t: &DelaunayDcel<T>, point_ids: &[usize]) -> VoronoiDcel
  where
    T: PolygonScalar + Into<f64>,
  {
    let mut half_edges = t.half_edges.clone();
    let mut faces = vec![Face::new(HalfEdgeId(0)); t.vertices.len()];

    // For each site
    for (site, &id) in t.vertices.iter().zip(point_ids) {
      let start = t.twin(site.edge);
      // Take it's first edge
      let mut e = start;
      // every edge arriving at the site, limited by the total amount of edge
      for _ in 0..t.half_edges.len() {
        // next edge ccw
        let next = t.prev(t.twin(e));
        half_edges[e.0].origin = VertexId(t.face(e).0);
        half_edges[e.0].next = next; // overwrite the old Delaunay next
        half_edges[next.0].prev = e;
        half_edges[e.0].face = FaceId(id);
        e = next;
        if e == start {
          break;
        }
      }
      // The new face with edge start
      faces[id] = Face::new(start);
    }

    // The half-edges pointing at the ghost become the sides of the ghost face
    // the outside of the diagram
    for i in 0..t.half_edges.len() {
      let e = HalfEdgeId(i);
      if t.destination(e) == DelaunayDcel::<T>::GHOST {
        let next = t.prev(t.twin(e));
        half_edges[e.0].origin = VertexId(t.face(e).0);
        half_edges[e.0].next = next;
        half_edges[next.0].prev = e;
        half_edges[e.0].face = Self::GHOST_FACE;
      }
    }

    // Each triangle becomes a vertex
    let mut vertices = vec![];
    for (i, triangle) in t.faces.iter().enumerate() {
      let f = FaceId(i);
      let position = if t.is_external(f) {
        VertexPosition::Infinite(Self::outward_direction(t, f))
      } else {
        VertexPosition::Finite(Self::circumcenter(t, f))
      };
      vertices.push(Vertex::new(position, triangle.edge));
    }

    Dcel {
      vertices,
      half_edges,
      faces,
    }
  }

  /// The point equally far from all three corners of a real triangle
  /// Rounded to f64, so it can be far off or infinite if the triangle is nearly flat
  pub(crate) fn circumcenter<T>(t: &DelaunayDcel<T>, f: FaceId) -> Point<f64>
  where
    T: PolygonScalar + Into<f64>,
  {
    let e = t.faces[f.0].edge;
    let [ax, ay] = t.point(t.origin(e)).to_float().array;
    let [bx, by] = t.point(t.origin(t.next(e))).to_float().array;
    let [cx, cy] = t.point(t.origin(t.prev(e))).to_float().array;

    // Move a to the origin
    let (bx, by) = (bx - ax, by - ay);
    let (cx, cy) = (cx - ax, cy - ay);

    // Shrink so the longest side is about 1, so squaring can't overflow
    let scale = bx.abs().max(by.abs()).max(cx.abs()).max(cy.abs());
    let (bx, by) = (bx / scale, by / scale);
    let (cx, cy) = (cx / scale, cy / scale);

    let b2 = bx * bx + by * by;
    let c2 = cx * cx + cy * cy;
    let d = 2.0 * (bx * cy - by * cx);

    let x = (cy * b2 - by * c2) / d;
    let y = (bx * c2 - cx * b2) / d;

    // Grow and move back
    Point::new([ax + x * scale, ay + y * scale])
  }

  /// The unit vector pointing straight out of the hull at a ghost triangle
  fn outward_direction<T>(t: &DelaunayDcel<T>, f: FaceId) -> Vector<f64, 2>
  where
    T: PolygonScalar + Into<f64>,
  {
    // The outside is on the left of this edge
    let e = t.hull_edge(f);
    let [ux, uy] = t.point(t.origin(e)).to_float().array;
    let [vx, vy] = t.point(t.destination(e)).to_float().array;
    let (dx, dy) = (vx - ux, vy - uy);
    let length = dx.hypot(dy);

    // Direction of edge
    Vector([-dy / length, dx / length])
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Error;
  use crate::algorithms::voronoi::from_delaunay::voronoi;
  use crate::algorithms::voronoi::naive;
  use rand::rngs::SmallRng;
  use rand::{Rng, SeedableRng};

  #[test]
  fn circumcenter_on_a_side() {
    let t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([1, 0]), Point::new([0, 1])])
        .unwrap();
    assert_eq!(
      VoronoiDcel::circumcenter(&t, FaceId(0)),
      Point::new([0.5, 0.5])
    );
  }

  #[test]
  fn circumcenter_inside() {
    let t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([2, 0]), Point::new([1, 2])])
        .unwrap();
    assert_eq!(
      VoronoiDcel::circumcenter(&t, FaceId(0)),
      Point::new([1.0, 0.75])
    );
  }

  #[test]
  fn circumcenter_of_a_huge_triangle() {
    let t = DelaunayDcel::from_triangle([
      Point::new([0.0, 0.0]),
      Point::new([2e150, 0.0]),
      Point::new([0.0, 2e150]),
    ])
    .unwrap();
    assert_eq!(
      VoronoiDcel::circumcenter(&t, FaceId(0)),
      Point::new([1e150, 1e150])
    );
  }

  #[test]
  fn circumcenter_clockwise() {
    let t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([0, 4]), Point::new([2, 1])])
        .unwrap();
    assert_eq!(
      VoronoiDcel::circumcenter(&t, FaceId(0)),
      Point::new([0.25, 2.0])
    );
  }

  #[test]
  fn circumcenter_outside() {
    let t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([8, 0]), Point::new([4, 2])])
        .unwrap();
    assert_eq!(
      VoronoiDcel::circumcenter(&t, FaceId(0)),
      Point::new([4.0, -3.0])
    );
  }

  /// Are two corners the same? f64 math is slightly off, so close enough counts
  fn same(p: &VertexPosition, q: &VertexPosition) -> bool {
    let (p, q) = match (p, q) {
      (VertexPosition::Finite(p), VertexPosition::Finite(q)) => (p.array, q.array),
      (VertexPosition::Infinite(p), VertexPosition::Infinite(q)) => (p.0, q.0),
      _ => return false,
    };
    (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-6
  }

  /// Check that every cell has these corners, in this ccw order
  fn check_cells(pts: &[Point<f64>], expected: &[Vec<VertexPosition>]) {
    let v = voronoi(pts).unwrap();
    v.assert_valid_dcel();

    for (i, expected) in expected.iter().enumerate() {
      // The corners of cell i, ccw
      let mut corners: Vec<&VertexPosition> = v
        .cell(FaceId(i))
        .into_iter()
        .map(|e| v.position(v.origin(e)))
        .collect();

      // Start at the same corner as expected
      let start = corners.iter().position(|p| same(p, &expected[0])).unwrap();
      corners.rotate_left(start);

      // Four sites on a circle give the same corner twice in a row, keep one
      corners.dedup_by(|p, q| same(p, q));
      if corners.len() > 1 && same(corners[0], corners[corners.len() - 1]) {
        corners.pop();
      }

      assert_eq!(corners.len(), expected.len(), "cell {i}: {corners:?}");
      assert!(
        corners.iter().zip(expected).all(|(p, q)| same(p, q)),
        "cell {i}: {corners:?}"
      );
    }
  }

  #[test]
  fn matches_naive() {
    let mut rng = SmallRng::seed_from_u64(637);
    for _ in 0..100 {
      let pts: Vec<Point<f64>> = (0..20)
        .map(|_| Point::new([rng.random_range(0.0..100.0), rng.random_range(0.0..100.0)]))
        .collect();
      check_cells(&pts, &naive::voronoi(&pts));
    }
  }

  /// Check that the diagram has exactly these corners, and these directions going out
  fn check_corners(pts: &[[i32; 2]], corners: &[[f64; 2]], directions: &[[f64; 2]]) {
    let pts: Vec<Point<i32>> = pts.iter().map(|&p| Point::new(p)).collect();
    let v = voronoi(&pts).unwrap();
    v.assert_valid_dcel();

    let mut expected = vec![];
    for &corner in corners {
      expected.push(VertexPosition::Finite(Point::new(corner)));
    }
    for &direction in directions {
      expected.push(VertexPosition::Infinite(Vector(direction)));
    }

    // Nothing extra, and nothing missing
    for vertex in &v.vertices {
      assert!(
        expected.iter().any(|p| same(p, &vertex.data)),
        "extra {vertex:?}"
      );
    }
    for p in &expected {
      assert!(
        v.vertices.iter().any(|vertex| same(p, &vertex.data)),
        "missing {p:?}"
      );
    }
  }

  #[test]
  /// Sites on the same line and on the same circle
  fn grid() {
    check_corners(
      &[
        [192, 704],
        [192, 736],
        [192, 768],
        [224, 704],
        [224, 736],
        [224, 768],
        [256, 704],
        [256, 736],
        [256, 768],
      ],
      &[
        [208.0, 720.0],
        [240.0, 720.0],
        [240.0, 752.0],
        [208.0, 752.0],
      ],
      &[[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]],
    );
  }

  #[test]
  /// A row of sites with one above it, so every triangle shares the top site
  fn one_above_a_row() {
    let (a, b) = (10_f64.sqrt(), 17_f64.sqrt());
    check_corners(
      &[
        [128, 640],
        [192, 640],
        [256, 640],
        [320, 640],
        [384, 640],
        [448, 640],
        [512, 640],
        [576, 640],
        [320, 704],
      ],
      &[
        [160.0, 864.0],
        [224.0, 736.0],
        [288.0, 672.0],
        [352.0, 672.0],
        [416.0, 736.0],
        [480.0, 864.0],
        [544.0, 1056.0],
      ],
      // Straight down, then out from the two slanted sides
      &[[0.0, -1.0], [-1.0 / a, 3.0 / a], [1.0 / b, 4.0 / b]],
    );
  }

  #[test]
  /// The diagram would be parallel lines with no corners, which isn't supported
  fn sites_on_a_line() {
    let pts = [[128, 640], [192, 640], [256, 640], [320, 640]].map(Point::new);
    assert_eq!(voronoi(&pts).unwrap_err(), Error::CoLinearViolation);
  }

  #[test]
  fn cells_are_in_order() {
    let pts = [[0, 0], [2, 0], [2, 2], [0, 2], [1, 1]].map(Point::new);
    let v = voronoi(&pts).unwrap();

    let cells = v.cells();
    assert_eq!(cells.len(), 5);
    for (i, cell) in cells.iter().enumerate() {
      assert_eq!(*cell, v.cell(FaceId(i)));
    }
  }
}
