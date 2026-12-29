# https://keepachangelog.com/en/1.0.0/

## [Unreleased]

### Added
- [#271](https://github.com/rgeometry/rgeometry/pull/271) Added a Voronoi demo
- [#270](https://github.com/rgeometry/rgeometry/pull/270) Added a Delaunay demo for point sets
- [#269](https://github.com/rgeometry/rgeometry/pull/269) Added Voronoi diagrams

### Changed
- [#268](https://github.com/rgeometry/rgeometry/pull/268) Extracted a generic `Dcel` from `DelaunayDcel`

## [0.13.0] 2026-12-28

### Added
- [#265](https://github.com/rgeometry/rgeometry/pull/265) Added a balanced k-d tree with nearest neighbor and box search
- [#260](https://github.com/rgeometry/rgeometry/pull/260), [#261](https://github.com/rgeometry/rgeometry/pull/261), [#262](https://github.com/rgeometry/rgeometry/pull/262) Added Delaunay triangulation for point sets
- [#259](https://github.com/rgeometry/rgeometry/pull/259) Added diameter for convex polygons
- [#253](https://github.com/rgeometry/rgeometry/pull/253) Added minimum enclosing ball using a modified Welzl's algorithm
- [#252](https://github.com/rgeometry/rgeometry/pull/252) Added rotating calipers (Shamos's algorithm) for antipodal pairs of convex polygons
- [#251](https://github.com/rgeometry/rgeometry/pull/251) Added monotone chain convex hull
- [#250](https://github.com/rgeometry/rgeometry/pull/250) Added divide-and-conquer closest pair of points
- [#249](https://github.com/rgeometry/rgeometry/pull/249) Added Sutherland–Hodgman clipping for convex polygon intersection
- [#239](https://github.com/rgeometry/rgeometry/pull/239) Chan's convex hull algorithm

### Changed
- [#255](https://github.com/rgeometry/rgeometry/pull/255) `Polygon::locate` now supports polygons with holes

### Fixed
- [#238](https://github.com/rgeometry/rgeometry/pull/238) Remove duplicate `doc` attribute key that broke docs.rs builds
- [#243](https://github.com/rgeometry/rgeometry/pull/243) `new_monotone_polygon` no longer returns `SelfIntersections` when points lie on the line between the extreme points

## [0.12.0] 2026-01-06

### Added
- [#177](https://github.com/rgeometry/rgeometry/pull/177) Add convex extreme vertex query for `PolygonConvex`

### Changed
- [#180](https://github.com/rgeometry/rgeometry/pull/180) Removed unused ordered-float dependency
- [#186](https://github.com/rgeometry/rgeometry/pull/186) Upgrade rand from 0.8 to 0.9
- [#199](https://github.com/rgeometry/rgeometry/pull/199) Replace geometry-predicates with apfp for floating-point predicates
- [#209](https://github.com/rgeometry/rgeometry/pull/209) MSRV bumped to 1.90
- [#212](https://github.com/rgeometry/rgeometry/pull/212) Rename view types to LineView, DirectionView, and DirectedEdgeView
- [#212](https://github.com/rgeometry/rgeometry/pull/212) Loosen EndPoint bounds to reduce unnecessary TotalOrd constraints

### Fixed
- [#200](https://github.com/rgeometry/rgeometry/pull/200) Correct CursorIter DoubleEndedIterator and ExactSizeIterator implementations
- [#201](https://github.com/rgeometry/rgeometry/pull/201) Correct perpendicular calculation in rug::Integer cmp_perp_vector_slope
- [#204](https://github.com/rgeometry/rgeometry/pull/204) Add iteration limit to triangle rejection_sampling
- [#206](https://github.com/rgeometry/rgeometry/pull/206) Add validation for star polygon center point
- [#207](https://github.com/rgeometry/rgeometry/pull/207) Cursor PartialEq now verifies same polygon
- [#211](https://github.com/rgeometry/rgeometry/pull/211) Return CoLinearViolation error for collinear points in two_opt

## [0.11.0] 2025-11-05

### Added
- [#171](https://github.com/rgeometry/rgeometry/pull/171) Kernel computation for simple polygons
- [#145](https://github.com/rgeometry/rgeometry/pull/145) Constrained Delaunay triangulation
- [#174](https://github.com/rgeometry/rgeometry/pull/174) Visual polygon macro for test readability

## [0.10.4] 2025-11-03

### Added
- [#137](https://github.com/rgeometry/rgeometry/pull/137) Bentley-Ottmann sweep algorithm for line segment intersection

### Changed
- [#139](https://github.com/rgeometry/rgeometry/pull/139) Rust edition updated to 2024
- [#136](https://github.com/rgeometry/rgeometry/pull/136) Bumped rug from 1.16.0 to 1.28.0

## [0.10.3] 2025-08-16

### Added
- [#116](https://github.com/rgeometry/rgeometry/pull/116) Gift wrapping algorithm for finding convex hull

### Fixed
- [#129](https://github.com/rgeometry/rgeometry/pull/129) Fix bug in melkman algorithm.
- [#128](https://github.com/rgeometry/rgeometry/pull/128) Fix arbitrary impls for f32 and f64 polygons.
- [#120](https://github.com/rgeometry/rgeometry/pull/120) Avoid panic when computing line intersections.

## [0.10.2] 2025-01-03

### Changed
- Support no-std environments.

## [0.10.1] 2024-11-28

### Added
- `Polygon::hash`.
### Changed
- Drop `copy` constraint for random convex polygons.

## [0.10.0] 2024-10-26

### Added
- Conversion from LineSegment to LineSegmentView.
- Convex hull calculation using Melkman's algorithm.
### Changed
- Bumped dependencies.
### Fixed
- Fix crash in `get_visibility_polygon` for `Point<f64>`.

## [0.9.0] 2022-08-13

### Added
- `Polygon::equals`
### Changed
- Re-arranged module layout for polygonization.
- Added support for using `f64` and `f32`.
- Improved fuzzy testing.

## [0.8.1] 2022-05-23
### Changed
- Fixed bug in 'squared_magnitude'.

## [0.8.0] 2022-05-23
### Added
- Generator for star-shaped polygons in O(n log n).
- Naive O(n^2) visibility algorithm.
### Changed
- MSRV is now 1.59
- f32 and f64 now uses exact math.
- Updated ordered-float dependency.
- Fixed panic in Polygon::new.

## [0.7.0] 2021-07-15
### Added
- Cursors can be deref'ed to Points for convenience.
- Add implementation agnostic Polygon::triangulate method.
- Generation of monotone polygons (Thanks to Omar Bayomy).
- Basic code for using the "Simulation of Simplicity" strategy.
- Polygon::locate using SoS to deal with degenerate cases.
- Support rug::Integer (GMP).

### Changed
- Set display defaults for the wasm playground.
- Simplify the range operator for cursors.
- Improve performance when using BigInt and BigRational.
- Prevent overflows in 'cmp_distance_to'.

## [0.6.0] - 2021-07-05
### Added
- Orientation along vector.

### Changed
- Fix bug in two-opt polygonization.
- Simplify proptest infrastructure.
- Improve website performance and caching (cloudflare).
- Improve documentation with more interactive examples.

## [0.5.0] - 2021-07-01
### Added
- Triangulation by earclipping with z-order hashing.

### Changed
- Generate test polygons with fixed precision number types.
- Improve documentation for PolygonConvex::random.

## [0.4.0] - 2021-06-26
### Added
- Two-opt polygonization.
- Naive O(n^2) line-segment intersections.
- Support fixed precision coordinates (i8, i16, i32, i64).

### Changed
- Fix playground pixel density on mobile.
- Detect invalid polygons with duplicate vertices.
- Wrap 'VertexId' in a newtype.
- Fix line intersection bug.

## [0.3.0] - 2021-05-30
### Added
- Playground website.

### Changed
- Switch from dual license to a single license.
- Fix bug in convex hull implementation.
- Improve convex hull documentation.
- Enable Katex in documentation.
- Rename ConvexPolygon to PolygonConvex.

## [0.2.1] - 2021-05-25
### Changed
- Check doctests even when they depend on wasm.

## [0.2.0] - 2021-05-24
### Added
- Triangles.
- Wasm support.
- Property tests.

## [0.1.0] - 2021-05-21
### Added
- Basic project structure
