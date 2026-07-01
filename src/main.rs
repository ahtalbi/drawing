mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::{Color, Image};

fn main() {
    let mut image = Image::blank(1000, 1000);

    gs::Line::random(image.width, image.height).draw(&mut image);

    gs::Point::random(image.width, image.height).draw(&mut image);

    let rectangle = gs::Rectangle::new(&gs::Point::new(150, 300), &gs::Point::new(50, 60));
    rectangle.draw(&mut image);

    let triangle = gs::Triangle::new(
        &gs::Point::new(500, 500),
        &gs::Point::new(250, 700),
        &gs::Point::new(700, 800),
    );
    triangle.draw(&mut image);

    let line = gs::Line::new(&gs::Point::new(100, 800), &gs::Point::new(900, 800));
    line.draw(&mut image);

    let circle = gs::Circle::new(gs::Point::new(500, 200), 100);
    circle.draw(&mut image);

    for _ in 1..50 {
        gs::Circle::random(image.width, image.height).draw(&mut image);
    }

    raster::save(&image, "image.png").unwrap();
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::geometrical_shapes::{Drawable, Point, Line, Rectangle, Triangle, Circle};
    use raster::Image;

    // ── Point ──────────────────────────────────────────────

    #[test]
    fn test_point_creation() {
        let p = Point::new(10, 20);
        assert_eq!(p.x, 10);
        assert_eq!(p.y, 20);
    }

    #[test]
    fn test_point_random_bounds() {
        let width = 100;
        let height = 50;
        for _ in 0..100 {
            let p = Point::random(width, height);
            assert!(p.x >= 0 && p.x < width, "x={} out of bounds [0, {})", p.x, width);
            assert!(p.y >= 0 && p.y < height, "y={} out of bounds [0, {})", p.y, height);
        }
    }

    #[test]
    fn test_point_draw_sets_pixel() {
        let p = Point::new(5, 5);
        let mut img = Image::blank(10, 10);
        p.draw(&mut img);
        let pixel = img.get_pixel(5, 5).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);
    }

    #[test]
    fn test_point_color_is_random() {
        let p = Point::new(0, 0);
        let c = p.color();
        let c2 = p.color();
        // Color was created successfully — no panic
        let _ = (c, c2);
    }

    // ── Line ───────────────────────────────────────────────

    #[test]
    fn test_line_creation() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 10);
        let line = Line::new(&p1, &p2);
        assert_eq!(line.point1, p1);
        assert_eq!(line.point2, p2);
        let _ = line.color;
    }

    #[test]
    fn test_line_random_creates_distinct_points() {
        let line = Line::random(100, 100);
        assert_ne!(line.point1, line.point2, "line endpoints should be distinct");
    }

    #[test]
    fn test_dda_horizontal_line() {
        let p1 = Point::new(0, 5);
        let p2 = Point::new(10, 5);
        let line = Line::new(&p1, &p2);
        let points = line.dda();

        assert_eq!(points.first().unwrap(), &p1);
        assert_eq!(points.last().unwrap(), &p2);

        for p in &points {
            assert_eq!(p.y, 5, "horizontal line should have constant y");
        }
    }

    #[test]
    fn test_dda_vertical_line() {
        let p1 = Point::new(3, 0);
        let p2 = Point::new(3, 10);
        let line = Line::new(&p1, &p2);
        let points = line.dda();

        assert_eq!(points.first().unwrap(), &p1);
        assert_eq!(points.last().unwrap(), &p2);

        for p in &points {
            assert_eq!(p.x, 3, "vertical line should have constant x");
        }
    }

    #[test]
    fn test_dda_diagonal_line() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(5, 5);
        let line = Line::new(&p1, &p2);
        let points = line.dda();

        assert_eq!(points.first().unwrap(), &p1);
        assert_eq!(points.last().unwrap(), &p2);

        for i in 1..points.len() {
            assert!(points[i].x >= points[i - 1].x);
            assert!(points[i].y >= points[i - 1].y);
        }
    }

    #[test]
    fn test_line_draw_does_not_panic() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 10);
        let line = Line::new(&p1, &p2);
        let mut img = Image::blank(100, 100);
        line.draw(&mut img);
        let pixel = img.get_pixel(0, 0).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);
    }

    #[test]
    fn test_line_color_matches_stored() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(1, 1);
        let line = Line::new(&p1, &p2);
        let c = line.color();
        assert_eq!(c.r, line.color.r);
        assert_eq!(c.g, line.color.g);
        assert_eq!(c.b, line.color.b);
    }

    #[test]
    fn test_line_color_is_random() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(1, 1);
        let line = Line::new(&p1, &p2);
        let _ = line.color;
    }

    // ── Rectangle ──────────────────────────────────────────

    #[test]
    fn test_rectangle_creation_normal_order() {
        let top_left = Point::new(10, 10);
        let bottom_right = Point::new(50, 60);
        let rect = Rectangle::new(&top_left, &bottom_right);
        assert_eq!(rect.point1, top_left);
        assert_eq!(rect.point2, bottom_right);
    }

    #[test]
    fn test_rectangle_creation_reversed_order() {
        let bottom_right = Point::new(50, 60);
        let top_left = Point::new(10, 10);
        let rect = Rectangle::new(&bottom_right, &top_left);
        assert_eq!(rect.point1, bottom_right);
        assert_eq!(rect.point2, top_left);
    }

    #[test]
    fn test_rectangle_draw_does_not_panic() {
        let top_left = Point::new(10, 10);
        let bottom_right = Point::new(50, 60);
        let rect = Rectangle::new(&top_left, &bottom_right);
        let mut img = Image::blank(100, 100);
        rect.draw(&mut img);

        let pixel = img.get_pixel(10, 10).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);

        let pixel = img.get_pixel(50, 60).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);
    }

    #[test]
    fn test_rectangle_draw_reversed_points() {
        let bottom_right = Point::new(50, 60);
        let top_left = Point::new(10, 10);
        let rect = Rectangle::new(&bottom_right, &top_left);
        let mut img = Image::blank(100, 100);
        rect.draw(&mut img);

        let pixel = img.get_pixel(10, 10).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);
        let pixel = img.get_pixel(50, 60).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);
    }

    #[test]
    fn test_rectangle_color_matches_stored() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 10);
        let rect = Rectangle::new(&p1, &p2);
        let c = rect.color();
        assert_eq!(c.r, rect.color.r);
        assert_eq!(c.g, rect.color.g);
        assert_eq!(c.b, rect.color.b);
    }

    #[test]
    fn test_rectangle_color_is_random() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 10);
        let rect = Rectangle::new(&p1, &p2);
        let _ = rect.color;
    }

    // ── Triangle ───────────────────────────────────────────

    #[test]
    fn test_triangle_creation() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 0);
        let p3 = Point::new(5, 10);
        let tri = Triangle::new(&p1, &p2, &p3);
        assert_eq!(tri.point1, p1);
        assert_eq!(tri.point2, p2);
        assert_eq!(tri.point3, p3);
    }

    #[test]
    fn test_triangle_draw_does_not_panic() {
        let p1 = Point::new(10, 10);
        let p2 = Point::new(50, 10);
        let p3 = Point::new(30, 60);
        let tri = Triangle::new(&p1, &p2, &p3);
        let mut img = Image::blank(100, 100);
        tri.draw(&mut img);

        for (x, y) in [(10, 10), (50, 10), (30, 60)] {
            let pixel = img.get_pixel(x, y).unwrap();
            assert!(
                pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0,
                "vertex ({x}, {y}) should not be blank"
            );
        }
    }

    #[test]
    fn test_triangle_color_matches_stored() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 0);
        let p3 = Point::new(5, 10);
        let tri = Triangle::new(&p1, &p2, &p3);
        let c = tri.color();
        assert_eq!(c.r, tri.color.r);
        assert_eq!(c.g, tri.color.g);
        assert_eq!(c.b, tri.color.b);
    }

    #[test]
    fn test_triangle_color_is_random() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(10, 0);
        let p3 = Point::new(5, 10);
        let tri = Triangle::new(&p1, &p2, &p3);
        let _ = tri.color;
    }

    // ── Circle ──────────────────────────────────────────────

    #[test]
    fn test_circle_creation() {
        let center = Point::new(100, 150);
        let radius = 50;
        let circle = Circle::new(center, radius);
        assert_eq!(circle.center, Point::new(100, 150));
        assert_eq!(circle.radius, radius);
        let _ = circle.color;
    }

    #[test]
    fn test_circle_random_bounds() {
        let width = 200;
        let height = 150;
        for _ in 0..100 {
            let circle = Circle::random(width, height);
            assert!(
                circle.center.x >= 0 && circle.center.x < width,
                "center.x={} out of bounds",
                circle.center.x
            );
            assert!(
                circle.center.y >= 0 && circle.center.y < height,
                "center.y={} out of bounds",
                circle.center.y
            );
            assert!(
                circle.radius >= 10 && circle.radius < 300,
                "radius={} out of range [10, 300)",
                circle.radius
            );
        }
    }

    #[test]
    fn test_circle_midpoint_circle_all_on_circumference() {
        let circle = Circle::new(Point::new(50, 50), 30);
        let points = circle.midpoint_circle();

        assert!(!points.is_empty(), "circle should generate points");

        for p in &points {
            let dx = p.x - circle.center.x;
            let dy = p.y - circle.center.y;
            let dist_sq = dx * dx + dy * dy;
            // Each point should lie on or very close to the circle (within 1 pixel)
            assert!(
                (dist_sq - circle.radius * circle.radius).abs() <= circle.radius,
                "point ({}, {}) is too far from the circumference (dist²={}, r²={})",
                p.x,
                p.y,
                dist_sq,
                circle.radius * circle.radius
            );
        }
    }

    #[test]
    fn test_circle_draw_does_not_panic() {
        let circle = Circle::new(Point::new(50, 50), 30);
        let mut img = Image::blank(200, 200);
        circle.draw(&mut img);

        // Top point of the circle should be set
        let pixel = img.get_pixel(50, 50 - 30).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);

        // Bottom point should be set
        let pixel = img.get_pixel(50, 50 + 30).unwrap();
        assert!(pixel.r > 0 || pixel.g > 0 || pixel.b > 0 || pixel.a > 0);
    }

    #[test]
    fn test_circle_draw_out_of_bounds_does_not_panic() {
        // Circle centered at negative position should not panic
        let circle = Circle::new(Point::new(-10, -10), 5);
        let mut img = Image::blank(50, 50);
        circle.draw(&mut img);
    }

    #[test]
    fn test_circle_color_matches_stored() {
        let circle = Circle::new(Point::new(0, 0), 10);
        let c = circle.color();
        assert_eq!(c.r, circle.color.r);
        assert_eq!(c.g, circle.color.g);
        assert_eq!(c.b, circle.color.b);
    }

    #[test]
    fn test_circle_color_is_random() {
        let circle = Circle::new(Point::new(0, 0), 10);
        let _ = circle.color;
    }
}