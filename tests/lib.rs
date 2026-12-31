use flat_map::FlatMap;
use flat_map::Occupied;
use flat_map::Vacant;
use std::iter::FromIterator;

use std::rc::Rc;

#[test]
fn it_works() {
    let mut m: FlatMap<i32, i32> = FlatMap::new();
    assert!(m.is_empty());
    m.insert(0, 1);
    assert!(m.contains_key(&0));
    assert_eq!(m.get(&0), Some(&1));
    m.insert(0, 2);
    assert_eq!(m.get(&0), Some(&2));
    m.entry(0).or_insert(3);
    assert_eq!(m.get(&0), Some(&2));
    m.entry(1).or_insert(3);
    assert_eq!(m.get(&1), Some(&3));
    assert_eq!(m.remove(&42), None);
    match m.entry(1) {
        Vacant(_) => unreachable!(),
        Occupied(entry) => assert_eq!(entry.remove(), 3),
    }
    assert_eq!(m.iter().next_back(), Some((&0, &2)));
    assert_eq!(m.remove(&0), Some(2));
    m.insert(0, 1);
    assert!(!m.is_empty());
    m.clear();
    assert!(m.is_empty());

    m.insert(0, 0);
    m.insert(1, 1);
    m.insert(2, 2);
    assert_eq!(m.iter().count(), 3);
    {
        let mut it = m.iter();
        it.next();
        assert_eq!(it.count(), 2);
    }
    m.clear();

    m.insert(0, 0);
    m.insert(1, 1);
    m.insert(2, 2);
    assert_eq!(m.get_mut(&0), Some(&mut 0));
    assert_eq!(m.get_mut(&1), Some(&mut 1));
    assert_eq!(m.get_mut(&2), Some(&mut 2));
    *m.get_mut(&0).unwrap() = *m.get_mut(&0).unwrap() + 1;
    *m.get_mut(&1).unwrap() = *m.get_mut(&1).unwrap() + 1;
    *m.get_mut(&2).unwrap() = 3;
    {
        let it = m.iter();
        for (k, v) in it {
            assert_eq!(k + 1, *v);
        }
    }

    let mut m = FlatMap::new();
    m.insert("1", "a");
    m.insert("2", "b");
    *m.get_mut(&"1").unwrap() = "1";
    *m.get_mut(&"2").unwrap() = "2";
    assert_eq!("1".to_string(), m.get(&"1").unwrap().to_string());
    assert_eq!("2".to_string(), m.get(&"2").unwrap().to_string());

    let mut m = FlatMap::new();
    m.insert(1, "foo".to_string());
    m.insert(2, "ta".to_string());
    m.get_mut(&1).unwrap().push_str("bar");
    m.get_mut(&2).unwrap().push_str("da");
    assert_eq!("foobar", m.get_mut(&1).unwrap());
    assert_eq!("tada", m.get_mut(&2).unwrap());
}

#[test]
fn borrow() {
    let mut m: FlatMap<String, String> = FlatMap::new();
    m.insert("Key".to_string(), "Value".to_string());
    assert_eq!(m.get("Key"), Some(&"Value".to_string()));
}

#[test]
fn test_basic_large() {
    let mut map = FlatMap::new();
    let size = 10000;
    assert_eq!(map.len(), 0);

    for i in 0..size {
        assert_eq!(map.insert(i, 10 * i), None);
        assert_eq!(map.len(), i + 1);
    }

    for i in 0..size {
        assert_eq!(map.get(&i).unwrap(), &(i * 10));
    }

    for i in size..size * 2 {
        assert_eq!(map.get(&i), None);
    }

    for i in 0..size {
        assert_eq!(map.insert(i, 100 * i), Some(10 * i));
        assert_eq!(map.len(), size);
    }

    for i in 0..size {
        assert_eq!(map.get(&i).unwrap(), &(i * 100));
    }

    for i in 0..size / 2 {
        assert_eq!(map.remove(&(i * 2)), Some(i * 200));
        assert_eq!(map.len(), size - i - 1);
    }

    for i in 0..size / 2 {
        assert_eq!(map.get(&(2 * i)), None);
        assert_eq!(map.get(&(2 * i + 1)).unwrap(), &(i * 200 + 100));
    }

    for i in 0..size / 2 {
        assert_eq!(map.remove(&(2 * i)), None);
        assert_eq!(map.remove(&(2 * i + 1)), Some(i * 200 + 100));
        assert_eq!(map.len(), size / 2 - i - 1);
    }
}

#[test]
fn test_basic_small() {
    let mut map = FlatMap::new();
    assert_eq!(map.remove(&1), None);
    assert_eq!(map.get(&1), None);
    assert_eq!(map.insert(1, 1), None);
    assert_eq!(map.get(&1), Some(&1));
    assert_eq!(map.insert(1, 2), Some(1));
    assert_eq!(map.get(&1), Some(&2));
    assert_eq!(map.insert(2, 4), None);
    assert_eq!(map.get(&2), Some(&4));
    assert_eq!(map.remove(&1), Some(2));
    assert_eq!(map.remove(&2), Some(4));
    assert_eq!(map.remove(&1), None);
}

#[test]
fn test_iter() {
    let size = 10000;

    // Forwards
    let mut map: FlatMap<_, _> = (0..size).map(|i| (i, i)).collect();

    fn test<T>(size: usize, mut iter: T)
    where
        T: Iterator<Item = (usize, usize)>,
    {
        for i in 0..size {
            assert_eq!(iter.size_hint(), (size - i, Some(size - i)));
            assert_eq!(iter.next().unwrap(), (i, i));
        }
        assert_eq!(iter.size_hint(), (0, Some(0)));
        assert_eq!(iter.next(), None);
    }
    test(size, map.iter().map(|(&k, &v)| (k, v)));
    test(size, map.iter_mut().map(|(&k, &mut v)| (k, v)));
    test(size, map.into_iter());
}

#[test]
fn test_iter_rev() {
    let size = 10000;

    // Forwards
    let mut map: FlatMap<_, _> = (0..size).map(|i| (i, i)).collect();

    fn test<T>(size: usize, mut iter: T)
    where
        T: Iterator<Item = (usize, usize)>,
    {
        for i in 0..size {
            assert_eq!(iter.size_hint(), (size - i, Some(size - i)));
            assert_eq!(iter.next().unwrap(), (size - i - 1, size - i - 1));
        }
        assert_eq!(iter.size_hint(), (0, Some(0)));
        assert_eq!(iter.next(), None);
    }
    test(size, map.iter().rev().map(|(&k, &v)| (k, v)));
    test(size, map.iter_mut().rev().map(|(&k, &mut v)| (k, v)));
    test(size, map.into_iter().rev());
}

#[test]
fn test_iter_mixed() {
    let size = 10000;

    // Forwards
    let mut map: FlatMap<_, _> = (0..size).map(|i| (i, i)).collect();

    fn test<T>(size: usize, mut iter: T)
    where
        T: Iterator<Item = (usize, usize)> + DoubleEndedIterator,
    {
        for i in 0..size / 4 {
            assert_eq!(iter.size_hint(), (size - i * 2, Some(size - i * 2)));
            assert_eq!(iter.next().unwrap(), (i, i));
            assert_eq!(iter.next_back().unwrap(), (size - i - 1, size - i - 1));
        }
        for i in size / 4..size * 3 / 4 {
            assert_eq!(iter.size_hint(), (size * 3 / 4 - i, Some(size * 3 / 4 - i)));
            assert_eq!(iter.next().unwrap(), (i, i));
        }
        assert_eq!(iter.size_hint(), (0, Some(0)));
        assert_eq!(iter.next(), None);
    }
    test(size, map.iter().map(|(&k, &v)| (k, v)));
    test(size, map.iter_mut().map(|(&k, &mut v)| (k, v)));
    test(size, map.into_iter());
}

#[test]
fn test_borrow() {
    // make sure these compile -- using the Borrow trait
    {
        let mut map = FlatMap::new();
        map.insert("0".to_string(), 1);
        assert_eq!(map["0"], 1);
    }

    {
        let mut map = FlatMap::new();
        map.insert(Box::new(0), 1);
        assert_eq!(map[&0], 1);
    }

    {
        let mut map = FlatMap::new();
        map.insert(Box::new([0, 1]) as Box<[i32]>, 1);
        assert_eq!(map[&[0, 1][..]], 1);
    }

    {
        let mut map = FlatMap::new();
        map.insert(Rc::new(0), 1);
        assert_eq!(map[&0], 1);
    }
}

#[test]
fn test_entry() {
    let xs = [(1, 10), (2, 20), (3, 30), (4, 40), (5, 50), (6, 60)];

    let mut map: FlatMap<_, _> = xs.iter().cloned().collect();

    // Existing key (insert)
    match map.entry(1) {
        Vacant(_) => unreachable!(),
        Occupied(mut view) => {
            assert_eq!(view.get(), &10);
            assert_eq!(view.insert(100), 10);
        }
    }
    assert_eq!(map.get(&1).unwrap(), &100);
    assert_eq!(map.len(), 6);

    // Existing key (update)
    match map.entry(2) {
        Vacant(_) => unreachable!(),
        Occupied(mut view) => {
            let v = view.get_mut();
            *v *= 10;
        }
    }
    assert_eq!(map.get(&2).unwrap(), &200);
    assert_eq!(map.len(), 6);

    // Existing key (take)
    match map.entry(3) {
        Vacant(_) => unreachable!(),
        Occupied(view) => {
            assert_eq!(view.remove(), 30);
        }
    }
    assert_eq!(map.get(&3), None);
    assert_eq!(map.len(), 5);

    // Inexistent key (insert)
    match map.entry(10) {
        Occupied(_) => unreachable!(),
        Vacant(view) => {
            assert_eq!(*view.insert(1000), 1000);
        }
    }
    assert_eq!(map.get(&10).unwrap(), &1000);
    assert_eq!(map.len(), 6);
}

#[test]
fn test_extend_ref() {
    let mut a = FlatMap::new();
    a.insert(1, "one");
    let mut b = FlatMap::new();
    b.insert(2, "two");
    b.insert(3, "three");

    a.extend(&b);

    assert_eq!(a.len(), 3);
    assert_eq!(a[&1], "one");
    assert_eq!(a[&2], "two");
    assert_eq!(a[&3], "three");
}

#[test]
fn test_zst() {
    let mut m = FlatMap::new();
    assert_eq!(m.len(), 0);

    assert_eq!(m.insert((), ()), None);
    assert_eq!(m.len(), 1);

    assert_eq!(m.insert((), ()), Some(()));
    assert_eq!(m.len(), 1);
    assert_eq!(m.iter().count(), 1);

    m.clear();
    assert_eq!(m.len(), 0);

    for _ in 0..100 {
        m.insert((), ());
    }

    assert_eq!(m.len(), 1);
    assert_eq!(m.iter().count(), 1);
}

// This test's only purpose is to ensure that zero-sized keys with nonsensical orderings
// do not cause segfaults when used with zero-sized values. All other map behavior is
// undefined.
#[test]
fn test_bad_zst() {
    use std::cmp::Ordering;

    struct Bad;

    impl PartialEq for Bad {
        fn eq(&self, _: &Self) -> bool {
            false
        }
    }

    impl Eq for Bad {}

    impl PartialOrd for Bad {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ord for Bad {
        fn cmp(&self, _: &Self) -> Ordering {
            Ordering::Less
        }
    }

    let mut m = FlatMap::new();

    for _ in 0..100 {
        m.insert(Bad, Bad);
    }
}

#[test]
fn test_clone() {
    let mut map = FlatMap::new();
    let size = 100;
    assert_eq!(map.len(), 0);

    for i in 0..size {
        assert_eq!(map.insert(i, 10 * i), None);
        assert_eq!(map.len(), i + 1);
        assert_eq!(map, map.clone());
    }

    for i in 0..size {
        assert_eq!(map.insert(i, 100 * i), Some(10 * i));
        assert_eq!(map.len(), size);
        assert_eq!(map, map.clone());
    }

    for i in 0..size / 2 {
        assert_eq!(map.remove(&(i * 2)), Some(i * 200));
        assert_eq!(map.len(), size - i - 1);
        assert_eq!(map, map.clone());
    }

    for i in 0..size / 2 {
        assert_eq!(map.remove(&(2 * i)), None);
        assert_eq!(map.remove(&(2 * i + 1)), Some(i * 200 + 100));
        assert_eq!(map.len(), size / 2 - i - 1);
        assert_eq!(map, map.clone());
    }
}

#[test]
fn test_retain() {
    let mut map = FlatMap::new();

    map.insert("a", 1);
    map.insert("b", 2);
    map.insert("c", 3);
    map.insert("d", 4);
    map.insert("e", 5);

    assert_eq!(map.len(), 5);
    map.retain(|_, y| y % 2 == 0);
    assert_eq!(map.len(), 2);

    map.insert("e", 5);

    assert_eq!(map.len(), 3);
    map.retain(|x, _| *x == "d");
    assert_eq!(map.len(), 1);
}

#[test]
fn test_index() {
    let mut map = FlatMap::new();

    map.insert("a", 1);
    assert_eq!(map[&"a"], 1);

    map[&"a"] = 2;
    assert_eq!(map[&"a"], 2);
}

macro_rules! create_append_test {
    ($name:ident, $len:expr) => {
        #[test]
        fn $name() {
            let mut a = FlatMap::new();
            for i in 0..8 {
                a.insert(i, i);
            }

            let mut b = FlatMap::new();
            for i in 5..$len {
                b.insert(i, 2 * i);
            }

            a.append(&mut b);

            assert_eq!(a.len(), $len);
            assert_eq!(b.len(), 0);

            for i in 0..$len {
                if i < 5 {
                    assert_eq!(a[&i], i);
                } else {
                    assert_eq!(a[&i], 2 * i);
                }
            }

            assert_eq!(a.remove(&($len - 1)), Some(2 * ($len - 1)));
            assert_eq!(a.insert($len - 1, 20), None);
        }
    };
}

// These are mostly for testing the algorithm that "fixes" the right edge after insertion.
// Single node.
create_append_test!(test_append_9, 9);
// Two leafs that don't need fixing.
create_append_test!(test_append_17, 17);
// Two leafs where the second one ends up underfull and needs stealing at the end.
create_append_test!(test_append_14, 14);
// Two leafs where the second one ends up empty because the insertion finished at the root.
create_append_test!(test_append_12, 12);
// Three levels; insertion finished at the root.
create_append_test!(test_append_144, 144);
// Three levels; insertion finished at leaf while there is an empty node on the second level.
create_append_test!(test_append_145, 145);
// Tests for several randomly chosen sizes.
create_append_test!(test_append_170, 170);
create_append_test!(test_append_181, 181);
create_append_test!(test_append_239, 239);
create_append_test!(test_append_1700, 1700);

struct DeterministicRng {
    x: u32,
    y: u32,
    z: u32,
    w: u32,
}

impl DeterministicRng {
    fn new() -> Self {
        DeterministicRng {
            x: 0x193a6754,
            y: 0xa8a7d469,
            z: 0x97830e05,
            w: 0x113ba7bb,
        }
    }

    fn next(&mut self) -> u32 {
        let x = self.x;
        let t = x ^ (x << 11);
        self.x = self.y;
        self.y = self.z;
        self.z = self.w;
        let w_ = self.w;
        self.w = w_ ^ (w_ >> 19) ^ (t ^ (t >> 8));
        self.w
    }
}

fn rand_data(len: usize) -> Vec<(u32, u32)> {
    let mut rng = DeterministicRng::new();
    Vec::from_iter((0..len).map(|_| (rng.next(), rng.next())))
}

#[test]
fn test_split_off_empty_right() {
    let mut data = rand_data(173);

    let mut map: FlatMap<u32, u32> = FlatMap::from_iter(data.clone());
    let right = map.split_off(&(data.iter().max().unwrap().0 + 1));

    data.sort();
    assert!(map.into_iter().eq(data));
    assert!(right.into_iter().eq(None));
}

#[test]
fn test_split_off_empty_left() {
    let mut data = rand_data(314);

    let mut map: FlatMap<u32, u32> = FlatMap::from_iter(data.clone());
    let right = map.split_off(&data.iter().min().unwrap().0);

    data.sort();
    assert!(map.into_iter().eq(None));
    assert!(right.into_iter().eq(data));
}

#[test]
fn test_split_off_large_random_sorted() {
    let mut data = rand_data(1529);
    // special case with maximum height.
    data.sort();

    let mut map: FlatMap<u32, u32> = FlatMap::from_iter(data.clone());
    let key = data[data.len() / 2].0;
    let right = map.split_off(&key);

    assert!(
        map.into_iter()
            .eq(data.clone().into_iter().filter(|x| x.0 < key))
    );
    assert!(
        right
            .into_iter()
            .eq(data.into_iter().filter(|x| x.0 >= key))
    );
}

#[cfg(feature = "serde1")]
#[test]
fn test_serde() {
    let mut map = FlatMap::new();
    map.insert(18, 18);
    let json = serde_json::to_string(&map).unwrap();
    let new_map: FlatMap<u64, u64> = serde_json::from_str(&json).unwrap();
    assert_eq!(new_map.get(&18), map.get(&18));
}

#[cfg(feature = "serde1")]
#[test]
fn test_serde_round_trips_as_json_object() {
    // Serializes as a JSON object, not a vector of pairs.
    let mut map: FlatMap<String, String> = FlatMap::new();
    map.insert("one".to_string(), "1".to_string());
    map.insert("two".to_string(), "2".to_string());
    map.insert("three".to_string(), "3".to_string());
    let json = serde_json::to_string(&map).unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(value.is_object());
    assert_eq!(value["two"], "2");

    let round_tripped: FlatMap<String, String> = serde_json::from_str(&json).unwrap();
    assert_eq!(round_tripped, map);
}

#[cfg(feature = "serde1")]
#[test]
fn test_serde_empty_map() {
    let map: FlatMap<u32, String> = FlatMap::new();
    let json = serde_json::to_string(&map).unwrap();
    assert_eq!(json, "{}");
    let round_tripped: FlatMap<u32, String> = serde_json::from_str(&json).unwrap();
    assert!(round_tripped.is_empty());
}

#[cfg(feature = "allocator-api")]
mod allocator_api {
    use super::FlatMap;
    use std::alloc::{AllocError, Allocator, Global, Layout, System};
    use std::ptr::NonNull;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn new_in_and_with_capacity_in() {
        let mut map = FlatMap::<i32, i32, Global>::new_in(Global);
        map.insert(1, 10);
        assert_eq!(map.get(&1), Some(&10));
        let _ = map.allocator(); // Global allocator

        let mut map: FlatMap<i32, i32, System> = FlatMap::with_capacity_in(10, System);
        assert!(map.capacity() >= 10);
        map.insert(2, 20);
        assert_eq!(map.get(&2), Some(&20));

        let map: FlatMap<i32, i32, System> =
            FlatMap::from_iter_in([(1, 10), (2, 20), (1, 100)], System);
        // Duplicate keys are deduplicated; with the unstable sort the
        // surviving value for a duplicate key is unspecified.
        assert_eq!(map.len(), 2);
        assert!(matches!(map.get(&1), Some(&10) | Some(&100)));
    }

    #[test]
    fn try_reserve() {
        let mut map = FlatMap::<i32, i32, Global>::new_in(Global);
        assert!(map.try_reserve(16).is_ok());
        assert!(map.try_reserve_exact(16).is_ok());
        assert!(map.capacity() >= 16);
    }

    #[test]
    fn into_inner_keeps_allocator() {
        let map = FlatMap::<i32, i32, System>::with_capacity_in(4, System);
        let vec: std::vec::Vec<(i32, i32), System> = map.into_inner();
        assert!(vec.is_empty());
    }

    // Counting allocator delegating to `Global`, used to verify that
    // `FlatMap` really allocates through the supplied allocator.
    #[derive(Clone)]
    struct Counting {
        allocations: &'static AtomicUsize,
        deallocations: &'static AtomicUsize,
    }

    impl Default for Counting {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Counting {
        fn new() -> Self {
            static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
            static DEALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
            Self {
                allocations: &ALLOCATIONS,
                deallocations: &DEALLOCATIONS,
            }
        }
    }

    unsafe impl Allocator for Counting {
        fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
            self.allocations.fetch_add(1, Ordering::SeqCst);
            Global.allocate(layout)
        }

        unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
            self.deallocations.fetch_add(1, Ordering::SeqCst);
            unsafe { Global.deallocate(ptr, layout) }
        }
    }

    // Serializes the two tests that assert on the shared static
    // allocation counters, so they don't race each other.
    static COUNTER_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn custom_allocator_is_used() {
        let _guard = COUNTER_LOCK.lock().unwrap();
        let before = Counting::new().allocations.load(Ordering::SeqCst);
        let mut map = FlatMap::with_capacity_in(8, Counting::new());
        map.insert(1, 10);
        let after = Counting::new().allocations.load(Ordering::SeqCst);
        assert!(after > before, "expected allocations through Counting");
        assert_eq!(map.get(&1), Some(&10));
        assert!(std::ptr::eq(
            map.allocator().allocations,
            Counting::new().allocations
        ));
    }

    #[test]
    fn deallocations_balance_allocations_on_drop() {
        let _guard = COUNTER_LOCK.lock().unwrap();
        // Each allocation (including buffers freed by growth) must be
        // matched by exactly one deallocation once the map is dropped.
        let before_alloc = Counting::new().allocations.load(Ordering::SeqCst);
        let before_dealloc = Counting::new().deallocations.load(Ordering::SeqCst);
        {
            let mut map: FlatMap<u32, u32, Counting> = FlatMap::new_in(Counting::new());
            for i in 0..100 {
                map.insert(i, i * 2);
            }
            assert_eq!(map.len(), 100);
        }
        let allocs = Counting::new().allocations.load(Ordering::SeqCst) - before_alloc;
        let deallocs = Counting::new().deallocations.load(Ordering::SeqCst) - before_dealloc;
        assert!(allocs > 0);
        assert_eq!(allocs, deallocs);
    }

    #[test]
    fn try_reserve_exact_on_non_empty_map() {
        let mut map: FlatMap<u32, u32, Global> = FlatMap::new_in(Global);
        for i in 0..10 {
            map.insert(i, i);
        }
        assert!(map.try_reserve_exact(10).is_ok());
        assert!(map.capacity() >= 20);
        assert_eq!(map.len(), 10);
        for i in 0..10 {
            assert_eq!(map.get(&i), Some(&i));
        }
    }

    #[test]
    fn append_and_split_off_with_custom_allocator() {
        let mut a: FlatMap<i32, i32, Counting> = FlatMap::new_in(Counting::new());
        a.insert(1, 1);
        a.insert(3, 3);
        let mut b: FlatMap<i32, i32, Counting> = FlatMap::new_in(Counting::new());
        b.insert(2, 2);
        a.append(&mut b);
        assert_eq!(a.len(), 3);
        assert_eq!(a.get(&2), Some(&2));

        let right = a.split_off(&3);
        assert_eq!(a.len(), 2);
        assert_eq!(right.get(&3), Some(&3));
    }
}

#[test]
fn test_retain_preserves_sorted_order() {
    let mut map: FlatMap<u32, u32> = (0..10).map(|i| (i, i * 10)).collect();
    map.retain(|k, _| k % 2 == 0);
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        vec![(0, 0), (2, 20), (4, 40), (6, 60), (8, 80)]
    );

    // Retaining everything leaves the map untouched.
    let mut map: FlatMap<u32, u32> = (0..5).map(|i| (i, i)).collect();
    map.retain(|_, _| true);
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        vec![(0, 0), (1, 1), (2, 2), (3, 3), (4, 4)]
    );

    // Retaining nothing empties it.
    let mut map: FlatMap<u32, u32> = (0..5).map(|i| (i, i)).collect();
    map.retain(|_, _| false);
    assert!(map.is_empty());
}

#[test]
fn test_into_inner_returns_sorted_pairs() {
    let mut map = FlatMap::new();
    map.insert(5, "five");
    map.insert(1, "one");
    map.insert(3, "three");
    map.insert(3, "THREE");
    assert_eq!(
        map.into_inner(),
        vec![(1, "one"), (3, "THREE"), (5, "five")]
    );
}

#[test]
fn test_split_off_edges() {
    // Empty map.
    let mut map: FlatMap<u32, u32> = FlatMap::new();
    let right = map.split_off(&5);
    assert!(map.is_empty());
    assert!(right.is_empty());

    // Key not present (before the first key): split_off is a no-op
    // returning an empty map, leaving the original untouched.
    let mut map: FlatMap<u32, u32> = (5..10).map(|i| (i, i * 10)).collect();
    let right = map.split_off(&1);
    assert!(right.is_empty());
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        (5..10).map(|i| (i, i * 10)).collect::<Vec<_>>()
    );

    // Key between existing keys.
    let mut map: FlatMap<u32, u32> = (0..10).map(|i| (i, i * 10)).collect();
    let right = map.split_off(&7);
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        (0..7).map(|i| (i, i * 10)).collect::<Vec<_>>()
    );
    assert_eq!(
        right.into_iter().collect::<Vec<_>>(),
        (7..10).map(|i| (i, i * 10)).collect::<Vec<_>>()
    );

    // Key equal to the maximum: only the maximum goes right.
    let mut map: FlatMap<u32, u32> = (0..10).map(|i| (i, i * 10)).collect();
    let right = map.split_off(&9);
    assert_eq!(map.len(), 9);
    assert_eq!(right.into_iter().collect::<Vec<_>>(), vec![(9, 90)]);
}

#[test]
fn test_append_edges() {
    // Append into an empty map.
    let mut a: FlatMap<u32, u32> = FlatMap::new();
    let mut b: FlatMap<u32, u32> = [(1, 10), (2, 20)].into_iter().collect();
    a.append(&mut b);
    assert_eq!(a.into_iter().collect::<Vec<_>>(), vec![(1, 10), (2, 20)]);
    assert!(b.is_empty());

    // Append an empty map.
    let mut a: FlatMap<u32, u32> = [(1, 10)].into_iter().collect();
    let mut b: FlatMap<u32, u32> = FlatMap::new();
    a.append(&mut b);
    assert_eq!(a.into_iter().collect::<Vec<_>>(), vec![(1, 10)]);

    // Overlapping keys: the appended values win, order preserved.
    let mut a: FlatMap<u32, u32> = [(1, 10), (2, 20), (3, 30)].into_iter().collect();
    let mut b: FlatMap<u32, u32> = [(2, 200), (4, 40)].into_iter().collect();
    a.append(&mut b);
    assert_eq!(
        a.into_iter().collect::<Vec<_>>(),
        vec![(1, 10), (2, 200), (3, 30), (4, 40)]
    );
}

// Differential test: drive FlatMap and BTreeMap with the same
// deterministic operation sequence and require identical state.
// This is the main guard against keys/values desync in the SoA layout.
#[test]
fn test_matches_btree_map_differential() {
    use std::collections::BTreeMap;

    let mut rng = DeterministicRng::new();
    let mut flat: FlatMap<u32, u32> = FlatMap::new();
    let mut model: BTreeMap<u32, u32> = BTreeMap::new();

    for _ in 0..20_000 {
        let key = rng.next() % 200;
        match rng.next() % 6 {
            0 => {
                let value = rng.next();
                assert_eq!(flat.insert(key, value), model.insert(key, value));
            }
            1 => assert_eq!(flat.remove(&key), model.remove(&key)),
            2 => assert_eq!(flat.get(&key), model.get(&key)),
            3 => assert_eq!(flat.contains_key(&key), model.contains_key(&key)),
            4 => {
                let value = rng.next();
                assert_eq!(
                    flat.entry(key).or_insert(value),
                    model.entry(key).or_insert(value)
                );
            }
            _ => {
                // get_mut: check the value, then mutate both the same way.
                assert_eq!(flat.get_mut(&key), model.get_mut(&key));
                if let Some(v) = flat.get_mut(&key) {
                    *v = rng.next();
                    if let Some(mv) = model.get_mut(&key) {
                        *mv = *v;
                    }
                }
            }
        }
        assert_eq!(flat.len(), model.len());
    }

    assert_eq!(
        flat.into_iter().collect::<Vec<_>>(),
        model.into_iter().collect::<Vec<_>>()
    );
}

#[test]
fn test_capacity_reserve_and_shrink() {
    let map: FlatMap<u32, u32> = FlatMap::with_capacity(10);
    assert!(map.capacity() >= 10);
    assert_eq!(map.len(), 0);

    let mut map = FlatMap::new();
    map.reserve(16);
    assert!(map.capacity() >= 16);
    map.reserve_exact(32);
    assert!(map.capacity() >= 32);

    for i in 0..100 {
        map.insert(i, i);
    }
    assert_eq!(map.len(), 100);
    map.shrink_to_fit();
    // Shrink must not drop entries or break lookups.
    for i in 0..100 {
        assert_eq!(map.get(&i), Some(&i));
    }
    assert!(map.capacity() >= 100);
}

#[test]
fn test_keys_values_and_values_mut() {
    let mut map: FlatMap<u32, u32> = (0..10).map(|i| (i, i * 10)).collect();

    assert_eq!(
        map.keys().copied().collect::<Vec<_>>(),
        (0..10).collect::<Vec<_>>()
    );
    assert_eq!(
        map.keys().rev().copied().collect::<Vec<_>>(),
        (0..10).rev().collect::<Vec<_>>()
    );
    assert_eq!(
        map.values().copied().collect::<Vec<_>>(),
        (0..10).map(|i| i * 10).collect::<Vec<_>>()
    );
    assert_eq!(
        map.values().rev().copied().collect::<Vec<_>>(),
        (0..10).rev().map(|i| i * 10).collect::<Vec<_>>()
    );

    // Cloning the iterators yields independent cursors.
    let mut keys = map.keys();
    keys.next();
    let mut cloned = keys.clone();
    assert_eq!(keys.next(), Some(&1));
    assert_eq!(cloned.next(), Some(&1));

    // ValuesMut: forward and reverse, with ExactSizeIterator state.
    let mut values = map.values_mut();
    assert_eq!(values.len(), 10);
    assert_eq!(values.next(), Some(&mut 0));
    assert_eq!(values.next_back(), Some(&mut 90));
    assert_eq!(values.len(), 8);
    for v in values.by_ref() {
        *v += 1;
    }
    assert_eq!(map.get(&0), Some(&0));
    assert_eq!(map.get(&1), Some(&11));
    assert_eq!(map.get(&9), Some(&90));
}

#[test]
fn test_entry_or_insert_with_is_lazy() {
    let mut map: FlatMap<u32, u32> = [(1, 10)].into_iter().collect();
    let mut calls = 0;
    let v = map.entry(1).or_insert_with(|| {
        calls += 1;
        99
    });
    assert_eq!(*v, 10);
    assert_eq!(calls, 0, "closure must not run for an occupied entry");

    let v = map.entry(2).or_insert_with(|| {
        calls += 1;
        20
    });
    assert_eq!(*v, 20);
    assert_eq!(calls, 1);
    assert_eq!(map.get(&2), Some(&20));
}

#[test]
fn test_extend_owned_pairs_and_default() {
    let mut map: FlatMap<u32, u32> = FlatMap::default();
    assert!(map.is_empty());
    map.extend([(3, 30), (1, 10), (2, 20)]);
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        vec![(1, 10), (2, 20), (3, 30)]
    );
}

#[test]
fn test_hash_ord_partial_ord_and_debug() {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let a: FlatMap<u32, u32> = [(1, 10), (2, 20)].into_iter().collect();
    let b: FlatMap<u32, u32> = [(1, 10), (2, 20)].into_iter().collect();
    let c: FlatMap<u32, u32> = [(1, 10), (2, 21)].into_iter().collect();
    let d: FlatMap<u32, u32> = [(1, 10)].into_iter().collect();

    // Hash is consistent with Eq.
    let mut h1 = DefaultHasher::new();
    a.hash(&mut h1);
    let mut h2 = DefaultHasher::new();
    b.hash(&mut h2);
    assert_eq!(h1.finish(), h2.finish());
    assert_ne!(a, c);

    // Ord/PartialOrd compare lexicographically by (key, value) pairs.
    assert!(d < a);
    assert!(a < c);
    assert!(a <= b);
    assert!(a >= b);
    assert_eq!(a.cmp(&b), std::cmp::Ordering::Equal);
    assert_eq!(a.partial_cmp(&c), Some(std::cmp::Ordering::Less));

    // Debug prints as a map.
    assert_eq!(format!("{:?}", a), "{1: 10, 2: 20}");
}

#[test]
fn test_vacant_entry_key() {
    let mut map: FlatMap<u32, u32> = [(1, 10)].into_iter().collect();
    match map.entry(42) {
        Vacant(view) => {
            assert_eq!(*view.key(), 42);
            assert_eq!(*view.insert(420), 420);
        }
        Occupied(_) => unreachable!(),
    }
    assert_eq!(map.get(&42), Some(&420));
}

#[test]
fn test_from_iter_from_references() {
    let pairs = [(1, 10), (3, 30), (2, 20)];
    let map: FlatMap<u32, u32> = pairs.iter().map(|&(k, v)| (k, v)).collect();
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        vec![(1, 10), (2, 20), (3, 30)]
    );
}

#[test]
fn test_iterators_are_fused() {
    let mut map: FlatMap<u32, u32> = [(1, 10)].into_iter().collect();
    let mut it = map.iter();
    assert_eq!(it.next(), Some((&1, &10)));
    assert_eq!(it.next(), None);
    assert_eq!(it.next(), None, "fused iterators stay exhausted");

    let mut keys = map.keys();
    assert_eq!(keys.next(), Some(&1));
    assert_eq!(keys.next(), None);
    assert_eq!(keys.next(), None);

    let mut values = map.values();
    assert_eq!(values.next(), Some(&10));
    assert_eq!(values.next(), None);
    assert_eq!(values.next(), None);

    let mut values_mut = map.values_mut();
    assert_eq!(values_mut.next(), Some(&mut 10));
    assert_eq!(values_mut.next(), None);
    assert_eq!(values_mut.next(), None);

    let mut into_it = map.into_iter();
    assert_eq!(into_it.next(), Some((1, 10)));
    assert_eq!(into_it.next(), None);
    assert_eq!(into_it.next(), None);
}
