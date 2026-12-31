use crate::solutions::day05::buttons::Button;
use crate::solutions::day05::screen::Screen;

pub struct AppendButton {
    pub value: u64,
}

impl Button for AppendButton {
    fn push(&self, screen: Screen) -> Screen {
        let digits = screen.digits() + &self.value.to_string();
        Screen::from_digits(&digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_zero() {
        let button = AppendButton { value: 3 };
        assert_eq!(button.push(Screen(0)), Screen(3));
    }

    #[test]
    fn appends_to_nonzero() {
        let button = AppendButton { value: 3 };
        assert_eq!(button.push(Screen(3)), Screen(33));
    }
}
