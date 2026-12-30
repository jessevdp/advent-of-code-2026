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

    pub fn from_spans(mut spans: Vec<Span>) -> Self {
        spans.sort_unstable_by_key(|span| span.start());

        let mut stitched = Vec::<Span>::new();
        for span in spans {
            if let Some(prev) = stitched.last_mut()
                && span.start() <= prev.end()
            {
                *prev = Span::new(prev.start(), span.end()).unwrap();
            } else {
                stitched.push(span);
            }
        }

        Self { spans: stitched }
    }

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

    #[test]
    fn span_set_single() {
        let set = SpanSet::single(2026);
        assert_eq!(set.spans(), &[span(2026, 2027)]);
    }

    #[test]
    fn span_set_from_spans_empty() {
        let set = SpanSet::from_spans(vec![]);
        assert_eq!(set.spans(), &[]);
    }

    #[test]
    fn span_set_from_spans_sorts_disjoint() {
        let set = SpanSet::from_spans(vec![span(10, 12), span(2, 5), span(7, 8)]);
        assert_eq!(set.spans(), &[span(2, 5), span(7, 8), span(10, 12)]);
    }

    #[test]
    fn span_set_from_spans_stitches_adjacent() {
        let set = SpanSet::from_spans(vec![span(5, 8), span(2, 5)]);
        assert_eq!(set.spans(), &[span(2, 8)]);
    }

    #[test]
    fn span_set_from_spans_stitches_overlapping() {
        let set = SpanSet::from_spans(vec![span(2, 6), span(4, 9), span(3, 5)]);
        assert_eq!(set.spans(), &[span(2, 9)]);
    }

    #[test]
    fn span_set_len_sums_spans() {
        let set = SpanSet {
            spans: vec![span(2, 5), span(10, 14)],
        };
        assert_eq!(set.len(), 7);
    }

    #[test]
    fn span_set_values() {
        let set = SpanSet {
            spans: vec![span(2, 4), span(7, 10)],
        };
        assert_eq!(set.values().collect::<Vec<_>>(), vec![2, 3, 7, 8, 9]);
    }
}
