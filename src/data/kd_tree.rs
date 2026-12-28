use crate::PolygonScalar;
use crate::data::Point;

///Balanced k-d tree for 2D.
pub struct BalancedKdTree<T> {
  points: Vec<Point<T>>,
}

impl<T: PolygonScalar> BalancedKdTree<T> {
  /// Builds the k-d tree. $O(n \log n)$
  pub fn new(mut points: Vec<Point<T>>) -> BalancedKdTree<T> {
    build(&mut points, 0);
    BalancedKdTree { points }
  }

  /// Finds the point closest to `query`, or `None` if the tree is empty.
  ///
  /// Average O(log(n)) worst O(n)
  pub fn nearest(&self, query: &Point<T>) -> Option<&Point<T>> {
    let mut best = self.points.first()?;
    search(&self.points, 0, query, &mut best);
    Some(best)
  }

  /// Finds every point inside the box from `min` (bottom left) to `max` (top right).
  ///
  /// Points on the boundary are inside.
  pub fn in_box(&self, min: &Point<T>, max: &Point<T>) -> Vec<&Point<T>> {
    let mut found = Vec::new();
    search_box(&self.points, 0, min, max, &mut found);
    found
  }
}

fn build<T: PolygonScalar>(points: &mut [Point<T>], depth: usize) {
  if points.is_empty() {
    return;
  }

  let axis = depth % 2;

  let mid = points.len() / 2;
  let (before_median, _, after_median) =
    points.select_nth_unstable_by(mid, |a, b| a.array[axis].total_cmp(&b.array[axis]));

  build(before_median, depth + 1);
  build(after_median, depth + 1);
}

fn search<'a, T: PolygonScalar>(
  points: &'a [Point<T>],
  depth: usize,
  query: &Point<T>,
  best: &mut &'a Point<T>,
) {
  if points.is_empty() {
    return;
  }

  let axis = depth % 2;
  let mid = points.len() / 2;
  let point = &points[mid];

  let (side, far_side) = if query.array[axis] < point.array[axis] {
    (&points[..mid], &points[mid + 1..])
  } else {
    (&points[mid + 1..], &points[..mid])
  };

  search(side, depth + 1, query, best);

  if query.cmp_distance_to(point, best).is_lt() {
    *best = point;
  }

  //Project onto the wall
  let closest_point_on_wall = if axis == 0 {
    Point::new([point.array[0].clone(), query.array[1].clone()])
  } else {
    Point::new([query.array[0].clone(), point.array[1].clone()])
  };

  //check the other side of this wall if the projection is too close
  if query.cmp_distance_to(&closest_point_on_wall, best).is_lt() {
    search(far_side, depth + 1, query, best);
  }
}

fn search_box<'a, T: PolygonScalar>(
  points: &'a [Point<T>],
  depth: usize,
  min: &Point<T>,
  max: &Point<T>,
  found: &mut Vec<&'a Point<T>>,
) {
  if points.is_empty() {
    return;
  }
  let axis = depth % 2;
  let mid = points.len() / 2;
  let point = &points[mid];

  //If the point is in the box add it
  let inside_x = min.array[0] <= point.array[0] && point.array[0] <= max.array[0];
  let inside_y = min.array[1] <= point.array[1] && point.array[1] <= max.array[1];

  if inside_x && inside_y {
    found.push(point);
  }

  //Check the left side of the wall
  if min.array[axis] <= point.array[axis] {
    search_box(&points[..mid], depth + 1, min, max, found);
  }

  //check the right side of the wall
  if point.array[axis] <= max.array[axis] {
    search_box(&points[mid + 1..], depth + 1, min, max, found);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use rand::rngs::SmallRng;
  use rand::{Rng, SeedableRng};

  fn point_set() -> BalancedKdTree<i32> {
    let points = [
      [320, 624],
      [224, 656],
      [240, 784],
      [320, 688],
      [224, 704],
      [176, 720],
      [304, 816],
      [240, 688],
      [384, 624],
      [304, 656],
      [304, 560],
      [224, 608],
      [400, 640],
      [352, 704],
      [336, 672],
      [272, 688],
      [336, 768],
      [272, 768],
      [384, 800],
    ]
    .map(Point::new);
    BalancedKdTree::new(points.to_vec())
  }

  #[test]
  fn empty_tree() {
    let tree = BalancedKdTree::<i32>::new(vec![]);
    assert_eq!(tree.nearest(&Point::new([0, 0])), None);
  }

  #[test]
  fn nearest_is_on_the_same_side_of_the_root() {
    assert_eq!(
      point_set().nearest(&Point::new([360, 660])),
      Some(&Point::new([336, 672]))
    );
  }

  #[test]
  fn across_root_wall() {
    let tree = point_set();
    assert_eq!(
      tree.nearest(&Point::new([300, 700])),
      Some(&Point::new([320, 688]))
    );
    assert_eq!(
      tree.nearest(&Point::new([300, 620])),
      Some(&Point::new([320, 624]))
    );
  }

  #[test]
  fn across_small_wall() {
    assert_eq!(
      point_set().nearest(&Point::new([256, 592])),
      Some(&Point::new([224, 608]))
    );
  }

  #[test]
  fn same_side_of_every_wall() {
    assert_eq!(
      point_set().nearest(&Point::new([160, 736])),
      Some(&Point::new([176, 720]))
    );
  }

  #[test]
  fn huge_coordinates_do_not_overflow() {
    let (min, max) = (i32::MIN, i32::MAX);
    let tree = BalancedKdTree::new(vec![Point::new([min, min]), Point::new([max, max])]);
    assert_eq!(
      tree.nearest(&Point::new([max, max - 1])),
      Some(&Point::new([max, max]))
    );
  }

  #[test]
  fn matches_naive() {
    let mut rng = SmallRng::seed_from_u64(1);
    for n in 1..200 {
      let mut random_point = || Point::new([rng.random_range(-50..50), rng.random_range(-50..50)]);
      let points: Vec<Point<i32>> = (0..n).map(|_| random_point()).collect();
      let query = random_point();

      let expected = points
        .iter()
        .min_by(|a, b| query.cmp_distance_to(a, b))
        .unwrap();
      let tree = BalancedKdTree::new(points.clone());
      let found = tree.nearest(&query).unwrap();

      assert!(query.cmp_distance_to(found, expected).is_eq());
    }
  }

  fn assert_in_box(min: [i32; 2], max: [i32; 2], expected: &[[i32; 2]]) {
    let tree = point_set();
    let mut found: Vec<[i32; 2]> = tree
      .in_box(&Point::new(min), &Point::new(max))
      .iter()
      .map(|point| point.array)
      .collect();
    found.sort();
    assert_eq!(found, expected);
  }

  #[test]
  fn wide_box() {
    assert_in_box([216, 700], [368, 712], &[[224, 704], [352, 704]]);
  }

  #[test]
  fn tall_box() {
    assert_in_box(
      [376, 608],
      [408, 812],
      &[[384, 624], [384, 800], [400, 640]],
    );
  }

  #[test]
  fn box_with_no_points() {
    assert_in_box([200, 740], [216, 776], &[]);
  }

  #[test]
  fn points_on_edges() {
    assert_in_box(
      [304, 624],
      [336, 672],
      &[[304, 656], [320, 624], [336, 672]],
    );
  }

  #[test]
  fn in_box_matches_naive() {
    let mut rng = SmallRng::seed_from_u64(637);
    for n in 0..200 {
      let mut random = || rng.random_range(-20..20);
      let points: Vec<Point<i32>> = (0..n).map(|_| Point::new([random(), random()])).collect();
      let (x1, x2, y1, y2) = (random(), random(), random(), random());
      let min = Point::new([x1.min(x2), y1.min(y2)]);
      let max = Point::new([x1.max(x2), y1.max(y2)]);

      // Check every point
      let mut expected = Vec::new();
      for point in &points {
        let inside_x = min.array[0] <= point.array[0] && point.array[0] <= max.array[0];
        let inside_y = min.array[1] <= point.array[1] && point.array[1] <= max.array[1];
        if inside_x && inside_y {
          expected.push(point);
        }
      }

      let tree = BalancedKdTree::new(points.clone());
      let mut found = tree.in_box(&min, &max);

      expected.sort();
      found.sort();
      assert_eq!(found, expected);
    }
  }
}
