use super::*;

#[mlir::op(
    "llvm.intr.ptrmask",
    format = "$ptr `,` $mask attr-dict `:` functional-type($ptr $mask, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct PtrMaskOp {
    #[slot(res)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    pub mask_ty: Type<'static>,
    pub res: Type<'static>,
}
