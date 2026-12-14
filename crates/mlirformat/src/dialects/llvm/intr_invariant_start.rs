use super::*;

#[mlir::op(
    "llvm.intr.invariant.start",
    format = "$size `,` $ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_AnyPointer(ptr), LLVM_PointerInAddressSpace<0>(res), I64Attr(size))
)]
pub struct InvariantStartOp {
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'static>,
    #[dtype(is = "!llvm.ptr")]
    pub res: Type<'static>,
}
