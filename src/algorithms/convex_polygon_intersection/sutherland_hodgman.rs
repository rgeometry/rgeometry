//Sutherland-Hodgman algorithm
use crate::PolygonScalar;
use crate::data::{DirectedEdgeView, LineView, Point, Polygon, PolygonConvex};

fn compute_intersection<T>(p1: &Point<T>, p2: &Point<T>, edge: DirectedEdgeView<'_, T>) -> Point<T>
where
  T: PolygonScalar,
{
  let edge_line = LineView::new_through(edge.src, edge.dst);
  let p1p2 = LineView::new_through(p1, p2);
  edge_line
    .intersection_point(&p1p2)
    .expect("Edges as lines should cross")
}

pub fn intersect<T>(
  clip_polygon: &PolygonConvex<T>,
  subject_polygon: &PolygonConvex<T>,
) -> Option<PolygonConvex<T>>
where
  T: PolygonScalar,
{
  let mut output_list: Vec<Point<T>> = subject_polygon
    .iter_boundary()
    .map(|vertex| vertex.point())
    .cloned()
    .collect();
  for edge in clip_polygon.iter_boundary_edges() {
    let input_list = output_list;
    output_list = Vec::new();
    let n = input_list.len();
    for i in 0..n {
      let current_point: &Point<T> = &input_list[i];
      let previous_point: &Point<T> = &input_list[(i + n - 1) % n];

      let orientation_previous = Point::orient(edge.src, edge.dst, previous_point);
      let orientation_current = Point::orient(edge.src, edge.dst, current_point);

      if orientation_current.is_colinear() {
        output_list.push(current_point.clone());
      } else if orientation_current.is_ccw() {
        if orientation_previous.is_cw() {
          output_list.push(compute_intersection(current_point, previous_point, edge));
        }
        output_list.push(current_point.clone());
      } else if orientation_previous.is_ccw() {
        output_list.push(compute_intersection(current_point, previous_point, edge));
      }
    }

    if output_list.len() < 3 {
      return None;
    }
  }

  Some(PolygonConvex::new_unchecked(Polygon::new_unchecked(
    output_list,
  )))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn make_rectangle(
    a: Point<f64>,
    b: Point<f64>,
    c: Point<f64>,
    d: Point<f64>,
  ) -> PolygonConvex<f64> {
    PolygonConvex::new_unchecked(Polygon::new(vec![a, b, c, d]).unwrap())
  }

  fn make_square() -> PolygonConvex<f64> {
    make_rectangle(
      Point::new([0., 0.]),
      Point::new([4., 0.]),
      Point::new([4., 4.]),
      Point::new([0., 4.]),
    )
  }

  #[test]
  fn square_rect_touching() {
    let square = make_square();
    let rect = make_rectangle(
      Point::new([4., 1.]),
      Point::new([10., 1.]),
      Point::new([10., 3.]),
      Point::new([4., 3.]),
    );
    assert!(intersect(&square, &rect).is_none());
    assert!(intersect(&rect, &square).is_none());
  }

  #[test]
  fn square_rect_intersect_one_piece() {
    let square = make_square();
    let rect = make_rectangle(
      Point::new([2., 1.]),
      Point::new([8., 1.]),
      Point::new([8., 3.]),
      Point::new([2., 3.]),
    );
    let result = make_rectangle(
      Point::new([2., 1.]),
      Point::new([4., 1.]),
      Point::new([4., 3.]),
      Point::new([2., 3.]),
    );
    assert!(intersect(&square, &rect).unwrap().equals(&result));
    assert!(intersect(&rect, &square).unwrap().equals(&result));
  }

  #[test]
  fn square_rect_cross() {
    let square = make_square();
    let rect = make_rectangle(
      Point::new([-1., 1.]),
      Point::new([5., 1.]),
      Point::new([5., 3.]),
      Point::new([-1., 3.]),
    );
    let result = make_rectangle(
      Point::new([0., 1.]),
      Point::new([4., 1.]),
      Point::new([4., 3.]),
      Point::new([0., 3.]),
    );
    assert!(intersect(&square, &rect).unwrap().equals(&result));
    assert!(intersect(&rect, &square).unwrap().equals(&result));
  }

  #[test]
  fn square_rect_cross_shared_edge() {
    let square = make_square();
    let rect = make_rectangle(
      Point::new([-2., 1.]),
      Point::new([4., 1.]),
      Point::new([4., 3.]),
      Point::new([-2., 3.]),
    );
    let result = make_rectangle(
      Point::new([0., 1.]),
      Point::new([4., 1.]),
      Point::new([4., 3.]),
      Point::new([0., 3.]),
    );
    assert!(intersect(&square, &rect).unwrap().equals(&result));
    assert!(intersect(&rect, &square).unwrap().equals(&result));
  }

  #[test]
  fn square_small_square_inside() {
    let square = make_square();
    let rect = make_rectangle(
      Point::new([1., 1.]),
      Point::new([3., 1.]),
      Point::new([3., 3.]),
      Point::new([1., 3.]),
    );
    assert!(intersect(&square, &rect).unwrap().equals(&rect));
    assert!(intersect(&rect, &square).unwrap().equals(&rect));
  }

  #[test]
  fn square_diamond() {
    let square = make_square();
    let rect = make_rectangle(
      Point::new([2., -1.]),
      Point::new([5., 2.]),
      Point::new([2., 5.]),
      Point::new([-1., 2.]),
    );
    let result = Polygon::new(vec![
      Point::new([1., 0.]),
      Point::new([3., 0.]),
      Point::new([4., 1.]),
      Point::new([4., 3.]),
      Point::new([3., 4.]),
      Point::new([1., 4.]),
      Point::new([0., 3.]),
      Point::new([0., 1.]),
    ])
    .unwrap();
    assert!(intersect(&square, &rect).unwrap().equals(&result));
    assert!(intersect(&rect, &square).unwrap().equals(&result));
  }

  #[test]
  fn square_small_square_touching_corner() {
    let south_west_square = make_rectangle(
      Point::new([0., 0.]),
      Point::new([2., 0.]),
      Point::new([2., 2.]),
      Point::new([0., 2.]),
    );
    let north_east_square = make_rectangle(
      Point::new([2., 2.]),
      Point::new([4., 2.]),
      Point::new([4., 4.]),
      Point::new([2., 4.]),
    );
    assert!(intersect(&south_west_square, &north_east_square).is_none());
    assert!(intersect(&north_east_square, &south_west_square).is_none());
  }

  #[test]
  fn square_small_square_far_apart() {
    let south_west_square = make_rectangle(
      Point::new([0., 0.]),
      Point::new([1., 0.]),
      Point::new([1., 1.]),
      Point::new([0., 1.]),
    );
    let north_east_square = make_rectangle(
      Point::new([3., 3.]),
      Point::new([4., 3.]),
      Point::new([4., 4.]),
      Point::new([3., 4.]),
    );
    assert!(intersect(&south_west_square, &north_east_square).is_none());
    assert!(intersect(&north_east_square, &south_west_square).is_none());
  }
}
