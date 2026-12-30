#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    start: i64,
    end: i64,
}

impl Span {
    pub fn new(start: i64, end: i64) -> Option<Self> {
        if start < end {
            Some(Self { start, end })
        } else {
            None
        }
    }

    pub fn single(value: i64) -> Self {
        Self {
            start: value,
            end: value + 1,
        }
    }

    pub fn start(self) -> i64 {
        self.start
    }

    pub fn end(self) -> i64 {
        self.end
    }

    pub fn len(self) -> usize {
        (self.end - self.start) as usize
    }

    #[cfg(test)]
    pub fn values(self) -> std::ops::Range<i64> {
        self.start..self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: i64, end: i64) -> Span {
        Span { start, end }
    }

    #[test]
    fn span_new_valid() {
        let s = Span::new(2, 5).expect("expected valid span");
        assert_eq!(s.start(), 2);
        assert_eq!(s.end(), 5);
    }

    #[test]
    fn span_new_empty_or_inverted_is_none() {
        assert_eq!(Span::new(5, 5), None);
        assert_eq!(Span::new(6, 5), None);
    }

    #[test]
    fn span_single() {
        assert_eq!(Span::single(10), span(10, 11));
    }

    #[test]
    fn span_len() {
        assert_eq!(span(2, 5).len(), 3);
        assert_eq!(span(-4, 2).len(), 6);
        assert_eq!(span(10, 11).len(), 1);
    }

    #[test]
    fn span_values() {
        assert_eq!(span(2, 5).values().collect::<Vec<_>>(), vec![2, 3, 4]);
    }
}
