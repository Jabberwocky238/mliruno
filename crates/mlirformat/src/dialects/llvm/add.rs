use super::*;

#[mlir::op(
    "llvm.add",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(Pure, IsCommutative, SameOperandsAndResultType)
)]
pub struct AddOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "llvm.overflow", default = "<none>")]
    pub overflow_flags: OverflowFlags,
    pub res: Ty,
}
