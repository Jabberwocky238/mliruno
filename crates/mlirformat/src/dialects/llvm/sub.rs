use super::*;

#[mlir::op(
    "llvm.sub",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct SubOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "llvm.overflow", default = "<none>")]
    pub overflow_flags: OverflowFlags,
    pub res: Ty,
}
