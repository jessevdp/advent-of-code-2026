use crate::buttons::Button;
use crate::screen::Screen;

pub struct OctalButton;

impl Button for OctalButton {
    fn push(&self, _screen: Screen) -> Screen {
        todo!()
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
