use super::*;

#[mlir::op(
    "gpu.all_reduce",
    format = "` ` (`` $op^)? $value (`uniform` $uniform^)? $body attr-dict `:` functional-type($value, $result)",
    traits(IsIsolatedFromAbove, SameOperandsAndResultType)
)]
pub struct AllReduceOp {
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Option<Attribute<'static>>,
    pub uniform: bool,
    pub body: RegionId,
    pub result: Type<'static>,
}
