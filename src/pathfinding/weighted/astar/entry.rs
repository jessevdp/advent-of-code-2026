use std::cmp::Ordering;

pub(super) struct Entry<T> {
    pub(super) cost: usize,
    pub(super) estimated_total: usize,
    pub(super) item: T,
}

impl<T> Entry<T> {
    pub(super) fn new(item: T, cost: usize, heuristic: usize) -> Self {
        Self {
            cost,
            estimated_total: cost + heuristic,
            item,
        }
    }
}

impl<T> PartialEq for Entry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.estimated_total == other.estimated_total && self.cost == other.cost
    }
}

impl<T> Eq for Entry<T> {}

impl<T> PartialOrd for Entry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Entry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimated_total
            .cmp(&self.estimated_total)
            .then_with(|| self.cost.cmp(&other.cost))
    }
}
