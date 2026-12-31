use crate::solutions::day11::span::Span;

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

    pub fn apply_span(self, span: Span) -> Span {
        let start = self.apply(span.start());
        let end = self.apply(span.end());

        match self {
            Operation::Add(_) => Span::new(start, end).unwrap(),
            Operation::Reflect(_) => Span::new(end + 1, start + 1).unwrap(),
        }
    }

    pub fn inverse(self) -> Self {
        match self {
            Self::Add(n) => Self::Add(-n),
            Self::Reflect(n) => Self::Reflect(n),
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

    #[test]
    fn inverse_add() {
        assert_eq!(Operation::Add(3).inverse(), Operation::Add(-3));
        assert_eq!(Operation::Add(-8).inverse(), Operation::Add(8));
    }

    #[test]
    fn inverse_reflect() {
        assert_eq!(Operation::Reflect(15).inverse(), Operation::Reflect(15));
        assert_eq!(Operation::Reflect(-5).inverse(), Operation::Reflect(-5));
    }

    #[test]
    fn inverse_undoes_apply() {
        let add = Operation::Add(48);
        assert_eq!(add.inverse().apply(add.apply(11)), 11);

        let reflect = Operation::Reflect(93);
        assert_eq!(reflect.inverse().apply(reflect.apply(11)), 11);
    }

    #[test]
    fn apply_span_add() {
        let span = Span::new(2, 5).unwrap();
        assert_eq!(Operation::Add(3).apply_span(span), Span::new(5, 8).unwrap());
        assert_eq!(
            Operation::Add(-8).apply_span(span),
            Span::new(-6, -3).unwrap()
        );
    }

    #[test]
    fn apply_span_reflect() {
        let span = Span::new(2, 5).unwrap();
        assert_eq!(
            Operation::Reflect(10).apply_span(span),
            Span::new(6, 9).unwrap()
        );

        let single = Span::single(5);
        assert_eq!(Operation::Reflect(20).apply_span(single), Span::single(15));
    }
}
