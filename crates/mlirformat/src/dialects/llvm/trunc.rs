use super::*;

#[mlir::op(
    "llvm.trunc",
    format = "$arg (`overflow` `` $overflowFlags^)? attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct TruncOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "overflowFlags", dialect = "llvm.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
