use super::point::Point;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Circle {
    pub center: Point,
    pub radius: i32,
    pub color: Color,
}


impl Circle {
    pub fn new(center: Point, radius: i32) -> Self {
        Self {
            center,
            radius,
            color: Color::white(),
        }
    }
}