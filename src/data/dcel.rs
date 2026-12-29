//! A doubly connected edge list (DCEL) that stores a cell complex
//!
//! Each face knows one half-edge on its boundary
//!
//! Every edge is stored as two half-edges, one in each direction. Each
//! half-edge knows where it starts, its twin, the face on its left, and the
//! next and previous half-edges around that face.
//!
//! Each vertex knows its data and one half-edge that starts at it

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Identifies a vertex
pub struct VertexId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Identifies a half-edge, a directed edge
pub struct HalfEdgeId(pub(crate) usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// Identifies a face
pub struct FaceId(pub(crate) usize);

#[derive(Debug, Clone)]
pub(crate) struct Vertex<V> {
  pub(crate) data: V,
  pub(crate) edge: HalfEdgeId,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct HalfEdge {
  pub(crate) origin: VertexId,
  pub(crate) twin: HalfEdgeId,
  pub(crate) next: HalfEdgeId,
  pub(crate) prev: HalfEdgeId,
  pub(crate) face: FaceId,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Face {
  pub(crate) edge: HalfEdgeId,
}

/// A doubly connected edge list
/// Each vertex stores a V, and faces can have any number of sides
#[derive(Debug, Clone)]
pub struct Dcel<V> {
  pub(crate) vertices: Vec<Vertex<V>>,
  pub(crate) half_edges: Vec<HalfEdge>,
  pub(crate) faces: Vec<Face>,
}

//Implementations---------------------------------------------------------

impl<V> Vertex<V> {
  pub(crate) fn new(data: V, edge: HalfEdgeId) -> Vertex<V> {
    Vertex { data, edge }
  }
}

impl HalfEdge {
  pub(crate) fn new(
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
  pub(crate) fn new(edge: HalfEdgeId) -> Face {
    Face { edge }
  }
}

impl<V> Dcel<V> {
  /// The vertex the half-edge starts at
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

  /// The vertex the half-edge ends at
  pub fn destination(&self, e: HalfEdgeId) -> VertexId {
    self.origin(self.twin(e))
  }

  //Validation -------------------------------------------------------
  #[track_caller]
  /// Check that DCEL is valid
  pub fn assert_valid_dcel(&self) {
    //Every faces edge agrees that it is on that face
    for (i, face) in self.faces.iter().enumerate() {
      assert_eq!(self.face(face.edge), FaceId(i), "edge of face {i}");
    }

    //Every half-edge's origin agrees that it is on that half-edge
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
    }
  }
}
