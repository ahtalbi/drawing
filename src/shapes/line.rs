use super::point::Point;
use super::traits::{Displayable, Drawable};
use rand::Rng;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Line {
    pub point1: Point,
    pub point2: Point,
    pub color : Color,
}

/// Creates a new Line from references to two points.
impl Line {
    pub fn new(point1: &Point, point2: &Point) -> Self {
        Line {
            point1: *point1,
            point2: *point2,
            color: Line::random_color(),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let p1 = Point::random(width, height);
        let mut p2 = Point::random(width, height);
        while p1 == p2 {
            p2 = Point::random(width, height);
        }
        Line {
            point1: p1,
            point2: p2,
            color: Line::random_color(),
        }
    }

    pub fn dda(&self) -> Vec<Point> {
        let mut points = Vec::new();
        let dx = self.point2.x - self.point1.x;
        let dy = self.point2.y - self.point1.y;
        let quantity = dx.abs().max(dy.abs());
        for i in 0..=quantity {
            let t = (i as f32) / (quantity as f32);
            let x_pnt = (self.point1.x as f32) + (dx as f32) * t;
            let y_pnt = (self.point1.y as f32) + (dy as f32) * t;
            points.push(Point::new(x_pnt.round() as i32, y_pnt.round() as i32));
        }
        points
    }

    fn random_color() -> Color {
        let mut rng = rand::thread_rng();
        Color::rgb(
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
        )
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        for point in self.dda() {
            image.display(point.x, point.y, self.color.clone());
        }
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}
