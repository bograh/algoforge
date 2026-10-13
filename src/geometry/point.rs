//! 2D point with basic vector operations.
//!
//! A [`Point`] doubles as a 2D vector: it supports addition, subtraction and
//! scaling by a float, plus the dot and cross products that the other geometry
//! modules build on. The cross product's sign tells which side of a directed
//! line a point lies on, which is the basis of orientation tests.
//!
//! - Time: O(1) for every operation
//! - Space: O(1), `Point` is two `f64` values and is `Copy`

use std::ops::{Add, Mul, Sub};

/// A point (or vector) in the Euclidean plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

impl Point {
    /// Creates a point from its coordinates.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::geometry::point::Point;
    ///
    /// let p = Point::new(3.0, 4.0);
    /// assert!((p.x - 3.0).abs() < 1e-9);
    /// assert!((p.y - 4.0).abs() < 1e-9);
    /// ```
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// Euclidean distance to `other`.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::geometry::point::Point;
    ///
    /// let d = Point::new(0.0, 0.0).distance(&Point::new(3.0, 4.0));
    /// assert!((d - 5.0).abs() < 1e-9);
    /// ```
    pub fn distance(&self, other: &Point) -> f64 {
        self.distance_squared(other).sqrt()
    }

    /// Squared Euclidean distance to `other`.
    ///
    /// Avoids the square root, so it is cheaper when only comparing distances.
    pub fn distance_squared(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    /// Dot product with `other`.
    pub fn dot(&self, other: &Point) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// Z component of the cross product with `other`.
    ///
    /// Positive when `other` is counter-clockwise from `self`, negative when
    /// it is clockwise, and zero when the two vectors are parallel.
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::geometry::point::Point;
    ///
    /// let x_axis = Point::new(1.0, 0.0);
    /// let y_axis = Point::new(0.0, 1.0);
    /// assert!(x_axis.cross(&y_axis) > 0.0);
    /// assert!(y_axis.cross(&x_axis) < 0.0);
    /// ```
    pub fn cross(&self, other: &Point) -> f64 {
        self.x * other.y - self.y * other.x
    }

    /// Returns `true` if both coordinates differ by at most `eps`.
    pub fn approx_eq(&self, other: &Point, eps: f64) -> bool {
        (self.x - other.x).abs() <= eps && (self.y - other.y).abs() <= eps
    }
}

impl From<(f64, f64)> for Point {
    fn from((x, y): (f64, f64)) -> Self {
        Point::new(x, y)
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Point) -> Point {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Point {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Mul<f64> for Point {
    type Output = Point;

    fn mul(self, scalar: f64) -> Point {
        Point::new(self.x * scalar, self.y * scalar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stores_coordinates() {
        let p = Point::new(1.5, -2.0);
        assert_eq!(p.x, 1.5);
        assert_eq!(p.y, -2.0);
    }

    #[test]
    fn distance_is_pythagorean() {
        let d = Point::new(0.0, 0.0).distance(&Point::new(3.0, 4.0));
        assert!((d - 5.0).abs() < 1e-9);
    }

    #[test]
    fn dot_and_cross_signs() {
        let a = Point::new(1.0, 0.0);
        let b = Point::new(0.0, 1.0);
        assert!(a.dot(&b).abs() < 1e-9);
        assert!((a.cross(&b) - 1.0).abs() < 1e-9);
        assert!((b.cross(&a) + 1.0).abs() < 1e-9);
    }

    #[test]
    fn arithmetic_operators() {
        let a = Point::new(1.0, 2.0);
        let b = Point::new(3.0, -1.0);
        assert_eq!(a + b, Point::new(4.0, 1.0));
        assert_eq!(a - b, Point::new(-2.0, 3.0));
        assert_eq!(a * 2.0, Point::new(2.0, 4.0));
    }

    #[test]
    fn distance_squared_avoids_root() {
        let d2 = Point::new(1.0, 1.0).distance_squared(&Point::new(4.0, 5.0));
        assert!((d2 - 25.0).abs() < 1e-9);
    }

    #[test]
    fn approx_eq_respects_tolerance() {
        let a = Point::new(1.0, 1.0);
        let b = Point::new(1.0 + 1e-12, 1.0 - 1e-12);
        assert!(a.approx_eq(&b, 1e-9));
        assert!(!a.approx_eq(&Point::new(1.1, 1.0), 1e-9));
    }

    #[test]
    fn from_tuple_matches_new() {
        let p: Point = (2.0, -3.0).into();
        assert_eq!(p, Point::new(2.0, -3.0));
    }
}
