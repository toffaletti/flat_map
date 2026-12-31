# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-31

### Added

- Custom allocator support behind the `allocator-api` feature:
  `FlatMap<K, V, A: Allocator = Global>`, `new_in`,
  `with_capacity_in`, `allocator()`, `from_iter_in`,
  `try_reserve`, `try_reserve_exact`. `Vec::try_with_capacity_in`
  is still nightly-only, so fallible construction is not offered
  on stable.
- `FusedIterator` for all iterator types, `VacantEntry::key()`,
  and `FromIterator<(&'a K, &'a V)>` for `Copy` keys/values.

### Changed

- **Breaking:** MSRV raised from 1.86 to 1.101 (the
  `Allocator`/`Vec<T, A>` APIs stabilized in 1.100; the allocator
  parameter on `vec::IntoIter` stabilized in 1.101).
- **Breaking:** storage is now two parallel vectors (`keys` and
  `values`) instead of a single `Vec<(K, V)>`. Key lookups only
  touch the keys vector, halving the cache footprint per probe.
  The public API is unchanged, but `FlatMap` itself is larger
  (48 bytes vs 24 on 64-bit platforms), and `into_inner()` now
  rebuilds the `(K, V)` vector by zipping.
- **Breaking:** `FromIterator`/`from_iter_in` now use an unstable
  sort, so which value survives `dedup_by` for duplicate keys is
  unspecified (previously the first occurrence in input order won).
- Several methods (`new_in`, `with_capacity_in`, `from_iter_in`,
  `into_inner`, `retain`, `append`, `split_off`) now require
  `A: Clone` where they clone the allocator — the same bound std
  collections use.

### Performance

- `get` ~25% faster and `insert` ~8% faster on large maps (measured
  on an Apple M1 Max with 33M-entry maps). Bulk construction via
  `FromIterator` is slower one-time, due to the split into two
  backing vectors.

## [0.1.0]

- Edition 2024, `no_std`, serde support via the `serde1` feature,
  relicensed under MIT.

[Unreleased]: https://github.com/toffaletti/flat_map/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/toffaletti/flat_map/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/toffaletti/flat_map/releases/tag/v0.1.0
