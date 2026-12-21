use super::*;

/// Block termination operation
#[mlir::op(
    "emitc.yield",
    format = "attr-dict ($result^ `:` type($result))?",
    traits(Pure, IsTerminator)
)]
pub struct YieldOp {
    pub result: Option<ValueId>,
}
