pub mod append;
pub mod backspace;
pub mod divide;
pub mod multiply;
pub mod octal;
pub mod replace;

use crate::solutions::day05::screen::Screen;

pub trait Button {
    fn push(&self, screen: Screen) -> Screen;
}
