use super::line::Line;
use super::point::Point;
use super::traits::Drawable;
use rand::Rng;
use raster::{Color, Image};

#[derive(Debug)]
pub struct Rectangle {
    pub point1: Point,
    pub point2: Point,
    pub color: Color,
}

/// Creates a new Rectangle from references to two opposite-corner points.
/// Works correctly even if the points are given in reverse order (e.g., bottom-right before top-left).
impl Rectangle {
    pub fn new(point1: &Point, point2: &Point) -> Self {
        Self {
            point1: *point1,
            point2: *point2,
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

// Compute the four corners regardless of which corner each input point represents.
// Using min/max ensures correct results even with reversed point order.
impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let min_x = self.point1.x.min(self.point2.x);
        let max_x = self.point1.x.max(self.point2.x);
        let min_y = self.point1.y.min(self.point2.y);
        let max_y = self.point1.y.max(self.point2.y);

        let top_left = Point::new(min_x, min_y);
        let top_right = Point::new(max_x, min_y);
        let bottom_right = Point::new(max_x, max_y);
        let bottom_left = Point::new(min_x, max_y);

        // Draw the four edges: top → right → bottom → left
        let edges = [
            // Top edge: top-left → top-right
            Line {
                point1: top_left,
                point2: top_right,
                color: self.color.clone(),
            },
            // Right edge: top-right → bottom-right
            Line {
                point1: top_right,
                point2: bottom_right,
                color: self.color.clone(),
            },
            // Bottom edge: bottom-right → bottom-left
            Line {
                point1: bottom_right,
                point2: bottom_left,
                color: self.color.clone(),
            },
            // Left edge: bottom-left → top-left (closes the rectangle)
            Line {
                point1: bottom_left,
                point2: top_left,
                color: self.color.clone(),
            },
        ];

        for edge in &edges {
            edge.draw(image);
        }
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}
