use drawing::shapes::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rectangle {
    pub point1: Point,
    pub point2: Point,
}

impl Rectangle {
    pub fn new(p1: Point, p2: Point) -> Self {
        todo!()
        Self { point1: p1, point2: p2 }
    }
}