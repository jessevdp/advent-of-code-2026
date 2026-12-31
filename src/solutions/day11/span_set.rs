use crate::solutions::day11::condition::Condition;
use crate::solutions::day11::operation::Operation;
use crate::solutions::day11::span::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanSet {
    spans: Vec<Span>,
}

impl SpanSet {
    pub fn single(value: i64) -> Self {
        Self {
            spans: vec![Span::single(value)],
        }
    }

    #[cfg(test)]
    pub fn from_sorted(spans: Vec<Span>) -> Self {
        Self { spans }
    }

    pub fn apply(mut self, operation: Operation) -> Self {
        for span in &mut self.spans {
            *span = operation.apply_span(*span);
        }

        if matches!(operation, Operation::Reflect(_)) {
            self.spans.reverse();
        }

        self
    }

    pub fn apply_if(&self, operation: Operation, condition: Condition) -> Self {
        let skipped = self
            .spans
            .iter()
            .filter_map(|span| condition.non_matching(*span));

        let ran = self
            .spans
            .iter()
            .filter_map(|span| condition.matching(operation.apply_span(*span)));

        let capacity = self.spans.len() * 2;

        match (condition, operation) {
            (Condition::LessThan(_), Operation::Add(_)) => Self::stitch(ran, skipped, capacity),
            (Condition::LessThan(_), Operation::Reflect(_)) => {
                Self::stitch(ran.rev(), skipped, capacity)
            }
            (Condition::GreaterThan(_), Operation::Add(_)) => Self::stitch(skipped, ran, capacity),
            (Condition::GreaterThan(_), Operation::Reflect(_)) => {
                Self::stitch(skipped, ran.rev(), capacity)
            }
        }
    }

    fn stitch(
        left: impl Iterator<Item = Span>,
        mut right: impl Iterator<Item = Span>,
        capacity: usize,
    ) -> Self {
        let mut spans = Vec::with_capacity(capacity);
        spans.extend(left);
        if let Some(first) = right.next() {
            if let Some(prev) = spans.last_mut()
                && first.start() == prev.end()
            {
                *prev = Span::new(prev.start(), first.end()).unwrap();
            } else {
                spans.push(first);
            }
        }
        spans.extend(right);
        Self { spans }
    }

    #[cfg(test)]
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    pub fn len(&self) -> usize {
        self.spans.iter().map(|span| span.len()).sum()
    }

    #[cfg(test)]
    pub fn values(&self) -> impl Iterator<Item = i64> + '_ {
        self.spans.iter().flat_map(|span| span.values())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: i64, end: i64) -> Span {
        Span::new(start, end).unwrap()
    }

    fn set(spans: Vec<Span>) -> SpanSet {
        SpanSet { spans }
    }

    #[test]
    fn span_set_single() {
        let set = SpanSet::single(2026);
        assert_eq!(set.spans(), &[span(2026, 2027)]);
    }

    #[test]
    fn span_set_len_sums_spans() {
        let set = set(vec![span(2, 5), span(10, 14)]);
        assert_eq!(set.len(), 7);
    }

    #[test]
    fn span_set_values() {
        let set = set(vec![span(2, 4), span(7, 10)]);
        assert_eq!(set.values().collect::<Vec<_>>(), vec![2, 3, 7, 8, 9]);
    }

    #[test]
    fn apply_add() {
        let input = set(vec![span(1, 4), span(10, 12)]);
        assert_eq!(
            input.apply(Operation::Add(3)).spans(),
            &[span(4, 7), span(13, 15)]
        );
        assert_eq!(set(vec![]).apply(Operation::Add(3)).spans(), &[]);
    }

    #[test]
    fn apply_reflect_reverses_order() {
        let input = set(vec![span(1, 4), span(10, 12)]);
        assert_eq!(
            input.apply(Operation::Reflect(20)).spans(),
            &[span(9, 11), span(17, 20)]
        );
        assert_eq!(set(vec![]).apply(Operation::Reflect(20)).spans(), &[]);
    }

    #[test]
    fn apply_if_add_stitches_branches() {
        let input = set(vec![span(1, 4), span(6, 13), span(15, 19)]);
        assert_eq!(
            input
                .apply_if(Operation::Add(-3), Condition::LessThan(10))
                .spans(),
            &[span(-2, 1), span(3, 13), span(15, 19)]
        );
    }

    #[test]
    fn apply_if_reflect_keeps_sorted_order() {
        let input = set(vec![span(2, 4), span(5, 7)]);
        assert_eq!(
            input
                .apply_if(Operation::Reflect(15), Condition::GreaterThan(8))
                .spans(),
            &[span(2, 4), span(5, 7), span(9, 11), span(12, 14)]
        );
    }

    #[test]
    fn apply_if_reflect_stitches_at_threshold() {
        let input = set(vec![span(2, 9), span(10, 12)]);
        assert_eq!(
            input
                .apply_if(Operation::Reflect(15), Condition::LessThan(10))
                .spans(),
            &[span(4, 6), span(7, 12)]
        );
    }

    #[test]
    fn apply_if_only_ran_or_only_skipped() {
        let only_ran = set(vec![span(5, 8)]);
        assert_eq!(
            only_ran
                .apply_if(Operation::Add(-3), Condition::LessThan(10))
                .spans(),
            &[span(2, 5)]
        );

        let only_skipped = set(vec![span(15, 20)]);
        assert_eq!(
            only_skipped
                .apply_if(Operation::Add(-3), Condition::LessThan(10))
                .spans(),
            &[span(15, 20)]
        );
    }

    #[test]
    fn apply_if_empty_or_impossible() {
        assert_eq!(
            set(vec![])
                .apply_if(Operation::Add(-3), Condition::LessThan(10))
                .spans(),
            &[]
        );

        assert_eq!(
            set(vec![span(7, 10)])
                .apply_if(Operation::Add(3), Condition::LessThan(10))
                .spans(),
            &[]
        );
    }
}
