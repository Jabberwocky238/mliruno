mod canonicalize;

pub use canonicalize::GpuCanon;

mod attrs;

pub use attrs::{AddressSpace, AllReduceOp, BarrierScope, BroadcastType, Dimension, ShuffleMode};

mod rewrite;
pub use rewrite::{GpuPromoteShuffleToPermlane, GpuPromoteShuffleToSwizzle, GpuRewrite};

