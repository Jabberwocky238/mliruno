use super::*;

#[mlir::op(
    "llvm.fptosi",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct FPToSIOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
