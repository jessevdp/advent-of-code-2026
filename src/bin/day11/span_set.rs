use crate::condition::Condition;
use crate::operation::Operation;
use crate::span::Span;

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

    pub fn matching(&self, condition: Condition) -> Self {
        let spans = self
            .spans
            .iter()
            .filter_map(|span| condition.matching(*span))
            .collect();

        Self { spans }
    }

    pub fn non_matching(&self, condition: Condition) -> Self {
        let spans = self
            .spans
            .iter()
            .filter_map(|span| condition.non_matching(*span))
            .collect();

        Self { spans }
    }

    pub fn merge(&self, other: &Self) -> Self {
        let mut merged = Vec::<Span>::with_capacity(self.spans.len() + other.spans.len());

        let mut a = self.spans.iter().copied().peekable();
        let mut b = other.spans.iter().copied().peekable();

        while let Some(span) = match (a.peek(), b.peek()) {
            (Some(_), None) => a.next(),
            (None, Some(_)) => b.next(),
            (Some(span_a), Some(span_b)) if span_a.start() < span_b.start() => a.next(),
            (Some(_), Some(_)) => b.next(),
            _ => None,
        } {
            if let Some(prev) = merged.last_mut()
                && span.start() <= prev.end()
            {
                let start = prev.start();
                let end = prev.end().max(span.end());
                *prev = Span::new(start, end).unwrap();
            } else {
                merged.push(span);
            }
        }

        Self { spans: merged }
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
    fn matching_less_than() {
        let input = set(vec![span(1, 4), span(7, 12), span(15, 18)]);
        assert_eq!(
            input.matching(Condition::LessThan(10)).spans(),
            &[span(1, 4), span(7, 10)]
        );
    }

    #[test]
    fn matching_greater_than() {
        let input = set(vec![span(1, 4), span(7, 12), span(15, 18)]);
        assert_eq!(
            input.matching(Condition::GreaterThan(10)).spans(),
            &[span(11, 12), span(15, 18)]
        );
    }

    #[test]
    fn non_matching_less_than() {
        let input = set(vec![span(1, 4), span(7, 12), span(15, 18)]);
        assert_eq!(
            input.non_matching(Condition::LessThan(10)).spans(),
            &[span(10, 12), span(15, 18)]
        );
    }

    #[test]
    fn non_matching_greater_than() {
        let input = set(vec![span(1, 4), span(7, 12), span(15, 18)]);
        assert_eq!(
            input.non_matching(Condition::GreaterThan(10)).spans(),
            &[span(1, 4), span(7, 11)]
        );
    }

    #[test]
    fn merge_disjoint() {
        let a = set(vec![span(1, 3), span(10, 12)]);
        let b = set(vec![span(5, 8), span(15, 18)]);
        assert_eq!(
            a.merge(&b).spans(),
            &[span(1, 3), span(5, 8), span(10, 12), span(15, 18)]
        );
    }

    #[test]
    fn merge_adjacent() {
        let a = set(vec![span(1, 4), span(10, 12)]);
        let b = set(vec![span(4, 7), span(7, 10)]);
        assert_eq!(a.merge(&b).spans(), &[span(1, 12)]);
    }

    #[test]
    fn merge_overlapping() {
        let a = set(vec![span(2, 6), span(10, 15)]);
        let b = set(vec![span(4, 9), span(12, 18)]);
        assert_eq!(a.merge(&b).spans(), &[span(2, 9), span(10, 18)]);
    }

    #[test]
    fn merge_contained() {
        let a = set(vec![span(2, 9)]);
        let b = set(vec![span(3, 5), span(6, 8)]);
        assert_eq!(a.merge(&b).spans(), &[span(2, 9)]);
        assert_eq!(b.merge(&a).spans(), &[span(2, 9)]);
    }

    #[test]
    fn merge_with_empty() {
        let a = set(vec![span(2, 5), span(8, 10)]);
        let empty = set(vec![]);
        assert_eq!(a.merge(&empty).spans(), &[span(2, 5), span(8, 10)]);
        assert_eq!(empty.merge(&a).spans(), &[span(2, 5), span(8, 10)]);
        assert_eq!(empty.merge(&empty).spans(), &[]);
    }
}
