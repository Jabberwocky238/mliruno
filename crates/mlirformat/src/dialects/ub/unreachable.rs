use super::*;


/// `ub.unreachable`：执行到这里即未定义行为
#[mlir::op(
    "ub.unreachable",
    format = "attr-dict",
    traits(IsTerminator)
)]
pub struct UnreachableOp {}
