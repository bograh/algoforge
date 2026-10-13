//! 2D point with basic vector operations.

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
    pub fn new(_x: f64, _y: f64) -> Self {
        todo!()
    }

    /// Euclidean distance to `other`.
    pub fn distance(&self, _other: &Point) -> f64 {
        todo!()
    }

    /// Dot product with `other`.
    pub fn dot(&self, _other: &Point) -> f64 {
        todo!()
    }

    /// Z component of the cross product with `other`.
    pub fn cross(&self, _other: &Point) -> f64 {
        todo!()
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, _rhs: Point) -> Point {
        todo!()
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, _rhs: Point) -> Point {
        todo!()
    }
}

impl Mul<f64> for Point {
    type Output = Point;

    fn mul(self, _scalar: f64) -> Point {
        todo!()
    }
}
