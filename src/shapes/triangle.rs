use drawing::shapes::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub point1 : Point,
    pub point2 : Point,
    pub point3 : Point,
}

impl Triangle {
    pub fn new(p1: Point, p2: Point, p3: Point) -> Self {
        todo!();
        Self { p1, p2, p3 }
    }
}