//! Entries kept in the order they were inserted, within a count and a byte cap. A hit does not
//! refresh an entry's place: the oldest entry not pinned is given up first, and an insertion
//! that only pinned entries could make room for is dropped, changing nothing.
use std::collections::BTreeMap;

#[derive(Debug)]
pub(super) struct Fifo<K, V> {
    entries: BTreeMap<K, (u64, usize, V)>,
    order: BTreeMap<u64, K>,
    next: u64,
    bytes: usize,
    caps: (usize, usize),
}

impl<K: Ord + Clone, V> Fifo<K, V> {
    /// Holds at most `count` entries and `bytes` bytes.
    pub fn new(count: usize, bytes: usize) -> Self {
        Self {
            entries: BTreeMap::new(),
            order: BTreeMap::new(),
            next: 0,
            bytes: 0,
            caps: (count, bytes),
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key).map(|(_, _, value)| value)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (order, bytes, value) = self.entries.remove(key)?;
        self.order.remove(&order);
        self.bytes -= bytes;
        Some(value)
    }

    /// Inserts `value` of `bytes` under `key`, which holds none, giving up the oldest entries
    /// `pinned` leaves until it fits: those given up, or `None` if it cannot fit.
    pub fn insert(
        &mut self,
        key: K,
        value: V,
        bytes: usize,
        pinned: impl Fn(&V) -> bool,
    ) -> Option<Vec<(K, V)>> {
        assert!(!self.entries.contains_key(&key), "one entry a key");
        let (count_cap, byte_cap) = self.caps;
        let fits = |count: usize, held: usize| count < count_cap && held + bytes <= byte_cap;
        let (mut count, mut held) = (self.entries.len(), self.bytes);
        let mut oldest = Vec::new();
        for key in self.order.values() {
            if fits(count, held) {
                break;
            }
            let (_, size, value) = &self.entries[key];
            if !pinned(value) {
                oldest.push(key.clone());
                (count, held) = (count - 1, held - size);
            }
        }
        if !fits(count, held) {
            return None;
        }
        let given_up = oldest.into_iter().filter_map(|key| {
            let value = self.remove(&key)?;
            Some((key, value))
        });
        let given_up = given_up.collect();
        self.order.insert(self.next, key.clone());
        self.entries.insert(key, (self.next, bytes, value));
        (self.next, self.bytes) = (self.next + 1, self.bytes + bytes);
        Some(given_up)
    }

    pub fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries.iter().map(|(key, (_, _, value))| (key, value))
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_unpinned_entries_are_given_up_and_a_hit_keeps_its_place() {
        let unpinned = |_: &u32| false;
        let mut fifo = Fifo::new(3, 10);
        for key in [1, 2, 3] {
            assert_eq!(fifo.insert(key, key * 10, 2, unpinned), Some(vec![]));
        }
        assert_eq!(fifo.get(&1), Some(&10), "a hit");
        // A fourth entry passes the count: the oldest goes, though it was just read.
        assert_eq!(fifo.insert(4, 40, 2, unpinned), Some(vec![(1, 10)]));
        // Seven bytes pass the bytes held, 6 of 10: the two oldest go.
        assert_eq!(
            fifo.insert(5, 50, 7, unpinned),
            Some(vec![(2, 20), (3, 30)])
        );
        assert_eq!((fifo.entries.len(), fifo.bytes), (2, 9));
        assert_eq!(fifo.insert(6, 60, 11, unpinned), None, "past the byte cap");
        assert_eq!(fifo.remove(&5), Some(50));
        assert_eq!((fifo.entries.len(), fifo.bytes, fifo.get(&5)), (1, 2, None));
    }

    #[test]
    fn pinned_entries_are_passed_over_and_an_insertion_only_they_could_fit_is_dropped() {
        let mut fifo = Fifo::new(3, 100);
        for key in [1, 2, 3] {
            fifo.insert(key, key, 1, |_| false);
        }
        let pinned = |value: &u32| *value != 2;
        assert_eq!(fifo.insert(4, 4, 1, pinned), Some(vec![(2, 2)]));
        assert_eq!(fifo.insert(5, 5, 1, pinned), None, "every entry pinned");
        assert_eq!(fifo.entries.len(), 3);
        assert_eq!(
            [1, 3, 4].map(|key| fifo.get(&key).copied()),
            [1, 3, 4].map(Some)
        );
    }
}
