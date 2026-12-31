use crate::solutions::day05::buttons::Button;
use crate::solutions::day05::screen::Screen;

pub struct BackspaceButton;

impl Button for BackspaceButton {
    fn push(&self, screen: Screen) -> Screen {
        let mut digits = screen.digits();
        digits.pop();
        Screen::from_digits(&digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_rightmost_digit() {
        let button = BackspaceButton;
        assert_eq!(button.push(Screen(26)), Screen(2));
        assert_eq!(button.push(Screen(2)), Screen(0));
        assert_eq!(button.push(Screen(0)), Screen(0));
    }
}
