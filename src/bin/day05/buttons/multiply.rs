use crate::buttons::Button;
use crate::screen::Screen;

pub struct MultiplyButton {
    pub factor: u64,
}

impl Button for MultiplyButton {
    fn push(&self, _screen: Screen) -> Screen {
        todo!()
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
