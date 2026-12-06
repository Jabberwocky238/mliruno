use super::*;

#[mlir::op(
    "llvm.sub",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SubOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "llvm.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
