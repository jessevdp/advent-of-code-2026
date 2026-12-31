use crate::solutions::day05::buttons::Button;
use crate::solutions::day05::screen::Screen;

pub struct OctalButton;

impl Button for OctalButton {
    fn push(&self, screen: Screen) -> Screen {
        let value = screen.value();
        Screen::from_digits(&format!("{value:o}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_octal_digits() {
        let button = OctalButton;
        assert_eq!(button.push(Screen(123)), Screen(173));
        assert_eq!(button.push(Screen(173)), Screen(255));
    }
}
