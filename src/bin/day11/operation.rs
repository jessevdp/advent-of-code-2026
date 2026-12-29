#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add(i64),
    Reflect(i64),
}

impl Operation {
    pub fn parse(input: &str) -> Self {
        let rhs = input.strip_prefix("acc = ").expect("expected `acc = ...`");

        if let Some(n) = rhs.strip_prefix("acc + ") {
            Self::Add(n.parse().expect("invalid operand"))
        } else if let Some(n) = rhs.strip_suffix(" - acc") {
            Self::Reflect(n.parse().expect("invalid operand"))
        } else {
            panic!("unknown operation: {input}")
        }
    }

    pub fn apply(self, acc: i64) -> i64 {
        match self {
            Operation::Add(n) => acc + n,
            Operation::Reflect(n) => n - acc,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_add_positive() {
        assert_eq!(Operation::parse("acc = acc + 48"), Operation::Add(48));
    }

    #[test]
    fn parse_add_negative() {
        assert_eq!(Operation::parse("acc = acc + -8"), Operation::Add(-8));
    }

    #[test]
    fn parse_reflect() {
        assert_eq!(
            Operation::parse("acc = 1538 - acc"),
            Operation::Reflect(1538)
        );
    }

    #[test]
    fn parse_reflect_negative() {
        assert_eq!(Operation::parse("acc = -5 - acc"), Operation::Reflect(-5));
    }

    #[test]
    fn apply_add() {
        assert_eq!(Operation::Add(10).apply(90), 100);
        assert_eq!(Operation::Add(-3).apply(11), 8);
    }

    #[test]
    fn apply_reflect() {
        assert_eq!(Operation::Reflect(93).apply(8), 85);
        assert_eq!(Operation::Reflect(20).apply(25), -5);
    }
}
