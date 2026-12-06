use super::*;

#[mlir::op(
    "llvm.sext",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct SExtOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
