use crate::solutions::day05::buttons::Button;
use crate::solutions::day05::screen::Screen;

pub struct DivideButton {
    pub divisor: u64,
}

impl Button for DivideButton {
    fn push(&self, screen: Screen) -> Screen {
        Screen(screen.value() / self.divisor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_and_rounds_down() {
        let button = DivideButton { divisor: 7 };
        assert_eq!(button.push(Screen(118)), Screen(16));
        assert_eq!(button.push(Screen(16)), Screen(2));
    }
}
