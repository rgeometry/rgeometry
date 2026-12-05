pub mod antipodal_pairs;
pub mod closest_pair;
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

#[doc(inline)]
pub use closest_pair::divide_and_conquer::closest_pair;

#[doc(inline)]
pub use antipodal_pairs::shamos_algorithm::get_all_antipodal_pairs;
