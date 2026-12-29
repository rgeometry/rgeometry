use rgeometry::algorithms::delaunay;
use rgeometry_wasm::playground::*;
use wasm_bindgen::prelude::*;

const N_POINTS: usize = 12;

fn demo() {
  let pts = with_points(N_POINTS);

  // There are no triangles if two points are in the same spot, or if they're
  // all on one line
  if let Ok(triangles) = delaunay(&pts) {
    set_fill_style("lightgrey");
    for [a, b, c] in triangles {
      begin_path();
      move_to_point(&pts[a]);
      line_to_point(&pts[b]);
      line_to_point(&pts[c]);
      close_path();
      fill();
      stroke();
    }
  }

  for pt in &pts {
    render_point(pt);
  }
}

#[wasm_bindgen(start)]
pub fn run() {
  rgeometry_wasm::runner::run(demo);
}
