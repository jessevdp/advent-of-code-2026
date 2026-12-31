use crate::solutions::day05::buttons::Button;
use crate::solutions::day05::screen::Screen;

pub struct MultiplyButton {
    pub factor: u64,
}

impl Button for MultiplyButton {
    fn push(&self, screen: Screen) -> Screen {
        Screen(screen.value() * self.factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_stays_zero() {
        let button = MultiplyButton { factor: 11 };
        assert_eq!(button.push(Screen(0)), Screen(0));
    }

    #[test]
    fn multiplies_displayed_value() {
        let button = MultiplyButton { factor: 11 };
        assert_eq!(button.push(Screen(123)), Screen(1353));
    }
}
