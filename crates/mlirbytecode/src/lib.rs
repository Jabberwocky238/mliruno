#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod format;
mod ir;
mod plugin;
mod tree;
mod types;

pub use format::{Binaries, Pool, Read, Write};
pub use ir::{BlockId, Ir, OpId, RegionId, ValueId};
pub use plugin::{Plugin, Registry};
pub use tree::Infos;
pub use types::*;
