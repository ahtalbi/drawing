use raster::{Color, Image};

/// this trait drawable is the part that we use t0 draw our shapes and defind the col0r.
pub trait Drawable {
    fn draw(&self, image: &mut Image);

    fn color(&self) -> Color  {
        Color::white()
    }
}

/// we use this trait to defind 0ur display method to use it niceley.
pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}