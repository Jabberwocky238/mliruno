use super::*;

#[mlir::op(
    "gpu.all_reduce",
    format = "` ` (`` $op^)? $value (`uniform` $uniform^)? $body attr-dict `:` functional-type($value, $result)",
    traits(IsIsolatedFromAbove, SameOperandsAndResultType)
)]
pub struct AllReduceOp {
    pub value: ValueId,
    pub op: Option<AllReduceOperation>,
    pub uniform: bool,
    pub body: RegionId,
    pub result: Ty,
}
