use drawing::shapes::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub point1: Point,
    pub point2: Point,
}

impl Line {
    pub fn new(p1: Point, p2: Point) -> Self {
        Self { point1: p1, point2: p2 }
    }
}