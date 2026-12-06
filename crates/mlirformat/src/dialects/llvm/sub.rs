use super::*;

#[mlir::op(
    "llvm.sub",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SubOp {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "llvm.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
