use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.masked.scatter",
    format = "$value `,` $ptrs `,` $mask attr-dict `:` type($value) `,` type($mask) `into` type($ptrs)",
    traits(LLVM_AnyVector(value), LLVM_VectorOf<LLVM_AnyPointer>(ptrs), LLVM_VectorOf<I1>(mask), MaskedScatter(value, ptrs), I32Attr(alignment))
)]
pub struct MaskedScatterOp {
    pub value: ValueId,
    pub ptrs: ValueId,
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attr,
}
