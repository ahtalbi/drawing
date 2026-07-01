use super::point::Point;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Rectangle {
    pub point1: Point,
    pub point2: Point,
    pub color : Color,
}
