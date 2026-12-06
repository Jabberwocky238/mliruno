use super::*;

#[mlir::op(
    "llvm.uitofp",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct UIToFPOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
