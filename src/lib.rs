#![no_std]

extern crate alloc;

pub mod flat_map;
pub use crate::flat_map::Entry::*;
pub use crate::flat_map::FlatMap;
