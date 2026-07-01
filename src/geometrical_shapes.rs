#[path = "shapes/mod.rs"]
mod shapes;

pub use shapes::point::Point;
pub use shapes::line::Line;
pub use shapes::rectangle::Rectangle;
pub use shapes::triangle::Triangle;
pub use shapes::circle::Circle;
pub use shapes::traits::Drawable;
pub use shapes::traits::Displayable;