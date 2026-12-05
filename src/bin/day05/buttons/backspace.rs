use crate::buttons::Button;
use crate::screen::Screen;

pub struct BackspaceButton;

impl Button for BackspaceButton {
    fn push(&self, _screen: Screen) -> Screen {
        todo!()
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
