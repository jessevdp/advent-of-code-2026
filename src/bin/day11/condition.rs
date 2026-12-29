#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    pub fn parse(input: &str) -> Self {
        if let Some(n) = input.strip_prefix("acc < ") {
            Self::LessThan(n.parse().expect("invalid condition threshold"))
        } else if let Some(n) = input.strip_prefix("acc > ") {
            Self::GreaterThan(n.parse().expect("invalid condition threshold"))
        } else {
            panic!("unknown condition: {input}")
        }
    }

    pub fn matches(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(n) => acc < n,
            Condition::GreaterThan(n) => acc > n,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_less_than() {
        assert_eq!(Condition::parse("acc < 460"), Condition::LessThan(460));
    }

    #[test]
    fn parse_greater_than() {
        assert_eq!(Condition::parse("acc > 1055"), Condition::GreaterThan(1055));
    }

    #[test]
    fn parse_negative_threshold() {
        assert_eq!(Condition::parse("acc < -10"), Condition::LessThan(-10));
    }

    #[test]
    fn matches_less_than() {
        let condition = Condition::LessThan(10);
        assert!(condition.matches(9));
        assert!(!condition.matches(10));
        assert!(!condition.matches(11));
    }

    #[test]
    fn matches_greater_than() {
        let condition = Condition::GreaterThan(10);
        assert!(!condition.matches(9));
        assert!(!condition.matches(10));
        assert!(condition.matches(11));
    }
}
