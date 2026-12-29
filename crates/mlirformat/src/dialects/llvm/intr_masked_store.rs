use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.masked.store",
    format = "$value `,` $data `,` $mask attr-dict `:` type($value) `,` type($mask) `into` qualified(type($data))",
    traits(LLVM_AnyVector(value), LLVM_AnyPointer(data), LLVM_VectorOf<I1>(mask), I32Attr(alignment))
)]
pub struct MaskedStoreOp {
    pub value: ValueId,
    pub data: ValueId,
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attr,
    pub nontemporal: bool,
}
