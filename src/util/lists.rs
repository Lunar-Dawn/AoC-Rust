use std::collections::BTreeMap;

/// Transforms a linear sequence of items to a map between items and how any times they appear in the list.
///
/// # Example
/// ```
/// use aoc_rust::util::lists::instance_counts;
/// let numbers = vec![1, 1, 1, 2, 2, 3];
/// let numer_instances = instance_counts(numbers.iter());
/// assert_eq!(numer_instances.get(&1), Some(&3));
/// assert_eq!(numer_instances.get(&2), Some(&2));
/// assert_eq!(numer_instances.get(&3), Some(&1));
/// ```
pub fn instance_counts<'a, T>(it: impl Iterator<Item = &'a T>) -> BTreeMap<T, usize>
where
    T: Ord + Copy + 'a,
{
    it.fold(BTreeMap::new(), |mut t, key| {
        *t.entry(*key).or_insert(0) += 1;
        t
    })
}
