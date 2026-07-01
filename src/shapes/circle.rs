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

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();

        Self {
            center: Point::random(width, height),
            radius: rng.gen_range(10..100),
            color: Color::white(),
        }
    }
}