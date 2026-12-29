use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.invariant.end",
    format = "$start `,` $size `,` $ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_PointerInAddressSpace<0>(start), LLVM_AnyPointer(ptr), I64Attr(size))
)]
pub struct InvariantEndOp {
    #[dtype(is = "!llvm.ptr")]
    pub start: ValueId,
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attr,
}
