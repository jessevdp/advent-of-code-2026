use std::hash::Hash;

use crate::collections::IndexMap;
use crate::pathfinding::{Path, Reached};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct NodeId {
    index: usize,
}

impl NodeId {
    pub(crate) const START: Self = Self { index: 0 };
}

struct NodeRecord {
    cost: usize,
    parent: Option<NodeId>,
}

pub(crate) struct SearchTree<N> {
    nodes: IndexMap<N, NodeRecord>,
}

impl<N: Eq + Hash> SearchTree<N> {
    pub(crate) fn new(start: N) -> Self {
        let mut nodes = IndexMap::new();
        nodes.insert_or_get(start, || NodeRecord {
            cost: 0,
            parent: None,
        });
        Self { nodes }
    }

    pub(crate) fn with_start(start: N) -> (Self, NodeId) {
        (Self::new(start), NodeId::START)
    }

    pub(crate) fn relax(&mut self, node: N, cost: usize, parent: NodeId) -> Option<NodeId> {
        let make_record = || NodeRecord {
            cost,
            parent: Some(parent),
        };

        let (index, is_new) = self.nodes.insert_or_get(node, make_record);
        if is_new {
            return Some(NodeId { index });
        }

        let (_, record) = self.nodes.get_index_mut(index).unwrap();
        if cost < record.cost {
            *record = make_record();
            return Some(NodeId { index });
        }

        None
    }
}

impl<N> SearchTree<N> {
    pub(crate) fn into_path(self, goal: NodeId) -> Path<N> {
        let mut ids: Vec<NodeId> =
            std::iter::successors(Some(goal), |&id| self.record(id).parent).collect();
        ids.reverse();

        let mut slots: Vec<_> = self.nodes.into_entries().into_iter().map(Some).collect();
        let mut ids = ids.into_iter();

        let start_id = ids.next().expect("chain starts with at least one node");
        let (start_node, _) = slots[start_id.index].take().unwrap();

        ids.fold(Path::from_start(start_node), |path, id| {
            let (node, record) = slots[id.index].take().unwrap();
            path.extend(node, record.cost - path.cost())
        })
    }

    pub(crate) fn into_reached(self, goal: NodeId) -> Reached<N> {
        let mut entries = self.nodes.into_entries();
        assert!(goal.index < entries.len(), "valid NodeId");
        let (node, record) = entries.swap_remove(goal.index);
        Reached {
            node,
            cost: record.cost,
        }
    }

    pub(crate) fn node(&self, id: NodeId) -> &N {
        let (node, _) = self.get(id);
        node
    }

    pub(crate) fn cost(&self, id: NodeId) -> usize {
        let (_, record) = self.get(id);
        record.cost
    }

    fn record(&self, id: NodeId) -> &NodeRecord {
        let (_, record) = self.get(id);
        record
    }

    fn get(&self, id: NodeId) -> (&N, &NodeRecord) {
        self.nodes.get_index(id.index).expect("valid NodeId")
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinding::test_graphs::NonCloneNode;

    use super::*;

    #[test]
    fn new_stores_start_at_zero_cost() {
        let (tree, start) = SearchTree::with_start('A');

        assert_eq!(start, NodeId::START);
        assert_eq!(tree.node(start), &'A');
        assert_eq!(tree.cost(start), 0);
    }

    #[test]
    fn relax_inserts_unseen_node_and_returns_id() {
        let (mut tree, start) = SearchTree::with_start('A');

        let b = tree.relax('B', 3, start).unwrap();

        assert_eq!(tree.node(b), &'B');
        assert_eq!(tree.cost(b), 3);
    }

    #[test]
    fn relax_ignores_equal_or_more_expensive_route() {
        let (mut tree, start) = SearchTree::with_start('A');
        let b = tree.relax('B', 3, start).unwrap();

        assert_eq!(tree.relax('B', 3, start), None);
        assert_eq!(tree.relax('B', 5, start), None);
        assert_eq!(tree.cost(b), 3);
    }

    #[test]
    fn relax_updates_cost_and_parent_when_cheaper_route_found() {
        let (mut tree, start) = SearchTree::with_start('A');
        let c = tree.relax('C', 10, start).unwrap();
        let b = tree.relax('B', 3, start).unwrap();

        let updated = tree.relax('C', 7, b);

        assert_eq!(updated, Some(c));
        assert_eq!(tree.cost(c), 7);
    }

    #[test]
    fn into_path_reconstructs_start_only_path() {
        let (tree, start) = SearchTree::with_start('A');

        let path = tree.into_path(start);

        assert_eq!(path.to_vec(), vec!['A']);
        assert_eq!(path.cost(), 0);
    }

    #[test]
    fn into_path_reconstructs_chain_in_order_without_clone() {
        let (mut tree, start) = SearchTree::with_start(NonCloneNode(0));
        let n1 = tree.relax(NonCloneNode(1), 2, start).unwrap();
        let n2 = tree.relax(NonCloneNode(2), 5, n1).unwrap();

        let path = tree.into_path(n2);

        let ids: Vec<usize> = path.iter().map(|n| n.0).collect();
        assert_eq!(ids, vec![0, 1, 2]);
        assert_eq!(path.cost(), 5);
    }

    #[test]
    fn into_path_follows_updated_parent_after_relax() {
        let (mut tree, start) = SearchTree::with_start('A');
        let c = tree.relax('C', 10, start).unwrap();
        let b = tree.relax('B', 3, start).unwrap();
        tree.relax('C', 7, b);
        let d = tree.relax('D', 9, c).unwrap();

        let path = tree.into_path(d);

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C', 'D']);
        assert_eq!(path.cost(), 9);
    }

    #[test]
    #[should_panic(expected = "valid NodeId")]
    fn node_panics_on_invalid_id() {
        let tree = SearchTree::new('A');

        tree.node(NodeId { index: 1 });
    }

    #[test]
    #[should_panic(expected = "valid NodeId")]
    fn cost_panics_on_invalid_id() {
        let tree = SearchTree::new('A');

        tree.cost(NodeId { index: 1 });
    }

    #[test]
    #[should_panic(expected = "valid NodeId")]
    fn into_path_panics_on_invalid_id() {
        let tree = SearchTree::new('A');

        tree.into_path(NodeId { index: 1 });
    }

    #[test]
    fn into_reached_moves_goal_node_and_cost_without_clone() {
        let (mut tree, start) = SearchTree::with_start(NonCloneNode(0));
        let n1 = tree.relax(NonCloneNode(1), 2, start).unwrap();
        let n2 = tree.relax(NonCloneNode(2), 5, n1).unwrap();

        let reached = tree.into_reached(n2);

        assert_eq!(reached.node, NonCloneNode(2));
        assert_eq!(reached.cost, 5);
    }

    #[test]
    #[should_panic(expected = "valid NodeId")]
    fn into_reached_panics_on_invalid_id() {
        let tree = SearchTree::new('A');

        tree.into_reached(NodeId { index: 1 });
    }
}
