use super::*;

#[mlir::op(
    "llvm.fmul",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct FMulOp {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
