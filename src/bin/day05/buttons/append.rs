use crate::buttons::Button;
use crate::screen::Screen;

pub struct AppendButton {
    pub value: u64,
}

impl Button for AppendButton {
    fn push(&self, _screen: Screen) -> Screen {
        todo!()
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
