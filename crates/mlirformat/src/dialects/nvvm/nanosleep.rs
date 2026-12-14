use super::*;

/// Suspends the thread for a specified duration.
#[mlir::op(
    "nvvm.nanosleep",
    format = "attr-dict $duration",
    traits(I32(duration))
)]
pub struct NanosleepOp {
    #[dtype(is = i32)]
    pub duration: ValueId,
}
