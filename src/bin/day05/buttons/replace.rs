use crate::buttons::Button;
use crate::screen::Screen;

pub struct ReplaceButton {
    pub from: u64,
    pub to: u64,
}

impl Button for ReplaceButton {
    fn push(&self, _screen: Screen) -> Screen {
        todo!()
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
