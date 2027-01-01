use std::hash::{BuildHasher, Hash};

use rustc_hash::FxBuildHasher;

pub struct IndexMap<K, V> {
    entries: Vec<(K, V)>,
    table: Vec<Option<usize>>,
}

impl<K, V> Default for IndexMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> IndexMap<K, V> {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            table: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get_index(&self, index: usize) -> Option<(&K, &V)> {
        self.entries.get(index).map(|(k, v)| (k, v))
    }

    pub fn get_index_mut(&mut self, index: usize) -> Option<(&K, &mut V)> {
        self.entries.get_mut(index).map(|(k, v)| (&*k, v))
    }

    pub fn into_entries(self) -> Vec<(K, V)> {
        self.entries
    }
}

impl<K: Eq + Hash, V> IndexMap<K, V> {
    pub fn get_index_of(&self, key: &K) -> Option<usize> {
        if self.table.is_empty() {
            return None;
        }
        self.table[self.find_slot(key)]
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.get_index_of(key).map(|index| &self.entries[index].1)
    }

    pub fn insert_or_get(&mut self, key: K, make_value: impl FnOnce() -> V) -> (usize, bool) {
        if self.table.is_empty() {
            self.grow();
        }

        let mut slot = self.find_slot(&key);
        if let Some(index) = self.table[slot] {
            return (index, false);
        }

        if self.should_grow() {
            self.grow();
            slot = self.find_slot(&key);
        }

        let index = self.entries.len();
        self.entries.push((key, make_value()));
        self.table[slot] = Some(index);
        (index, true)
    }

    fn find_slot(&self, key: &K) -> usize {
        Self::probe_slots(self.table.len(), self.hash_key(key))
            .find(|&slot| match self.table[slot] {
                None => true,
                Some(index) => self.entries[index].0 == *key,
            })
            .expect("table always has an empty slot")
    }

    fn should_grow(&self) -> bool {
        // entries takes up > 70% of table
        (self.entries.len() + 1) * 10 > self.table.len() * 7
    }

    fn grow(&mut self) {
        let new_capacity = if self.table.is_empty() {
            8
        } else {
            self.table.len() * 2
        };

        let mut table = vec![None; new_capacity];

        for (index, (key, _)) in self.entries.iter().enumerate() {
            let slot = Self::probe_slots(table.len(), self.hash_key(key))
                .find(|&slot| table[slot].is_none())
                .expect("new table always has an empty slot");
            table[slot] = Some(index);
        }

        self.table = table;
    }

    fn probe_slots(table_len: usize, hash: usize) -> impl Iterator<Item = usize> {
        let mask = table_len - 1;
        (0..table_len).map(move |step| hash.wrapping_add(step) & mask)
    }

    fn hash_key(&self, key: &K) -> usize {
        FxBuildHasher.hash_one(key) as usize
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct CollidingKey(usize);

    impl Hash for CollidingKey {
        fn hash<H: Hasher>(&self, state: &mut H) {
            0_u8.hash(state);
        }
    }

    #[derive(Debug, PartialEq, Eq, Hash)]
    struct NonCloneKey(usize);

    #[test]
    fn new_map_is_empty() {
        let map: IndexMap<&str, usize> = IndexMap::new();

        assert_eq!(map.len(), 0);
        assert!(map.is_empty());
        assert_eq!(map.get(&"missing"), None);
        assert_eq!(map.get_index_of(&"missing"), None);
        assert_eq!(map.get_index(0), None);
    }

    #[test]
    fn insert_or_get_assigns_sequential_indices_for_new_keys() {
        let mut map = IndexMap::new();

        assert_eq!(map.insert_or_get("a", || 10), (0, true));
        assert_eq!(map.insert_or_get("b", || 20), (1, true));
        assert_eq!(map.insert_or_get("c", || 30), (2, true));
        assert_eq!(map.len(), 3);
        assert!(!map.is_empty());
    }

    #[test]
    fn insert_or_get_returns_existing_index_without_calling_closure() {
        let mut map = IndexMap::new();
        map.insert_or_get("a", || 10);
        map.insert_or_get("b", || 20);

        let result = map.insert_or_get("a", || panic!("should not be called for existing key"));

        assert_eq!(result, (0, false));
        assert_eq!(map.len(), 2);
        assert_eq!(map.get(&"a"), Some(&10));
    }

    #[test]
    fn get_and_get_index_of_find_inserted_keys() {
        let mut map = IndexMap::new();
        map.insert_or_get("alpha", || 1);
        map.insert_or_get("beta", || 2);

        assert_eq!(map.get(&"alpha"), Some(&1));
        assert_eq!(map.get(&"beta"), Some(&2));
        assert_eq!(map.get(&"gamma"), None);

        assert_eq!(map.get_index_of(&"alpha"), Some(0));
        assert_eq!(map.get_index_of(&"beta"), Some(1));
        assert_eq!(map.get_index_of(&"gamma"), None);
    }

    #[test]
    fn get_index_and_get_index_mut_read_and_update_by_index() {
        let mut map = IndexMap::new();
        let (idx, _) = map.insert_or_get("a", || 10);

        assert_eq!(map.get_index(idx), Some((&"a", &10)));
        assert_eq!(map.get_index(1), None);

        let (key, val) = map.get_index_mut(idx).unwrap();
        assert_eq!(key, &"a");
        *val = 99;

        assert_eq!(map.get_index(idx), Some((&"a", &99)));
        assert_eq!(map.get(&"a"), Some(&99));
        assert_eq!(map.get_index_mut(1), None);
    }

    #[test]
    fn resolves_hash_collisions_with_linear_probing() {
        let mut map = IndexMap::new();

        for i in 0..20 {
            assert_eq!(map.insert_or_get(CollidingKey(i), || i * 10), (i, true));
        }

        for i in 0..20 {
            assert_eq!(map.insert_or_get(CollidingKey(i), || 999), (i, false));
            assert_eq!(map.get_index_of(&CollidingKey(i)), Some(i));
            assert_eq!(map.get(&CollidingKey(i)), Some(&(i * 10)));
        }

        assert_eq!(map.get(&CollidingKey(99)), None);
    }

    #[test]
    fn into_entries_preserves_insertion_order_without_clone() {
        let mut map = IndexMap::new();
        map.insert_or_get(NonCloneKey(3), || "first");
        map.insert_or_get(NonCloneKey(1), || "second");
        map.insert_or_get(NonCloneKey(2), || "third");

        let entries = map.into_entries();

        assert_eq!(
            entries,
            vec![
                (NonCloneKey(3), "first"),
                (NonCloneKey(1), "second"),
                (NonCloneKey(2), "third"),
            ]
        );
    }

    #[test]
    fn matches_std_hashmap_across_many_resizes() {
        let mut map = IndexMap::new();
        let mut oracle = HashMap::new();

        for step in 0..1_000_usize {
            let key = (step * 2654435761) % 600;
            let (idx, inserted) = map.insert_or_get(key, || step);

            if let Some(&expected_val) = oracle.get(&key) {
                assert!(!inserted);
                assert_eq!(map.get_index(idx), Some((&key, &expected_val)));
                if step % 3 == 0 {
                    let (_, val) = map.get_index_mut(idx).unwrap();
                    *val = step;
                    oracle.insert(key, step);
                }
            } else {
                assert!(inserted);
                assert_eq!(idx, oracle.len());
                oracle.insert(key, step);
            }

            assert_eq!(map.get_index_of(&key), Some(idx));
            assert_eq!(map.get(&key), oracle.get(&key));
        }

        assert_eq!(map.len(), oracle.len());
        for (&key, &expected_val) in &oracle {
            let idx = map.get_index_of(&key).unwrap();
            assert_eq!(map.get(&key), Some(&expected_val));
            assert_eq!(map.get_index(idx), Some((&key, &expected_val)));
        }
    }
}
