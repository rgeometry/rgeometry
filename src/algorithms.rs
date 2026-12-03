pub mod convex_hull;
pub mod convex_polygon_intersection;
pub mod intersection;
pub mod kernel;
pub mod polygonization;
pub mod triangulation;
pub mod visibility;
pub mod zhash;

#[doc(inline)]
pub use convex_hull::graham_scan::convex_hull;

#[doc(inline)]
pub use intersection::naive::segment_intersections;
