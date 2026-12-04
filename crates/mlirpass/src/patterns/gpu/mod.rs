pub(crate) mod canonicalize;

pub use canonicalize::GpuCanon;

mod attrs;

pub use attrs::{AddressSpace, AllReduceOp, BarrierScope, BroadcastType, Dimension, ShuffleMode};

mod rewrite;
pub use rewrite::{GpuPromoteShuffleToPermlane, GpuPromoteShuffleToSwizzle, GpuRewrite};


mod eliminate_barriers;
pub use eliminate_barriers::GpuBarrierElimination;

#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
mod decompose_memrefs;
#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
pub use decompose_memrefs::GpuDecomposeMemrefs;
