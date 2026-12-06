use super::*;

#[mlir::op(
    "llvm.ptrtoaddr",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct PtrToAddrOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
