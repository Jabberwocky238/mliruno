#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

mod bfloat;
mod cost;
#[cfg(feature = "alloc")]
mod dominator;
mod error;
mod half;
mod narrow;
mod tensorfloat;
mod trans;
mod transform;

pub use bfloat::{bf16, TowardZero};
pub use cost::{Candidates, Cost, Quantity};
#[cfg(feature = "alloc")]
pub use dominator::{DomTree, Graph};
pub use half::f16;
pub use moremath_macros::{bit, pack, pick};
pub use narrow::{i4, u1, u4};
pub use tensorfloat::tf32;
pub use trans::Quant;
pub use transform::{FromWith, IntoWith, TryFromWith, TryIntoWith};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutOfRange;

impl core::fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("值装不进这个类型（u1 0..=1、u4 0..=15、i4 −8..=7；tf32 的位型只有低 19 位）")
    }
}

impl core::error::Error for OutOfRange {}
