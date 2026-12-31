use crate::solutions::day05::buttons::Button;
use crate::solutions::day05::screen::Screen;

pub struct ReplaceButton {
    pub from: u64,
    pub to: u64,
}

impl Button for ReplaceButton {
    fn push(&self, screen: Screen) -> Screen {
        Screen::from_digits(&self.replace(&screen.digits()))
    }
}

impl ReplaceButton {
    fn replace(&self, digits: &str) -> String {
        digits.replace(&self.from.to_string(), &self.to.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_all_occurrences() {
        let button = ReplaceButton { from: 1, to: 8 };
        assert_eq!(button.push(Screen(101)), Screen(808));
    }

    #[test]
    fn replaces_zero() {
        let button = ReplaceButton { from: 0, to: 8 };
        assert_eq!(button.push(Screen(0)), Screen(8));
    }
}
