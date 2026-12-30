use criterion::{Criterion, criterion_group, criterion_main};
use flat_map::FlatMap;
use rand::RngExt;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::alloc::Global;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::iter::FromIterator;

type Key = u64;
type Value = u64;

const NUM_KEYS: usize = 2 << 12;
const NUM_VALUES: usize = 1 << 12;
const SEED: u64 = 0x5eed;

fn seeded_rng() -> StdRng {
    StdRng::seed_from_u64(SEED)
}

fn key_vals(num_keys: usize, num_values: usize) -> Vec<(Key, Value)> {
    let mut rng = seeded_rng();
    (0..num_keys * num_values)
        .map(|i| (i as Key, rng.random()))
        .collect()
}

fn flat_map_setup() -> (FlatMap<Key, Value>, Vec<Key>) {
    let key_vals = key_vals(NUM_KEYS, NUM_VALUES);
    let keys: Vec<Key> = (0..NUM_KEYS * NUM_VALUES).map(|i| i as Key).collect();
    let map: FlatMap<_, _> = key_vals.into_iter().collect();
    (map, keys)
}

fn btree_map_setup() -> (BTreeMap<Key, Value>, Vec<Key>) {
    let key_vals = key_vals(NUM_KEYS, NUM_VALUES);
    let keys: Vec<Key> = (0..NUM_KEYS * NUM_VALUES).map(|i| i as Key).collect();
    let map = BTreeMap::from_iter(key_vals);
    (map, keys)
}

fn bench_flat_map_from_iter(c: &mut Criterion) {
    let key_vals = key_vals(1 << 10, 1 << 10);
    c.bench_function("flat_map_from_iter", |b| {
        b.iter(|| black_box(FlatMap::<Key, Value, Global>::from_iter(key_vals.clone())))
    });
}

fn bench_flat_map_insert(c: &mut Criterion) {
    let (mut map, keys) = flat_map_setup();
    let mut rng = seeded_rng();
    c.bench_function("flat_map_insert", |b| {
        b.iter(|| {
            let i = rng.random_range(0..keys.len());
            black_box(map.insert(keys[i], rng.random()));
        })
    });
}

fn bench_flat_map_get(c: &mut Criterion) {
    let (map, keys) = flat_map_setup();
    let mut rng = seeded_rng();
    c.bench_function("flat_map_get", |b| {
        b.iter(|| {
            let i = rng.random_range(0..keys.len());
            black_box(map.get(&keys[i]))
        })
    });
}

fn bench_btree_map_from_iter(c: &mut Criterion) {
    let key_vals = key_vals(1 << 10, 1 << 10);
    c.bench_function("btree_map_from_iter", |b| {
        b.iter(|| black_box(BTreeMap::from_iter(key_vals.clone())))
    });
}

fn bench_btree_map_insert(c: &mut Criterion) {
    let (mut map, keys) = btree_map_setup();
    let mut rng = seeded_rng();
    c.bench_function("btree_map_insert", |b| {
        b.iter(|| {
            let i = rng.random_range(0..keys.len());
            black_box(map.insert(keys[i], rng.random()));
        })
    });
}

fn bench_btree_map_get(c: &mut Criterion) {
    let (map, keys) = btree_map_setup();
    let mut rng = seeded_rng();
    c.bench_function("btree_map_get", |b| {
        b.iter(|| {
            let i = rng.random_range(0..keys.len());
            black_box(map.get(&keys[i]))
        })
    });
}

criterion_group!(
    benches,
    bench_flat_map_from_iter,
    bench_flat_map_insert,
    bench_flat_map_get,
    bench_btree_map_from_iter,
    bench_btree_map_insert,
    bench_btree_map_get
);
criterion_main!(benches);
