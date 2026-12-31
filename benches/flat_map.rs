use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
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

const SEED: u64 = 0x5eed;

// Sizes are powers of two so the shuffled key permutation below is
// exact (an odd multiplier permutes residues mod 2^k).
const SIZES: [usize; 3] = [1 << 10, 1 << 16, 1 << 20];

fn seeded_rng() -> StdRng {
    StdRng::seed_from_u64(SEED)
}

/// `n` distinct keys in shuffled order, with random values.
fn shuffled_pairs(n: usize) -> Vec<(Key, Value)> {
    let mut rng = seeded_rng();
    (0..n as u64)
        .map(|i| (i.wrapping_mul(2654435761) % n as u64, rng.random()))
        .collect()
}

fn flat_map_of(n: usize) -> FlatMap<Key, Value> {
    shuffled_pairs(n).into_iter().collect()
}

fn btree_map_of(n: usize) -> BTreeMap<Key, Value> {
    shuffled_pairs(n).into_iter().collect()
}

fn bench_flat_map_from_iter(c: &mut Criterion) {
    for &n in &SIZES {
        let input = shuffled_pairs(n);
        c.bench_function(&format!("flat_map_from_iter/{n}"), |b| {
            b.iter_batched(
                || input.clone(),
                |pairs| black_box(FlatMap::<Key, Value, Global>::from_iter(pairs)),
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_insert(c: &mut Criterion) {
    for &n in &SIZES {
        let mut map = flat_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("flat_map_insert/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                black_box(map.insert(key, rng.random()));
            })
        });
    }
}

fn bench_flat_map_get(c: &mut Criterion) {
    for &n in &SIZES {
        let map = flat_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("flat_map_get/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                black_box(map.get(&key).copied())
            })
        });
    }
}

fn bench_btree_map_from_iter(c: &mut Criterion) {
    for &n in &SIZES {
        let input = shuffled_pairs(n);
        c.bench_function(&format!("btree_map_from_iter/{n}"), |b| {
            b.iter_batched(
                || input.clone(),
                |pairs| black_box(BTreeMap::from_iter(pairs)),
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_insert(c: &mut Criterion) {
    for &n in &SIZES {
        let mut map = btree_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("btree_map_insert/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                black_box(map.insert(key, rng.random()));
            })
        });
    }
}

fn bench_btree_map_get(c: &mut Criterion) {
    for &n in &SIZES {
        let map = btree_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("btree_map_get/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                black_box(map.get(&key).copied())
            })
        });
    }
}

fn bench_flat_map_get_miss(c: &mut Criterion) {
    for &n in &SIZES {
        let map = flat_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("flat_map_get_miss/{n}"), |b| {
            b.iter(|| {
                let key = n as u64 + rng.random_range(0..n as u64);
                black_box(map.get(&key).copied())
            })
        });
    }
}

fn bench_btree_map_get_miss(c: &mut Criterion) {
    for &n in &SIZES {
        let map = btree_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("btree_map_get_miss/{n}"), |b| {
            b.iter(|| {
                let key = n as u64 + rng.random_range(0..n as u64);
                black_box(map.get(&key).copied())
            })
        });
    }
}

// Insert a brand-new key (shift cost), into a fresh half-full map per
// iteration so every measured insert is a genuine insertion.
fn bench_flat_map_insert_new(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_insert_new/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = flat_map_of(n / 2);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = n as u64 / 2 + rng.random_range(0..n as u64 / 2);
                    black_box(map.insert(key, rng.random()));
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_insert_new(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_insert_new/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = btree_map_of(n / 2);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = n as u64 / 2 + rng.random_range(0..n as u64 / 2);
                    black_box(map.insert(key, rng.random()));
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_remove(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_remove/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = flat_map_of(n);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = rng.random_range(0..n as u64);
                    black_box(map.remove(&key))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_remove(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_remove/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = btree_map_of(n);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = rng.random_range(0..n as u64);
                    black_box(map.remove(&key))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_contains_key(c: &mut Criterion) {
    for &n in &SIZES {
        let map = flat_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("flat_map_contains_key/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                black_box(map.contains_key(&key))
            })
        });
    }
}

fn bench_btree_map_contains_key(c: &mut Criterion) {
    for &n in &SIZES {
        let map = btree_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("btree_map_contains_key/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                black_box(map.contains_key(&key))
            })
        });
    }
}

fn bench_flat_map_get_mut(c: &mut Criterion) {
    for &n in &SIZES {
        let mut map = flat_map_of(n);
        let mut rng = seeded_rng();
        c.bench_function(&format!("flat_map_get_mut/{n}"), |b| {
            b.iter(|| {
                let key = rng.random_range(0..n as u64);
                if let Some(v) = map.get_mut(&key) {
                    *v = rng.random();
                }
                black_box(map.get(&key).copied())
            })
        });
    }
}

fn bench_flat_map_entry_occupied(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_entry_occupied/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = flat_map_of(n);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = rng.random_range(0..n as u64);
                    black_box(*map.entry(key).or_insert(rng.random()))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_entry_vacant(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_entry_vacant/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = flat_map_of(n);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = n as u64 + rng.random_range(0..n as u64);
                    black_box(*map.entry(key).or_insert(rng.random()))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_entry_occupied(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_entry_occupied/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = btree_map_of(n);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = rng.random_range(0..n as u64);
                    black_box(*map.entry(key).or_insert(rng.random()))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_entry_vacant(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_entry_vacant/{n}"), |b| {
            b.iter_batched(
                || {
                    let map = btree_map_of(n);
                    let rng = seeded_rng();
                    (map, rng)
                },
                |(mut map, mut rng)| {
                    let key = n as u64 + rng.random_range(0..n as u64);
                    black_box(*map.entry(key).or_insert(rng.random()))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_iter(c: &mut Criterion) {
    for &n in &SIZES {
        let map = flat_map_of(n);
        c.bench_function(&format!("flat_map_iter/{n}"), |b| {
            b.iter(|| {
                let sum: u64 = map.iter().map(|(_, &v)| v).sum();
                black_box(sum)
            })
        });
    }
}

fn bench_btree_map_iter(c: &mut Criterion) {
    for &n in &SIZES {
        let map = btree_map_of(n);
        c.bench_function(&format!("btree_map_iter/{n}"), |b| {
            b.iter(|| {
                let sum: u64 = map.iter().map(|(_, &v)| v).sum();
                black_box(sum)
            })
        });
    }
}

fn bench_flat_map_iter_mut(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_iter_mut/{n}"), |b| {
            b.iter_batched(
                || flat_map_of(n),
                |mut map| {
                    let sum: u64 = map
                        .iter_mut()
                        .map(|(_, v)| {
                            *v = v.wrapping_add(1);
                            *v
                        })
                        .sum();
                    black_box(sum)
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_keys(c: &mut Criterion) {
    for &n in &SIZES {
        let map = flat_map_of(n);
        c.bench_function(&format!("flat_map_keys/{n}"), |b| {
            b.iter(|| black_box(map.keys().count()))
        });
    }
}

fn bench_flat_map_values(c: &mut Criterion) {
    for &n in &SIZES {
        let map = flat_map_of(n);
        c.bench_function(&format!("flat_map_values/{n}"), |b| {
            b.iter(|| {
                let sum: u64 = map.values().copied().sum();
                black_box(sum)
            })
        });
    }
}

fn bench_flat_map_values_mut(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_values_mut/{n}"), |b| {
            b.iter_batched(
                || flat_map_of(n),
                |mut map| {
                    let sum: u64 = map
                        .values_mut()
                        .map(|v| {
                            *v = v.wrapping_add(1);
                            *v
                        })
                        .sum();
                    black_box(sum)
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_into_iter(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_into_iter/{n}"), |b| {
            b.iter_batched(
                || flat_map_of(n),
                |map| black_box(map.into_iter().map(|(_, v)| v).sum::<u64>()),
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_append(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_append/{n}"), |b| {
            b.iter_batched(
                || {
                    let a = flat_map_of(n / 2);
                    // Disjoint upper half: keys n/2..n.
                    let b: FlatMap<Key, Value> =
                        (n as u64 / 2..n as u64).map(|k| (k, k * 7)).collect();
                    (a, b)
                },
                |(mut a, mut b)| {
                    a.append(&mut b);
                    black_box(a.len())
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_append(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_append/{n}"), |b| {
            b.iter_batched(
                || {
                    let a = btree_map_of(n / 2);
                    let b: BTreeMap<Key, Value> =
                        (n as u64 / 2..n as u64).map(|k| (k, k * 7)).collect();
                    (a, b)
                },
                |(mut a, mut b)| {
                    a.append(&mut b);
                    black_box(a.len())
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_split_off(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_split_off/{n}"), |b| {
            b.iter_batched(
                || (flat_map_of(n), n as u64 / 2),
                |(mut map, mid)| {
                    let right = map.split_off(&mid);
                    black_box((map.len(), right.len()))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_split_off(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_split_off/{n}"), |b| {
            b.iter_batched(
                || (btree_map_of(n), n as u64 / 2),
                |(mut map, mid)| {
                    let right = map.split_off(&mid);
                    black_box((map.len(), right.len()))
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_retain(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_retain/{n}"), |b| {
            b.iter_batched(
                || flat_map_of(n),
                |mut map| {
                    map.retain(|k, _| k % 2 == 0);
                    black_box(map.len())
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_btree_map_retain(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("btree_map_retain/{n}"), |b| {
            b.iter_batched(
                || btree_map_of(n),
                |mut map| {
                    map.retain(|k, _| k % 2 == 0);
                    black_box(map.len())
                },
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_flat_map_into_inner(c: &mut Criterion) {
    for &n in &SIZES {
        c.bench_function(&format!("flat_map_into_inner/{n}"), |b| {
            b.iter_batched(
                || flat_map_of(n),
                |map| black_box(map.into_inner().into_iter().map(|(_, v)| v).sum::<u64>()),
                BatchSize::PerIteration,
            );
        });
    }
}

criterion_group!(
    benches,
    bench_flat_map_from_iter,
    bench_flat_map_insert,
    bench_flat_map_get,
    bench_btree_map_from_iter,
    bench_btree_map_insert,
    bench_btree_map_get,
    bench_flat_map_get_miss,
    bench_btree_map_get_miss,
    bench_flat_map_insert_new,
    bench_btree_map_insert_new,
    bench_flat_map_remove,
    bench_btree_map_remove,
    bench_flat_map_contains_key,
    bench_btree_map_contains_key,
    bench_flat_map_get_mut,
    bench_flat_map_entry_occupied,
    bench_flat_map_entry_vacant,
    bench_btree_map_entry_occupied,
    bench_btree_map_entry_vacant,
    bench_flat_map_iter,
    bench_btree_map_iter,
    bench_flat_map_iter_mut,
    bench_flat_map_keys,
    bench_flat_map_values,
    bench_flat_map_values_mut,
    bench_flat_map_into_iter,
    bench_flat_map_append,
    bench_btree_map_append,
    bench_flat_map_split_off,
    bench_btree_map_split_off,
    bench_flat_map_retain,
    bench_btree_map_retain,
    bench_flat_map_into_inner
);
criterion_main!(benches);
