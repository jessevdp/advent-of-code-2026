use std::rc::Rc;

#[derive(Debug)]
struct Step<N> {
    node: N,
    cost: usize,
    len: usize,
    parent: Option<Rc<Step<N>>>,
}

#[derive(Debug)]
pub struct Path<N> {
    step: Rc<Step<N>>,
}

impl<N> Clone for Path<N> {
    fn clone(&self) -> Self {
        Self {
            step: Rc::clone(&self.step),
        }
    }
}

impl<N> Path<N> {
    pub(in crate::pathfinding) fn from_start(node: N) -> Self {
        Self {
            step: Rc::new(Step {
                node,
                cost: 0,
                len: 1,
                parent: None,
            }),
        }
    }

    pub(in crate::pathfinding) fn extend(&self, node: N, edge_cost: usize) -> Self {
        Self {
            step: Rc::new(Step {
                node,
                cost: self.step.cost + edge_cost,
                len: self.step.len + 1,
                parent: Some(Rc::clone(&self.step)),
            }),
        }
    }

    pub fn end(&self) -> &N {
        &self.step.node
    }

    pub fn start(&self) -> &N {
        let mut current = &self.step;
        while let Some(parent) = &current.parent {
            current = parent;
        }
        &current.node
    }

    pub fn cost(&self) -> usize {
        self.step.cost
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.step.len
    }

    pub fn to_vec(&self) -> Vec<N>
    where
        N: Clone,
    {
        self.iter().cloned().collect()
    }

    pub fn iter(&self) -> std::vec::IntoIter<&N> {
        let mut nodes = Vec::with_capacity(self.len());
        let mut current = Some(&self.step);
        while let Some(step) = current {
            nodes.push(&step.node);
            current = step.parent.as_ref();
        }
        nodes.reverse();
        nodes.into_iter()
    }
}

impl<'a, N> IntoIterator for &'a Path<N> {
    type Item = &'a N;
    type IntoIter = std::vec::IntoIter<&'a N>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<N: Clone> IntoIterator for Path<N> {
    type Item = N;
    type IntoIter = std::vec::IntoIter<N>;

    fn into_iter(self) -> Self::IntoIter {
        self.to_vec().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_start_creates_single_node_path_with_zero_cost() {
        let path = Path::from_start('A');

        assert_eq!(path.start(), &'A');
        assert_eq!(path.end(), &'A');
        assert_eq!(path.cost(), 0);
        assert_eq!(path.len(), 1);
    }

    #[test]
    fn extend_accumulates_cost_and_length() {
        let path = Path::from_start('A').extend('B', 3).extend('C', 4);

        assert_eq!(path.start(), &'A');
        assert_eq!(path.end(), &'C');
        assert_eq!(path.cost(), 7);
        assert_eq!(path.len(), 3);
    }

    #[test]
    fn to_vec_returns_nodes_from_start_to_end() {
        let path = Path::from_start('A').extend('B', 3).extend('C', 4);

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C']);
    }

    #[test]
    fn iter_and_for_loop_yield_node_references_in_order() {
        let path = Path::from_start('A').extend('B', 1).extend('C', 2);

        let from_iter: Vec<&char> = path.iter().collect();
        assert_eq!(from_iter, vec![&'A', &'B', &'C']);

        let mut from_loop = Vec::new();
        for node in &path {
            from_loop.push(*node);
        }
        assert_eq!(from_loop, vec!['A', 'B', 'C']);
    }

    #[test]
    fn into_iter_yields_owned_nodes_in_order() {
        let path = Path::from_start('A').extend('B', 1).extend('C', 2);

        let collected: Vec<char> = path.into_iter().collect();
        assert_eq!(collected, vec!['A', 'B', 'C']);
    }

    #[test]
    fn branching_paths_share_prefix_independently() {
        let prefix = Path::from_start('A').extend('B', 2);
        let left = prefix.extend('C', 3);
        let right = prefix.extend('D', 10);

        assert_eq!(left.to_vec(), vec!['A', 'B', 'C']);
        assert_eq!(left.cost(), 5);
        assert_eq!(right.to_vec(), vec!['A', 'B', 'D']);
        assert_eq!(right.cost(), 12);
    }
}
