# flat_map [![Rust](https://github.com/toffaletti/flat_map/actions/workflows/rust.yml/badge.svg)](https://github.com/toffaletti/flat_map/actions/workflows/rust.yml)

A compact map stored as two parallel vectors of keys and values,
kept sorted by key. Lookups binary-search the keys vector only,
halving the cache footprint per probe compared to interleaved
`(key, value)` pairs.

```rust
use flat_map::FlatMap;

let mut map = FlatMap::new();
map.insert(1, "one");
map.insert(2, "two");

assert_eq!(map.get(&1), Some(&"one"));
assert_eq!(map.entry(2).or_insert("deux"), &"two");
```

## Features

- `std` (default): enables std support. The crate is `no_std`
  otherwise.
- `serde1`: serde serialization/deserialization (as a JSON object).
- `allocator-api`: custom allocators via `FlatMap<K, V, A>`
  (`new_in`, `with_capacity_in`, `from_iter_in`, `try_reserve`, …).

## License

Licensed under the MIT license ([LICENSE](LICENSE) or http://opensource.org/licenses/MIT).
