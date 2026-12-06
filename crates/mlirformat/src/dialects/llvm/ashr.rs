use super::*;

#[mlir::op(
    "llvm.ashr",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct AShrOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isExact"]
    #[attr]
    pub is_exact: bool,
    pub res: Type<'static>,
}
