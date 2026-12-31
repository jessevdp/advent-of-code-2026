use crate::solutions::day11::span::Span;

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

    pub fn matching(self, span: Span) -> Option<Span> {
        let (start, end) = match self {
            Condition::LessThan(n) => (span.start(), n.min(span.end())),
            Condition::GreaterThan(n) => ((n + 1).max(span.start()), span.end()),
        };

        Span::new(start, end)
    }

    pub fn non_matching(self, span: Span) -> Option<Span> {
        let (start, end) = match self {
            Condition::LessThan(n) => (n.max(span.start()), span.end()),
            Condition::GreaterThan(n) => (span.start(), (n + 1).min(span.end())),
        };

        Span::new(start, end)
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

    #[test]
    fn matching_less_than() {
        let cond = Condition::LessThan(10);
        assert_eq!(cond.matching(Span::new(2, 8).unwrap()), Span::new(2, 8));
        assert_eq!(cond.matching(Span::new(5, 15).unwrap()), Span::new(5, 10));
        assert_eq!(cond.matching(Span::new(10, 15).unwrap()), None);
    }

    #[test]
    fn non_matching_less_than() {
        let cond = Condition::LessThan(10);
        assert_eq!(
            cond.non_matching(Span::new(10, 15).unwrap()),
            Span::new(10, 15)
        );
        assert_eq!(
            cond.non_matching(Span::new(5, 15).unwrap()),
            Span::new(10, 15)
        );
        assert_eq!(cond.non_matching(Span::new(2, 10).unwrap()), None);
    }

    #[test]
    fn matching_greater_than() {
        let cond = Condition::GreaterThan(10);
        assert_eq!(cond.matching(Span::new(11, 15).unwrap()), Span::new(11, 15));
        assert_eq!(cond.matching(Span::new(5, 15).unwrap()), Span::new(11, 15));
        assert_eq!(cond.matching(Span::new(5, 11).unwrap()), None);
    }

    #[test]
    fn non_matching_greater_than() {
        let cond = Condition::GreaterThan(10);
        assert_eq!(
            cond.non_matching(Span::new(5, 11).unwrap()),
            Span::new(5, 11)
        );
        assert_eq!(
            cond.non_matching(Span::new(5, 15).unwrap()),
            Span::new(5, 11)
        );
        assert_eq!(cond.non_matching(Span::new(11, 15).unwrap()), None);
    }
}
