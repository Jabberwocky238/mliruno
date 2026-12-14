use super::*;

#[mlir::op(
    "llvm.intr.masked.gather",
    format = "$ptrs `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($ptrs $mask $pass_thru, $res)",
    traits(LLVM_VectorOf<LLVM_AnyPointer>(ptrs), LLVM_VectorOf<I1>(mask), LLVM_AnyVector(pass_thru), LLVM_AnyVector(res), MaskedGather(ptrs, res), I32Attr(alignment))
)]
pub struct MaskedGatherOp {
    pub ptrs: ValueId,
    pub mask: ValueId,
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub res: Type<'static>,
}
