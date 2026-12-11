use super::*;

/// Mark the end of a group of asynchronous operations
#[mlir::op(
    "rocdl.asyncmark",
    format = "attr-dict"
)]
pub struct AsyncmarkOp {
}
