use super::*;

#[mlir::op(
    "llvm.intr.ptrmask",
    format = "$ptr `,` $mask attr-dict `:` functional-type($ptr $mask, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(ptr, res))
)]
pub struct PtrMaskOp {
    pub ptr: ValueId,
    pub mask: ValueId,
    pub res: Type<'static>,
}
