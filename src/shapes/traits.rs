use rand::Rng;
use raster::{Color, Image};

/// this trait drawable is the part that we use t0 draw our shapes and defind the col0r.
pub trait Drawable {
    fn draw(&self, image: &mut Image);

    fn color(&self) -> Color  {
        let mut rng = rand::thread_rng();
        Color::rgb(
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
            rng.gen_range(0..=255),
        )
    }
}

/// we use this trait to defind 0ur display method to use it niceley.
pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}