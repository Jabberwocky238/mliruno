use super::*;

#[mlir::op(
    "transform.yield",
    format = "operands attr-dict (`:` type($operands)^)?",
    traits(IsTerminator)
)]
pub struct YieldOp {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'static>>,
}
