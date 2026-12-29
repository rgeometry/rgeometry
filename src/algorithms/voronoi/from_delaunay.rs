use crate::algorithms::delaunay::incremental::delaunay_dcel;
use crate::data::{Point, VoronoiDcel};
use crate::{Error, PolygonScalar};

/// The Voronoi diagram of the points
/// Face `i` is the cell of `pts[i]`
pub fn voronoi<T>(pts: &[Point<T>]) -> Result<VoronoiDcel, Error>
where
  T: PolygonScalar + Into<f64>,
{
  let (t, point_ids) = delaunay_dcel(pts)?;
  Ok(VoronoiDcel::from_delaunay(&t, &point_ids))
}
