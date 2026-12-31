use self::Entry::*;
use alloc::alloc::Global;
#[cfg(feature = "allocator-api")]
use alloc::collections::TryReserveError;
use alloc::vec;
use alloc::vec::Vec;
use core::alloc::Allocator;
use core::borrow::{Borrow, BorrowMut};
use core::cmp::Ordering;
use core::fmt;
use core::fmt::Debug;
use core::hash::{Hash, Hasher};
use core::iter::{FromIterator, FusedIterator, Map, Zip};
use core::mem::swap;
use core::ops::{Index, IndexMut};
use core::slice;

/// A compact map stored as two parallel vectors: one of keys and one of
/// values, kept in sync by index.
///
/// Splitting keys from values means key lookups (binary search) only
/// touch the keys vector, halving the cache footprint per probe
/// compared to interleaved `(K, V)` pairs. Keys are kept sorted by
/// `Ord`; values are stored at the same index as their key.
///
/// The backing vectors use allocator `A` (the global allocator by
/// default).
///
/// Note: the two backing vectors double the size of `FlatMap` itself
/// compared to a single interleaved `Vec<(K, V)>` (48 bytes vs 24 on
/// 64-bit platforms), in exchange for the smaller probe footprint
/// described above.
#[derive(Clone)]
pub struct FlatMap<K, V, A: Allocator = Global> {
    keys: Vec<K, A>,
    values: Vec<V, A>,
}

pub enum Entry<'a, K: 'a, V: 'a, A: Allocator = Global> {
    Vacant(VacantEntry<'a, K, V, A>),
    Occupied(OccupiedEntry<'a, K, V, A>),
}

pub struct VacantEntry<'a, K: 'a, V: 'a, A: Allocator = Global> {
    keys: &'a mut Vec<K, A>,
    values: &'a mut Vec<V, A>,
    key: K,
    index: usize,
}

pub struct OccupiedEntry<'a, K: 'a, V: 'a, A: Allocator = Global> {
    keys: &'a mut Vec<K, A>,
    values: &'a mut Vec<V, A>,
    index: usize,
}

pub struct IntoIter<K, V, A: Allocator = Global> {
    inner: Zip<vec::IntoIter<K, A>, vec::IntoIter<V, A>>,
}

pub struct IterMut<'a, K: 'a, V: 'a> {
    inner: Zip<slice::IterMut<'a, K>, slice::IterMut<'a, V>>,
}

pub struct ValuesMut<'a, K: 'a, V: 'a> {
    inner: IterMut<'a, K, V>,
}

pub struct Iter<'a, K: 'a, V: 'a> {
    inner: Zip<slice::Iter<'a, K>, slice::Iter<'a, V>>,
}

type KeyFn<'a, K, V> = fn((&'a K, &'a V)) -> &'a K;
type ValueFn<'a, K, V> = fn((&'a K, &'a V)) -> &'a V;

pub struct Keys<'a, K: 'a, V: 'a> {
    inner: Map<Iter<'a, K, V>, KeyFn<'a, K, V>>,
}

pub struct Values<'a, K: 'a, V: 'a> {
    inner: Map<Iter<'a, K, V>, ValueFn<'a, K, V>>,
}

impl<K, V, A: Allocator + Default> Default for FlatMap<K, V, A> {
    fn default() -> Self {
        Self {
            keys: Vec::new_in(A::default()),
            values: Vec::new_in(A::default()),
        }
    }
}

impl<K, V> FlatMap<K, V, Global> {
    pub const fn new() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            keys: Vec::with_capacity(capacity),
            values: Vec::with_capacity(capacity),
        }
    }
}

impl<K, V, A: Allocator> FlatMap<K, V, A> {
    /// Constructs a new, empty `FlatMap` with the given allocator.
    ///
    /// The map will not allocate until elements are inserted into it.
    #[cfg(feature = "allocator-api")]
    pub fn new_in(alloc: A) -> Self
    where
        A: Clone,
    {
        Self {
            keys: Vec::new_in(alloc.clone()),
            values: Vec::new_in(alloc),
        }
    }

    /// Constructs a new, empty `FlatMap` with at least the specified
    /// capacity, using the given allocator.
    #[cfg(feature = "allocator-api")]
    pub fn with_capacity_in(capacity: usize, alloc: A) -> Self
    where
        A: Clone,
    {
        Self {
            keys: Vec::with_capacity_in(capacity, alloc.clone()),
            values: Vec::with_capacity_in(capacity, alloc),
        }
    }

    /// Returns a reference to the allocator backing this map.
    #[cfg(feature = "allocator-api")]
    pub fn allocator(&self) -> &A {
        self.keys.allocator()
    }

    /// Attempts to reserve capacity for at least `additional` more elements,
    /// returning an error instead of aborting on allocation failure.
    ///
    /// Note: `Vec::try_with_capacity_in` is still nightly-only
    /// (`allocator_ext`), so fallible construction is not available on
    /// stable; use this on an existing map instead.
    #[cfg(feature = "allocator-api")]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.keys.try_reserve(additional)?;
        self.values.try_reserve(additional)
    }

    /// Attempts to reserve capacity for exactly `additional` more elements,
    /// returning an error instead of aborting on allocation failure.
    #[cfg(feature = "allocator-api")]
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.keys.try_reserve_exact(additional)?;
        self.values.try_reserve_exact(additional)
    }

    /// Collects an iterator into a `FlatMap` using the given allocator.
    #[cfg(feature = "allocator-api")]
    pub fn from_iter_in<T: IntoIterator<Item = (K, V)>>(iter: T, alloc: A) -> Self
    where
        K: Ord,
        A: Clone,
    {
        // Pre-size from the lower bound of the size hint (exact for
        // ranges, arrays, and Vec iterators) to avoid realloc growth.
        // Unstable sort is faster, but which value survives `dedup_by`
        // for duplicate keys is unspecified (previously the first
        // occurrence in input order won). See the 0.2.0 changelog.
        let iter = iter.into_iter();
        let mut pairs: Vec<(K, V), A> = Vec::with_capacity_in(iter.size_hint().0, alloc.clone());
        pairs.extend(iter);
        pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        pairs.dedup_by(|a, b| a.0 == b.0);
        let mut keys: Vec<K, A> = Vec::with_capacity_in(pairs.len(), alloc.clone());
        let mut values: Vec<V, A> = Vec::with_capacity_in(pairs.len(), alloc);
        for (k, v) in pairs {
            keys.push(k);
            values.push(v);
        }
        Self { keys, values }
    }

    /// Returns the number of elements the `FlatMap` can hold without
    /// reallocating.
    ///
    /// # Examples
    ///
    /// ```
    /// use flat_map::FlatMap;
    /// let map: FlatMap<String, String> = FlatMap::with_capacity(10);
    /// assert!(map.capacity() >= 10);
    /// ```
    pub fn capacity(&self) -> usize {
        self.keys.capacity()
    }

    pub fn reserve(&mut self, additional: usize) {
        self.keys.reserve(additional);
        self.values.reserve(additional);
    }

    pub fn reserve_exact(&mut self, additional: usize) {
        self.keys.reserve_exact(additional);
        self.values.reserve_exact(additional);
    }

    pub fn shrink_to_fit(&mut self) {
        self.keys.shrink_to_fit();
        self.values.shrink_to_fit();
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Return true if the map contains no elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use flat_map::FlatMap;
    ///
    /// let mut a = FlatMap::new();
    /// assert!(a.is_empty());
    /// a.insert("1", "a");
    /// assert!(!a.is_empty());
    /// ```
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    #[inline]
    pub fn iter<'r>(&'r self) -> Iter<'r, K, V> {
        Iter {
            inner: self.keys.iter().zip(self.values.iter()),
        }
    }

    #[inline]
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut {
            inner: self.keys.iter_mut().zip(self.values.iter_mut()),
        }
    }

    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        ValuesMut {
            inner: self.iter_mut(),
        }
    }

    pub fn keys<'a>(&'a self) -> Keys<'a, K, V> {
        fn first<A, B>((a, _): (A, B)) -> A {
            a
        }
        let first: fn((&'a K, &'a V)) -> &'a K = first; // coerce to fn pointer
        Keys {
            inner: self.iter().map(first),
        }
    }

    pub fn values<'a>(&'a self) -> Values<'a, K, V> {
        fn second<A, B>((_, b): (A, B)) -> B {
            b
        }
        let second: fn((&'a K, &'a V)) -> &'a V = second; // coerce to fn pointer
        Values {
            inner: self.iter().map(second),
        }
    }

    pub fn clear(&mut self) {
        self.keys.clear();
        self.values.clear();
    }

    /// Consumes the map, returning its contents as a `Vec` of
    /// `(key, value)` pairs in key order.
    pub fn into_inner(self) -> Vec<(K, V), A>
    where
        A: Clone,
    {
        let mut out: Vec<(K, V), A> =
            Vec::with_capacity_in(self.keys.len(), self.keys.allocator().clone());
        out.extend(self.keys.into_iter().zip(self.values));
        out
    }

    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&K, &V) -> bool,
        A: Clone,
    {
        // Build fresh backing vectors by moving (not cloning) the
        // retained pairs, preserving their sorted order. The old
        // vectors are taken out first so both can be borrowed
        // simultaneously.
        let keys_alloc = self.keys.allocator().clone();
        let values_alloc = self.values.allocator().clone();
        let old_keys = core::mem::replace(&mut self.keys, Vec::new_in(keys_alloc));
        let old_values = core::mem::replace(&mut self.values, Vec::new_in(values_alloc));
        let mut keys: Vec<K, A> = Vec::new_in(old_keys.allocator().clone());
        let mut values: Vec<V, A> = Vec::new_in(old_values.allocator().clone());
        for (k, v) in old_keys.into_iter().zip(old_values) {
            if f(&k, &v) {
                keys.push(k);
                values.push(v);
            }
        }
        self.keys = keys;
        self.values = values;
    }
}

impl<K: Ord, V, A: Allocator> FlatMap<K, V, A> {
    /// Binary-searches the keys for `key`, returning `Ok(index)` on a hit
    /// or `Err(insertion_point)` on a miss.
    ///
    /// All key lookups go through this (and [`Self::search_borrowed`])
    /// so the search strategy lives in exactly one place.
    ///
    /// Note: a first/last-element short-circuit was tried and measured
    /// slower on uniform-random lookups (an extra probe for every
    /// non-edge lookup), so plain binary search is used.
    #[inline]
    fn search_key(&self, key: &K) -> Result<usize, usize> {
        self.keys.binary_search(key)
    }

    /// Like [`Self::search_key`], but looks up by a borrowed key.
    #[inline]
    fn search_borrowed<Q: ?Sized + Ord>(&self, q: &Q) -> Result<usize, usize>
    where
        K: Borrow<Q>,
    {
        self.keys.binary_search_by(|k| k.borrow().cmp(q))
    }

    #[inline]
    pub fn insert(&mut self, key: K, mut v: V) -> Option<V> {
        match self.search_key(&key) {
            Err(i) => {
                self.keys.insert(i, key);
                self.values.insert(i, v);
                None
            }
            Ok(i) => {
                let value = &mut self.values[i];
                swap(value, &mut v);
                Some(v)
            }
        }
    }

    pub fn append(&mut self, other: &mut Self)
    where
        A: Clone,
    {
        self.keys.reserve(other.len());
        self.values.reserve(other.len());
        // `Vec::drain` requires the nightly `AllocatorNightly` bound for
        // generic `A`, so take the whole backing vectors instead.
        for (k, v) in other
            .keys
            .split_off(0)
            .into_iter()
            .zip(other.values.split_off(0))
        {
            self.insert(k, v);
        }
    }

    #[inline]
    pub fn split_off(&mut self, key: &K) -> Self
    where
        A: Clone,
    {
        match self.search_key(key) {
            Err(_) => Self {
                keys: Vec::new_in(self.keys.allocator().clone()),
                values: Vec::new_in(self.values.allocator().clone()),
            },
            Ok(at) => Self {
                keys: self.keys.split_off(at),
                values: self.values.split_off(at),
            },
        }
    }

    #[inline]
    pub fn get<Q>(&self, q: &Q) -> Option<&V>
    where
        Q: ?Sized + Ord,
        K: Borrow<Q>,
    {
        match self.search_borrowed(q) {
            Err(_) => None,
            Ok(idx) => Some(&self.values[idx]),
        }
    }

    #[inline]
    pub fn contains_key<Q>(&self, k: &Q) -> bool
    where
        Q: ?Sized + Ord,
        K: Borrow<Q>,
    {
        self.get(k).is_some()
    }

    /// Return Option<&mut V>.
    ///
    /// # Example
    ///
    /// ```
    /// use flat_map::FlatMap;
    ///
    /// let mut m = FlatMap::new();
    /// m.insert(1, "foo".to_string());
    /// m.get_mut(&1).unwrap().push_str("bar");
    /// assert_eq!("foobar", m.get_mut(&1).unwrap());
    /// ```
    #[inline]
    pub fn get_mut<Q>(&mut self, q: &Q) -> Option<&mut V>
    where
        Q: ?Sized + Ord,
        K: Borrow<Q>,
    {
        match self.search_borrowed(q) {
            Err(_) => None,
            Ok(idx) => self.values.get_mut(idx),
        }
    }

    #[inline]
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, A> {
        match self.search_key(&key) {
            Err(i) => Vacant(VacantEntry {
                keys: &mut self.keys,
                values: &mut self.values,
                key,
                index: i,
            }),
            Ok(i) => Occupied(OccupiedEntry {
                keys: &mut self.keys,
                values: &mut self.values,
                index: i,
            }),
        }
    }

    #[inline]
    pub fn remove<Q>(&mut self, q: &Q) -> Option<V>
    where
        Q: ?Sized + Ord,
        K: Borrow<Q>,
    {
        match self.search_borrowed(q) {
            Err(_) => None,
            Ok(i) => {
                self.keys.remove(i);
                Some(self.values.remove(i))
            }
        }
    }
}

impl<'a, K: Ord, V, A: Allocator> Entry<'a, K, V, A> {
    pub fn or_insert(self, default: V) -> &'a mut V {
        match self {
            Occupied(entry) => entry.into_mut(),
            Vacant(entry) => entry.insert(default),
        }
    }

    pub fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Occupied(entry) => entry.into_mut(),
            Vacant(entry) => entry.insert(default()),
        }
    }
}

impl<'a, K: Ord, V, A: Allocator> VacantEntry<'a, K, V, A> {
    /// Returns a reference to the key that would be inserted.
    pub fn key(&self) -> &K {
        &self.key
    }

    pub fn insert(self, value: V) -> &'a mut V {
        self.keys.insert(self.index, self.key);
        self.values.insert(self.index, value);
        &mut self.values[self.index]
    }
}

impl<'a, K: Ord, V, A: Allocator> OccupiedEntry<'a, K, V, A> {
    pub fn key(&self) -> &K {
        &self.keys[self.index]
    }

    pub fn get(&self) -> &V {
        &self.values[self.index]
    }

    pub fn get_mut(&mut self) -> &mut V {
        &mut self.values[self.index]
    }

    pub fn into_mut(self) -> &'a mut V {
        &mut self.values[self.index]
    }

    pub fn insert(&mut self, mut value: V) -> V {
        let old_value = &mut self.values[self.index];
        swap(old_value, &mut value);
        value
    }

    pub fn remove(self) -> V {
        self.keys.remove(self.index);
        self.values.remove(self.index)
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<(&'a K, &'a V)> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<'a, K, V> Clone for Iter<'a, K, V> {
    fn clone(&self) -> Iter<'a, K, V> {
        Iter {
            inner: self.inner.clone(),
        }
    }
}

impl<'a, K, V> DoubleEndedIterator for Iter<'a, K, V> {
    fn next_back(&mut self) -> Option<(&'a K, &'a V)> {
        self.inner.next_back()
    }
}

impl<'a, K, V> ExactSizeIterator for Iter<'a, K, V> {}
impl<'a, K, V> FusedIterator for Iter<'a, K, V> {}

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);

    fn next(&mut self) -> Option<(&'a K, &'a mut V)> {
        self.inner.next().map(|(k, v)| (&*k, v))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for IterMut<'a, K, V> {
    fn next_back(&mut self) -> Option<(&'a K, &'a mut V)> {
        self.inner.next_back().map(|(k, v)| (&*k, v))
    }
}

impl<'a, K, V> ExactSizeIterator for IterMut<'a, K, V> {}
impl<'a, K, V> FusedIterator for IterMut<'a, K, V> {}

impl<K, V, A: Allocator> Iterator for IntoIter<K, V, A> {
    type Item = (K, V);

    fn next(&mut self) -> Option<(K, V)> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<K, V, A: Allocator> DoubleEndedIterator for IntoIter<K, V, A> {
    fn next_back(&mut self) -> Option<(K, V)> {
        self.inner.next_back()
    }
}

impl<K, V, A: Allocator> ExactSizeIterator for IntoIter<K, V, A> {}
impl<K, V, A: Allocator> FusedIterator for IntoIter<K, V, A> {}

impl<K, V, A: Allocator> IntoIterator for FlatMap<K, V, A> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V, A>;

    fn into_iter(self) -> IntoIter<K, V, A> {
        IntoIter {
            inner: self.keys.into_iter().zip(self.values),
        }
    }
}

impl<'a, K, V, A: Allocator> IntoIterator for &'a FlatMap<K, V, A> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;

    fn into_iter(self) -> Iter<'a, K, V> {
        Iter {
            inner: self.keys.iter().zip(self.values.iter()),
        }
    }
}

impl<'a, K, V, A: Allocator> IntoIterator for &'a mut FlatMap<K, V, A> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;

    fn into_iter(self) -> IterMut<'a, K, V> {
        IterMut {
            inner: self.keys.iter_mut().zip(self.values.iter_mut()),
        }
    }
}

impl<'a, K, V> Clone for Keys<'a, K, V> {
    fn clone(&self) -> Keys<'a, K, V> {
        Keys {
            inner: self.inner.clone(),
        }
    }
}

impl<'a, K, V> Iterator for Keys<'a, K, V> {
    type Item = &'a K;

    fn next(&mut self) -> Option<&'a K> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for Keys<'a, K, V> {
    fn next_back(&mut self) -> Option<&'a K> {
        self.inner.next_back()
    }
}

impl<'a, K, V> ExactSizeIterator for Keys<'a, K, V> {}
impl<'a, K, V> FusedIterator for Keys<'a, K, V> {}

impl<'a, K, V> Clone for Values<'a, K, V> {
    fn clone(&self) -> Values<'a, K, V> {
        Values {
            inner: self.inner.clone(),
        }
    }
}

impl<'a, K, V> Iterator for Values<'a, K, V> {
    type Item = &'a V;

    fn next(&mut self) -> Option<&'a V> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for Values<'a, K, V> {
    fn next_back(&mut self) -> Option<&'a V> {
        self.inner.next_back()
    }
}

impl<'a, K, V> ExactSizeIterator for Values<'a, K, V> {}
impl<'a, K, V> FusedIterator for Values<'a, K, V> {}

impl<K: Ord, V, A: Allocator + Default + Clone> FromIterator<(K, V)> for FlatMap<K, V, A> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> FlatMap<K, V, A> {
        // `Vec<T, A>` has no generic `FromIterator` on stable, so build
        // the backing vectors explicitly from the default allocator.
        // Pre-size from the size-hint lower bound (exact for ranges,
        // arrays, and Vec iterators) to avoid realloc growth.
        // Unstable sort is faster, but which value survives `dedup_by`
        // for duplicate keys is unspecified (previously the first
        // occurrence in input order won). See the 0.2.0 changelog.
        let iter = iter.into_iter();
        let mut pairs: Vec<(K, V), A> = Vec::with_capacity_in(iter.size_hint().0, A::default());
        pairs.extend(iter);
        pairs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        pairs.dedup_by(|a, b| a.0 == b.0);
        let mut keys: Vec<K, A> = Vec::with_capacity_in(pairs.len(), A::default());
        let mut values: Vec<V, A> = Vec::with_capacity_in(pairs.len(), A::default());
        for (k, v) in pairs {
            keys.push(k);
            values.push(v);
        }
        Self { keys, values }
    }
}

impl<'a, K: Ord + Copy, V: Copy, A: Allocator + Default + Clone> FromIterator<(&'a K, &'a V)>
    for FlatMap<K, V, A>
{
    fn from_iter<T: IntoIterator<Item = (&'a K, &'a V)>>(iter: T) -> FlatMap<K, V, A> {
        FlatMap::from_iter(iter.into_iter().map(|(&key, &value)| (key, value)))
    }
}

impl<K: Ord, V, A: Allocator> Extend<(K, V)> for FlatMap<K, V, A> {
    fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, iter: T) {
        for (k, v) in iter {
            self.insert(k, v);
        }
    }
}

impl<'a, K: Ord + Copy, V: Copy, A: Allocator> Extend<(&'a K, &'a V)> for FlatMap<K, V, A> {
    fn extend<I: IntoIterator<Item = (&'a K, &'a V)>>(&mut self, iter: I) {
        self.extend(iter.into_iter().map(|(&key, &value)| (key, value)));
    }
}

impl<K: Hash, V: Hash, A: Allocator> Hash for FlatMap<K, V, A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for elt in self {
            elt.hash(state);
        }
    }
}

impl<K: Ord, V: Ord, A: Allocator> Ord for FlatMap<K, V, A> {
    fn cmp(&self, other: &FlatMap<K, V, A>) -> Ordering {
        self.iter().cmp(other.iter())
    }
}

impl<K: PartialEq, V: PartialEq, A: Allocator> PartialEq for FlatMap<K, V, A> {
    fn eq(&self, other: &FlatMap<K, V, A>) -> bool {
        self.len() == other.len() && self.iter().zip(other.iter()).all(|(a, b)| a == b)
    }
}

impl<K: Eq, V: Eq, A: Allocator> Eq for FlatMap<K, V, A> {}

impl<K: PartialOrd, V: PartialOrd, A: Allocator> PartialOrd for FlatMap<K, V, A> {
    fn partial_cmp(&self, other: &FlatMap<K, V, A>) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}

impl<K: Debug, V: Debug, A: Allocator> Debug for FlatMap<K, V, A> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: Ord, Q: ?Sized, V, A: Allocator> Index<&Q> for FlatMap<K, V, A>
where
    K: Borrow<Q>,
    Q: Ord,
{
    type Output = V;

    fn index(&self, key: &Q) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

impl<K: Ord, Q: ?Sized, V, A: Allocator> IndexMut<&Q> for FlatMap<K, V, A>
where
    K: BorrowMut<Q>,
    Q: Ord,
{
    fn index_mut(&mut self, key: &Q) -> &mut V {
        self.get_mut(key).expect("no entry found for key")
    }
}

impl<'a, K, V> Iterator for ValuesMut<'a, K, V> {
    type Item = &'a mut V;

    fn next(&mut self) -> Option<&'a mut V> {
        self.inner.next().map(|(_, v)| v)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for ValuesMut<'a, K, V> {
    fn next_back(&mut self) -> Option<&'a mut V> {
        self.inner.next_back().map(|(_, v)| v)
    }
}

impl<'a, K, V> FusedIterator for ValuesMut<'a, K, V> {}

impl<'a, K, V> ExactSizeIterator for ValuesMut<'a, K, V> {
    fn len(&self) -> usize {
        self.inner.len()
    }
}

#[cfg(feature = "serde1")]
mod serde_impl {
    // the serde serialization/deserialization is manually handled to
    // serialize the FlatMap as a classic map
    // and not as a vector<K, V>
    // this way the FlatMap is serialized in json as:
    // { "k1": "v1", "k2": "v2" }
    // and not
    // {"v": [["k1", "v1"],["k2", "v2"]]}

    use super::FlatMap;
    use alloc::alloc::Global;
    use core::fmt;
    use core::marker::PhantomData;
    use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
    use serde::ser::SerializeMap;
    use serde::{Serialize, Serializer};

    impl<K, V> Serialize for FlatMap<K, V, Global>
    where
        K: Ord + Serialize,
        V: Serialize,
    {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let mut map = serializer.serialize_map(Some(self.len()))?;
            for (k, v) in self {
                map.serialize_entry(k, v)?;
            }
            map.end()
        }
    }

    struct FlatMapVisitor<K, V> {
        marker: PhantomData<fn() -> FlatMap<K, V>>,
    }

    impl<K, V> FlatMapVisitor<K, V> {
        fn new() -> Self {
            FlatMapVisitor {
                marker: PhantomData,
            }
        }
    }

    impl<'de, K: Ord, V> Visitor<'de> for FlatMapVisitor<K, V>
    where
        K: Deserialize<'de>,
        V: Deserialize<'de>,
    {
        type Value = FlatMap<K, V, Global>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a flat_map")
        }

        fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
        where
            M: MapAccess<'de>,
        {
            let mut map = FlatMap::with_capacity(access.size_hint().unwrap_or(0));
            while let Some((key, value)) = access.next_entry()? {
                map.insert(key, value);
            }
            Ok(map)
        }
    }

    impl<'de, K: Ord, V> Deserialize<'de> for FlatMap<K, V, Global>
    where
        K: Deserialize<'de>,
        V: Deserialize<'de>,
    {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_map(FlatMapVisitor::new())
        }
    }
}
