use super::*;

use crate::dialects::llvm::LlvmPtr;

#[mlir::op(
    "rocdl.make.buffer.rsrc",
    format = "operands attr-dict `:` type($base) `to` type($res)",
    traits(Pure, LLVM_AnyPointer(base), I16(stride), I64(num_records), I32(flags), LLVM_AnyPointer(res))
)]
pub struct MakeBufferRsrcOp {
    #[dtype(stripped = LlvmPtr)]
    pub base: ValueId,
    #[dtype(is = i16)]
    pub stride: ValueId,
    #[name = "numRecords"]
    #[dtype(is = i64)]
    pub num_records: ValueId,
    #[dtype(is = i32)]
    pub flags: ValueId,
    #[dtype(stripped = LlvmPtr)]
    pub res: Ty,
}
