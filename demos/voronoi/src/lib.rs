use rgeometry::algorithms::voronoi;
use rgeometry::data::VertexPosition;
use rgeometry_wasm::playground::*;
use wasm_bindgen::prelude::*;

const N_POINTS: usize = 16;

// Long enough that the edges that go on forever always leave the screen
const FOREVER: f64 = 1000.0;

fn demo() {
  let pts = with_points(N_POINTS);

  // There is no diagram if two points are in the same spot, or if they're all
  // on one line
  if let Ok(diagram) = voronoi(&pts) {
    begin_path();
    for e in diagram.cells().into_iter().flatten() {
      // An edge that starts at infinity is drawn from its other end
      let VertexPosition::Finite(start) = diagram.position(diagram.origin(e)) else {
        continue;
      };
      let [x, y] = start.array;
      let [end_x, end_y] = match diagram.position(diagram.destination(e)) {
        VertexPosition::Finite(end) => end.array,
        VertexPosition::Infinite(direction) => {
          let [dx, dy] = direction.0;
          [x + dx * FOREVER, y + dy * FOREVER]
        }
      };
      context().move_to(x, y);
      context().line_to(end_x, end_y);
    }
    stroke();
  }

  for pt in &pts {
    render_point(pt);
  }
}

#[wasm_bindgen(start)]
pub fn run() {
  rgeometry_wasm::runner::run(demo);
}
