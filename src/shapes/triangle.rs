use super::point::Point;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Triangle {
    pub point1 : Point,
    pub point2 : Point,
    pub point3 : Point,
    pub color  : Color,
}
