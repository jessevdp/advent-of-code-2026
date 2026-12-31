#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Screen(pub u64);

impl Screen {
    pub fn value(&self) -> u64 {
        self.0
    }

    pub fn digits(&self) -> String {
        self.value().to_string()
    }

    pub fn from_digits(digits: &str) -> Self {
        if digits.is_empty() {
            Self(0)
        } else {
            Self(digits.parse().unwrap())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_returns_inner_u64() {
        assert_eq!(Screen(0).value(), 0);
        assert_eq!(Screen(123).value(), 123);
    }

    #[test]
    fn digits_returns_decimal_string() {
        assert_eq!(Screen(0).digits(), "0");
        assert_eq!(Screen(123).digits(), "123");
    }

    #[test]
    fn from_digits_parses_decimal_string() {
        assert_eq!(Screen::from_digits("123"), Screen(123));
        assert_eq!(Screen::from_digits("008"), Screen(8));
        assert_eq!(Screen::from_digits(""), Screen(0));
    }
}
