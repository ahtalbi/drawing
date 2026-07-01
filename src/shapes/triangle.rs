use super::line::Line;
use super::point::Point;
use super::traits::Drawable;
use rand::Rng;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Triangle {
    pub point1: Point,
    pub point2: Point,
    pub point3: Point,
    pub color: Color,
}

/// Creates a new Triangle from references to three points.
/// The triangle is drawn with a distinct green color.
impl Triangle {
    pub fn new(point1: &Point, point2: &Point, point3: &Point) -> Self {
        Self {
            point1: *point1,
            point2: *point2,
            point3: *point3,
            color: Self::random_color(),
        }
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

// Draw the three edges of the triangle by creating temporary Line instances.
// Each edge connects two vertices: (p1→p2), (p2→p3), (p3→p1)
impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        let edge1 = Line {
            point1: self.point1,
            point2: self.point2,
            color: self.color.clone(),
        };
        let edge2 = Line {
            point1: self.point2,
            point2: self.point3,
            color: self.color.clone(),
        };
        let edge3 = Line {
            point1: self.point3,
            point2: self.point1,
            color: self.color.clone(),
        };

        edge1.draw(image);
        edge2.draw(image);
        edge3.draw(image);
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}
