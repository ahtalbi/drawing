use super::point::Point;
use super::traits::Drawable;
use rand::Rng;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Circle {
    pub center: Point,
    pub radius: i32,
    pub color: Color,
}

impl Circle {
    pub fn new(center: Point, radius: i32) -> Self {
        let mut rng = rand::thread_rng();

        Self {
            center,
            radius,
            color: Color::rgb(
                rng.gen_range(0..255),
                rng.gen_range(0..255),
                rng.gen_range(0..255),
            ),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();

        Self {
            center: Point::random(width, height),
            radius: rng.gen_range(10..300),
            color: Color::rgb(
                rng.gen_range(0..=255),
                rng.gen_range(0..=255),
                rng.gen_range(0..=255),
            ),
        }
    }


    pub fn midpoint_circle(&self) -> Vec<Point> {
        let mut points = Vec::new();

        let mut x = 0;
        let mut y = self.radius;
        let mut d = 1 - self.radius;

        while x <= y {
            points.push(Point::new(self.center.x + x, self.center.y + y));
            points.push(Point::new(self.center.x - x, self.center.y + y));
            points.push(Point::new(self.center.x + x, self.center.y - y));
            points.push(Point::new(self.center.x - x, self.center.y - y));

            points.push(Point::new(self.center.x + y, self.center.y + x));
            points.push(Point::new(self.center.x - y, self.center.y + x));
            points.push(Point::new(self.center.x + y, self.center.y - x));
            points.push(Point::new(self.center.x - y, self.center.y - x));

            x += 1;

            if d < 0 {
                d += 2 * x + 1;
            } else {
                y -= 1;
                d += 2 * (x - y) + 1;
            }
        }

        points
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        for point in self.midpoint_circle() {
            if point.x >= 0
                && point.x < image.width
                && point.y >= 0
                && point.y < image.height
            {
                image
                    .set_pixel(point.x, point.y, self.color())
                    .unwrap();
            }
        }
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}