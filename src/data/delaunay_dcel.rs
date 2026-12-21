use crate::data::{Point, PointLocation, TriangleView};
use crate::{Error, Orientation, PolygonScalar};

//Structures-------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Identifies a vertex
pub struct VertexId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Identifies a half-edge, a directed edge
pub struct HalfEdgeId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Identifies a face. A face is a real triangle or a ghost triangle
pub struct FaceId(pub(crate) usize);

#[derive(Debug, Clone)]
struct Vertex<T> {
  point: Point<T>,
  edge: HalfEdgeId,
}

#[derive(Debug, Clone, Copy)]
struct HalfEdge {
  origin: VertexId,
  twin: HalfEdgeId,
  next: HalfEdgeId,
  prev: HalfEdgeId,
  face: FaceId,
}

#[derive(Debug, Clone, Copy)]
struct Face {
  edge: HalfEdgeId,
}

#[derive(Debug, Clone)]
/// A Delaunay triangulation stored as a DCEL
/// Ghost triangles surround the outside
pub struct DelaunayDcel<T> {
  vertices: Vec<Vertex<T>>,
  half_edges: Vec<HalfEdge>,
  faces: Vec<Face>,
}

//Implementations---------------------------------------------------------

impl<T> Vertex<T> {
  fn new(point: Point<T>, edge: HalfEdgeId) -> Vertex<T> {
    Vertex { point, edge }
  }
}

impl HalfEdge {
  fn new(
    origin: VertexId,
    twin: HalfEdgeId,
    next: HalfEdgeId,
    prev: HalfEdgeId,
    face: FaceId,
  ) -> HalfEdge {
    HalfEdge {
      origin,
      twin,
      next,
      prev,
      face,
    }
  }
}

impl Face {
  fn new(edge: HalfEdgeId) -> Face {
    Face { edge }
  }
}

//DCEL Implementation---------------------------------------------------

/// ```text
///             c
///            / \
///           /   \
///          /     \
///         /       \
///        a ------- b
///            
/// ```
impl<T> DelaunayDcel<T> {
  /// A made-up vertex outside the hull at infinity
  pub const GHOST: VertexId = VertexId(usize::MAX);

  ///Build a DCEL from a single triangle, with ghost triangles handling externals
  pub fn from_triangle(pts: [Point<T>; 3]) -> Result<DelaunayDcel<T>, Error>
  where
    T: PolygonScalar,
  {
    let (b, c) = match Point::orient(&pts[0], &pts[1], &pts[2]) {
      Orientation::CounterClockWise => (VertexId(1), VertexId(2)),
      Orientation::ClockWise => (VertexId(2), VertexId(1)),
      Orientation::CoLinear => return Err(Error::CoLinearViolation),
    };
    let (a, g) = (VertexId(0), Self::GHOST);

    let (ab, bc, ca) = (HalfEdgeId(0), HalfEdgeId(1), HalfEdgeId(2));
    // ghost triangle outside ab
    let (ba, ag, gb) = (HalfEdgeId(3), HalfEdgeId(4), HalfEdgeId(5));
    // ghost triangle outside bc
    let (cb, bg, gc) = (HalfEdgeId(6), HalfEdgeId(7), HalfEdgeId(8));
    // ghost triangle outside ca
    let (ac, cg, ga) = (HalfEdgeId(9), HalfEdgeId(10), HalfEdgeId(11));
    let (abc, bag, cbg, acg) = (FaceId(0), FaceId(1), FaceId(2), FaceId(3));

    let mut vertices = Vec::from(pts.map(|point| Vertex::new(point, ab)));
    vertices[b.0].edge = bc;
    vertices[c.0].edge = ca;

    Ok(DelaunayDcel {
      vertices,
      half_edges: vec![
        // HalfEdge::new(origin, twin, next, prev, face)
        HalfEdge::new(a, ba, bc, ca, abc), // ab
        HalfEdge::new(b, cb, ca, ab, abc), // bc
        HalfEdge::new(c, ac, ab, bc, abc), // ca
        HalfEdge::new(b, ab, ag, gb, bag), // ba
        HalfEdge::new(a, ga, gb, ba, bag), // ag
        HalfEdge::new(g, bg, ba, ag, bag), // gb
        HalfEdge::new(c, bc, bg, gc, cbg), // cb
        HalfEdge::new(b, gb, gc, cb, cbg), // bg
        HalfEdge::new(g, cg, cb, bg, cbg), // gc
        HalfEdge::new(a, ca, cg, ga, acg), // ac
        HalfEdge::new(c, gc, ga, ac, acg), // cg
        HalfEdge::new(g, ag, ac, cg, acg), // ga
      ],
      faces: vec![Face::new(ab), Face::new(ba), Face::new(cb), Face::new(ac)],
    })
  }

  //Getters -----------------------------------------------------------

  /// The vertex the half-edge starts at. Can be a ghost vertex
  /// Ghost vertices are at infinity
  pub fn origin(&self, e: HalfEdgeId) -> VertexId {
    self.half_edges[e.0].origin
  }

  /// The same edge in the other direction
  pub fn twin(&self, e: HalfEdgeId) -> HalfEdgeId {
    self.half_edges[e.0].twin
  }

  /// The next half-edge ccw around the same face
  pub fn next(&self, e: HalfEdgeId) -> HalfEdgeId {
    self.half_edges[e.0].next
  }

  /// The previous half-edge ccw around the same face
  pub fn prev(&self, e: HalfEdgeId) -> HalfEdgeId {
    self.half_edges[e.0].prev
  }

  /// The face the half-edge belongs to
  pub fn face(&self, e: HalfEdgeId) -> FaceId {
    self.half_edges[e.0].face
  }

  /// The vertex the half-edge ends at. Can be a ghost vertex
  /// Ghost vertices are at infinity
  pub fn destination(&self, e: HalfEdgeId) -> VertexId {
    self.origin(self.twin(e))
  }

  /// The position of a vertex. Panics if it's a ghost vertex
  pub fn point(&self, v: VertexId) -> &Point<T> {
    assert_ne!(v, Self::GHOST, "the ghost vertex has no point");
    &self.vertices[v.0].point
  }

  /// The real triangles, each as its three corners
  pub fn triangles(&self) -> Vec<[VertexId; 3]> {
    (0..self.faces.len())
      .map(FaceId)
      .filter(|&f| !self.is_external(f))
      .map(|f| {
        let e = self.faces[f.0].edge;
        [
          self.origin(e),
          self.origin(self.next(e)),
          self.origin(self.prev(e)),
        ]
      })
      .collect()
  }

  /// The real edge of a ghost triangle, the one that doesn't touch the ghost vertex
  fn hull_edge(&self, f: FaceId) -> HalfEdgeId {
    let e = self.faces[f.0].edge;
    [e, self.next(e), self.prev(e)]
      .into_iter()
      .find(|&e| self.origin(e) != Self::GHOST && self.destination(e) != Self::GHOST)
      .unwrap()
  }

  //Searching -----------------------------------------------------------

  /// Is the point inside the triangle?
  /// If it's an exterior triangle, is it outside the hull?
  pub fn in_triangle(&self, f: FaceId, point: &Point<T>) -> bool
  where
    T: PolygonScalar,
  {
    let e = self.faces[f.0].edge;
    let edges = [e, self.next(e), self.prev(e)];

    if self.is_external(f) {
      let hull = self.hull_edge(f);
      let (u, v) = (
        self.point(self.origin(hull)),
        self.point(self.destination(hull)),
      );
      return Point::orient(u, v, point).is_ccw();
    }

    let corners = edges.map(|e| self.point(self.origin(e)));
    TriangleView::new_unchecked(corners).locate(point) != PointLocation::Outside
  }

  /// An edge of the triangle that the point is on the far side of
  fn edge_towards(&self, f: FaceId, point: &Point<T>) -> HalfEdgeId
  where
    T: PolygonScalar,
  {
    // outside the hull
    if self.is_external(f) {
      return self.hull_edge(f);
    }
    // return the first edge to point is on the right of
    let e = self.faces[f.0].edge;
    for edge in [e, self.next(e), self.prev(e)] {
      let u = self.point(self.origin(edge));
      let v = self.point(self.destination(edge));
      if Point::orient(u, v, point).is_cw() {
        return edge;
      }
    }
    unreachable!("the point isn't in the triangle so it must be on the right of some edge")
  }

  /// Walk from triangle to triangle until we reach the one with the point in it
  /// Triangulation must be Delaunay or it goes in circles
  pub fn locate(&self, point: &Point<T>, start: FaceId) -> FaceId
  where
    T: PolygonScalar,
  {
    let mut f = start;
    // the walk can't visit more triangles than there are
    // Still walks optimally, safer than a while
    for _ in 0..=self.faces.len() {
      if self.in_triangle(f, point) {
        return f;
      }
      let e = self.edge_towards(f, point);
      f = self.face(self.twin(e));
    }
    panic!("locate went in a circle, is the triangulation Delaunay?");
  }

  //Validation -------------------------------------------------------
  #[track_caller]
  /// Check that the triangulation is valid, doesn't check Delaunay
  pub fn assert_valid(&self)
  where
    T: PolygonScalar,
  {
    //Every faces edge agrees that it is on that face
    for (i, face) in self.faces.iter().enumerate() {
      assert_eq!(self.face(face.edge), FaceId(i), "edge of face {i}");
    }

    //Internal faces are CCW
    for i in 0..self.faces.len() {
      if !self.is_external(FaceId(i)) {
        assert!(self.is_ccw(FaceId(i)), "Internal face {i} goes clockwise");
      }
    }

    //Every half-edge]s origin agrees that it is on that half-edge
    for (i, vertex) in self.vertices.iter().enumerate() {
      assert_eq!(self.origin(vertex.edge), VertexId(i), "edge of vertex {i}");
    }
    for i in 0..self.half_edges.len() {
      let e = HalfEdgeId(i);

      //Half-edge properties
      assert_ne!(self.twin(e), e, "{e:?} is its own twin");
      assert_eq!(self.twin(self.twin(e)), e, "twin of twin of {e:?}");
      assert_eq!(self.next(self.prev(e)), e, "next of prev of {e:?}");
      assert_eq!(self.prev(self.next(e)), e, "prev of next of {e:?}");
      assert_ne!(
        self.origin(e),
        self.destination(e),
        "{e:?} starts and ends at the same vertex"
      );
      assert_eq!(
        self.origin(self.next(e)),
        self.destination(e),
        "{e:?} and the edge after it aren't connected"
      );
      assert_eq!(
        self.face(self.next(e)),
        self.face(e),
        "{e:?} and its next have different faces"
      );
      // Going around three times should bring you back to the start
      assert_eq!(
        self.next(self.next(self.next(e))),
        e,
        "{e:?} isn't in a triangle"
      );
    }

    //The triangulation is convex
    for i in 0..self.faces.len() {
      if self.is_external(FaceId(i)) {
        let edge = self.hull_edge(FaceId(i));
        let next_edge = self.next(self.twin(self.next(edge)));

        let u = self.point(self.origin(edge));
        let v = self.point(self.destination(edge));
        let w = self.point(self.destination(next_edge));
        assert!(!Point::orient(u, v, w).is_ccw(), "the hull has a dent");
      }
    }
  }

  //Building bits -----------------------------------------------------

  /// Flip an edge
  ///
  /// The straight line from p to q has to cross the edge a-b.
  ///
  /// ```text
  ///      before            after
  ///        p                 p
  ///       / \               /|\
  ///      / e \             / | \
  ///     a --> b           a  e  b
  ///      \ f /             \ ^ /
  ///       \ /               \|/
  ///        q                 q
  /// ```
  ///
  pub(crate) fn flip(&mut self, e: HalfEdgeId)
  where
    T: PolygonScalar,
  {
    let f = self.twin(e);
    // before: e is half-edge ab in abp and f is half-edge ba in baq
    let (bp, pa) = (self.next(e), self.prev(e));
    let (aq, qb) = (self.next(f), self.prev(f));
    let (e_face, f_face) = (self.face(e), self.face(f)); // abp and baq
    let (a, b) = (self.origin(e), self.origin(f));
    let (p, q) = (self.origin(pa), self.origin(qb));

    // e becomes qp, f becomes pq
    self.half_edges[e.0].origin = q;
    self.half_edges[f.0].origin = p;

    // e_face becomes aqp
    self.second_after_first(aq, e); // aq connects to qp
    self.second_after_first(e, pa); // qp connects to pa
    self.second_after_first(pa, aq); // pa connects to aq

    // f_face becomes qbp
    self.second_after_first(qb, bp); // qb connects to bp
    self.second_after_first(bp, f); // bp connects to pq
    self.second_after_first(f, qb); // pq connects to qb

    // aq and bp switch faces, so aq gets face aqp and bp gets face qbp
    self.half_edges[aq.0].face = e_face;
    self.half_edges[bp.0].face = f_face;
    self.faces[e_face.0].edge = e;
    self.faces[f_face.0].edge = f;

    // Set the vertices to have valid edges
    if a != Self::GHOST {
      self.vertices[a.0].edge = aq;
    }
    if b != Self::GHOST {
      self.vertices[b.0].edge = bp;
    }
    for f in [e_face, f_face] {
      debug_assert!(
        self.is_external(f) || self.is_ccw(f),
        "flip made a bad triangle"
      );
    }
  }

  /// Split a triangle with a new point inside it
  ///
  /// The point has to be in f
  /// Returns `Error::DuplicatePoints` if it's already a corner of f
  ///
  /// ```text
  ///       before                 after
  ///         c                      c
  ///        / \                    /|\
  ///       /   \                  / | \
  ///      /  f  \                /  p  \
  ///     /       \              / /   \ \
  ///    a ------- b            a ------- b
  /// ```
  ///
  /// f becomes abp, and two new faces are added for bcp and cap.
  pub(crate) fn split_face(&mut self, f: FaceId, point: Point<T>) -> Result<VertexId, Error>
  where
    T: PolygonScalar,
  {
    debug_assert!(self.in_triangle(f, &point), "the point isn't in {f:?}");

    // The old triangle abc
    let ab = self.faces[f.0].edge;
    let (bc, ca) = (self.next(ab), self.prev(ab));
    let (a, b, c) = (self.origin(ab), self.origin(bc), self.origin(ca));

    for q in [a, b, c] {
      if q != Self::GHOST && *self.point(q) == point {
        return Err(Error::DuplicatePoints);
      }
    }

    // Is the point on one of the edges?
    let mut on_edge = None;
    if !self.is_external(f) {
      for e in [ab, bc, ca] {
        let u = self.point(self.origin(e));
        let v = self.point(self.destination(e));
        if Point::orient(u, v, &point).is_colinear() {
          on_edge = Some(e);
        }
      }
    }

    // The new vertex
    let p = VertexId(self.vertices.len());
    // Assign indexes
    let n = self.half_edges.len();
    let (bp, pb) = (HalfEdgeId(n), HalfEdgeId(n + 1));
    let (cp, pc) = (HalfEdgeId(n + 2), HalfEdgeId(n + 3));
    let (ap, pa) = (HalfEdgeId(n + 4), HalfEdgeId(n + 5));
    let (bcp, cap) = (FaceId(self.faces.len()), FaceId(self.faces.len() + 1));

    self.vertices.push(Vertex::new(point, pa));

    // HalfEdge::new(origin, twin, next, prev, face)
    self.half_edges.push(HalfEdge::new(b, pb, pa, ab, f)); // bp
    self.half_edges.push(HalfEdge::new(p, bp, bc, cp, bcp)); // pb
    self.half_edges.push(HalfEdge::new(c, pc, pb, bc, bcp)); // cp
    self.half_edges.push(HalfEdge::new(p, cp, ca, ap, cap)); // pc
    self.half_edges.push(HalfEdge::new(a, pa, pc, ca, cap)); // ap
    self.half_edges.push(HalfEdge::new(p, ap, ab, bp, f)); // pa

    self.faces.push(Face::new(bc)); // bcp
    self.faces.push(Face::new(ca)); // cap

    // The old edges connect to the new ones
    self.second_after_first(ab, bp); // ab connects to bp
    self.second_after_first(pa, ab); // pa connects to ab
    self.second_after_first(bc, cp); // bc connects to cp
    self.second_after_first(pb, bc); // pb connects to bc
    self.second_after_first(ca, ap); // ca connects to ap
    self.second_after_first(pc, ca); // pc connects to ca

    // bc and ca move to the new faces
    self.half_edges[bc.0].face = bcp;
    self.half_edges[ca.0].face = cap;

    // The triangle between p and this edge is flat, so flip it away
    if let Some(e) = on_edge {
      self.flip(e);
    }

    Ok(p)
  }

  //Helpers -----------------------------------------------------------
  fn is_ccw(&self, f: FaceId) -> bool
  where
    T: PolygonScalar,
  {
    let e = self.faces[f.0].edge;
    let a = self.point(self.origin(e));
    let b = self.point(self.origin(self.next(e)));
    let c = self.point(self.origin(self.prev(e)));
    Point::orient(a, b, c).is_ccw()
  }

  /// The three edgges opposite the vertex
  pub(crate) fn edges_across(&self, p: VertexId) -> Vec<HalfEdgeId> {
    assert_ne!(p, Self::GHOST, "the ghost vertex has no edge");
    let start = self.vertices[p.0].edge;
    let mut edges = vec![];
    let mut e = start;
    loop {
      edges.push(self.next(e));
      e = self.twin(self.prev(e));
      if e == start {
        return edges;
      }
    }
  }

  /// Make half-edge second come after half-edge first
  fn second_after_first(&mut self, first: HalfEdgeId, second: HalfEdgeId) {
    self.half_edges[first.0].next = second;
    self.half_edges[second.0].prev = first;
  }

  /// Is one of the corners the ghost, e.g. is it a triangle on the boundary?
  pub fn is_external(&self, f: FaceId) -> bool {
    let e = self.faces[f.0].edge;
    [e, self.next(e), self.prev(e)]
      .iter()
      .any(|&e| self.origin(e) == Self::GHOST)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn counter_clockwise_points() {
    // corners already counter-clockwise, so they're kept in order
    let t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([1, 0]), Point::new([0, 1])])
        .unwrap();
    t.assert_valid();
    assert_eq!(t.triangles(), vec![[VertexId(0), VertexId(1), VertexId(2)]]);
  }

  #[test]
  fn clockwise_points() {
    let pts = [Point::new([0, 0]), Point::new([0, 1]), Point::new([1, 0])];
    let t = DelaunayDcel::from_triangle(pts).unwrap();
    t.assert_valid();

    // the ids still match the input
    for (i, point) in pts.iter().enumerate() {
      assert_eq!(t.point(VertexId(i)), point);
    }
    assert_eq!(t.triangles(), vec![[VertexId(0), VertexId(2), VertexId(1)]]);
  }

  #[test]
  fn collinear_points() {
    let t = DelaunayDcel::from_triangle([
      Point::new([0, 0]),
      Point::new([10, 10]),
      Point::new([50, 50]),
    ]);
    assert!(t.is_err());
  }

  #[test]
  fn in_triangle() {
    let t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();
    let triangle = FaceId(0);

    assert!(t.in_triangle(triangle, &Point::new([2, 2]))); // inside
    assert!(t.in_triangle(triangle, &Point::new([5, 0]))); // on an edge
    assert!(t.in_triangle(triangle, &Point::new([0, 0]))); // on a corner
    assert!(!t.in_triangle(triangle, &Point::new([6, 6]))); // outside

    let below = Point::new([5, -10]);
    assert!(!t.in_triangle(triangle, &below));
    assert!(!t.in_triangle(FaceId(2), &below));
    assert!(!t.in_triangle(FaceId(3), &below));
    assert!(t.in_triangle(FaceId(1), &below)); //Its below the bottom edge
  }

  #[test]
  fn split_internal_triangle() {
    let mut t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();
    t.split_face(FaceId(0), Point::new([2, 2])).unwrap();
    t.assert_valid();

    assert_eq!(t.triangles().len(), 3);
    assert_eq!(t.faces.len(), 6);
    assert_eq!(t.vertices.len(), 4);
    assert_eq!(t.half_edges.len(), 18);
  }

  #[test]
  fn split_external_triangle() {
    let mut t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();
    t.split_face(FaceId(1), Point::new([5, -100])).unwrap();
    t.assert_valid();

    assert_eq!(t.triangles().len(), 2);
    assert_eq!(t.faces.len(), 6);
    assert_eq!(t.vertices.len(), 4);
    assert_eq!(t.half_edges.len(), 18);
  }

  #[test]
  /// Flip the diagonal of a square and back
  fn flip_normal_edge() {
    let mut t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();
    let p = t.split_face(FaceId(2), Point::new([10, 10])).unwrap();
    let (a, b, c) = (VertexId(0), VertexId(1), VertexId(2));

    let diagonal = HalfEdgeId(1);
    t.flip(diagonal);
    t.assert_valid();
    let ends = [t.origin(diagonal), t.destination(diagonal)];
    assert!(ends.contains(&a) && ends.contains(&p));
    assert_eq!(t.triangles().len(), 2);

    t.flip(diagonal);
    t.assert_valid();
    let ends = [t.origin(diagonal), t.destination(diagonal)];
    assert!(ends.contains(&b) && ends.contains(&c));
  }

  #[test]
  fn point_below_two_hull_edges() {
    //   c
    //   |\
    //   | \
    //   a--b
    //         p
    let mut t = DelaunayDcel::from_triangle([
      Point::new([0, 0]),  // a
      Point::new([10, 0]), // b
      Point::new([0, 10]), // c
    ])
    .unwrap();

    t.split_face(FaceId(1), Point::new([12, -1])).unwrap();
    assert_eq!(t.triangles().len(), 2);

    // Needs to make trianges abp and cbp
    t.flip(HalfEdgeId(7));
    t.assert_valid();
    assert_eq!(t.triangles().len(), 3);
  }

  #[test]
  fn locate_from_every_start() {
    let mut t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();
    t.split_face(FaceId(0), Point::new([3, 3])).unwrap();

    let inside = Point::new([2, 2]);
    let on_edge = Point::new([5, 0]);
    let corner = Point::new([0, 0]);
    let outside = Point::new([5, -10]);

    // We should always end up in thecorrect triangle
    for start in 0..t.faces.len() {
      let start = FaceId(start);

      let f = t.locate(&inside, start);
      assert!(!t.is_external(f));
      assert!(t.in_triangle(f, &inside));

      let f = t.locate(&on_edge, start);
      assert!(t.in_triangle(f, &on_edge));

      let f = t.locate(&corner, start);
      assert!(t.in_triangle(f, &corner));

      let f = t.locate(&outside, start);
      assert!(t.is_external(f));
      assert!(t.in_triangle(f, &outside));
    }
  }

  #[test]
  fn triangles() {
    let mut t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();
    let (a, b, c) = (VertexId(0), VertexId(1), VertexId(2));
    assert_eq!(t.triangles(), vec![[a, b, c]]);

    // splits abc into abp, bcp and cap
    let p = t.split_face(FaceId(0), Point::new([3, 3])).unwrap();
    assert_eq!(t.triangles(), vec![[a, b, p], [b, c, p], [c, a, p]]);

    // a point outside another triangle
    let q = t.split_face(FaceId(1), Point::new([5, -3])).unwrap();
    let triangles = t.triangles();
    assert_eq!(triangles.len(), 4);
    assert!(triangles.contains(&[b, a, q]));
    assert!(
      triangles
        .iter()
        .all(|corners| !corners.contains(&DelaunayDcel::<i32>::GHOST))
    );
  }

  #[test]
  fn split_on_edge() {
    let mut t =
      DelaunayDcel::from_triangle([Point::new([0, 0]), Point::new([10, 0]), Point::new([0, 10])])
        .unwrap();

    // New point is on an external edge, it should flip the edge it is on
    t.split_face(FaceId(0), Point::new([5, 0])).unwrap();
    t.assert_valid();
    assert_eq!(t.triangles().len(), 2);

    // New point is on an internal edge, it should flip the edge it is on
    let middle = Point::new([3, 4]);
    let f = t.locate(&middle, FaceId(0));
    t.split_face(f, middle).unwrap();
    t.assert_valid();
    assert_eq!(t.triangles().len(), 4);
  }
}
