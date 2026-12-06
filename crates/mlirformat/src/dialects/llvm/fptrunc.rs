use super::*;

#[mlir::op(
    "llvm.fptrunc",
    format = "$arg (`fastmath` `` $fastmathFlags^)? attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct FPTruncOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
