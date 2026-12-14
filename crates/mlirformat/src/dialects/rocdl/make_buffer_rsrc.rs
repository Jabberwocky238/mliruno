use super::*;

#[mlir::op(
    "rocdl.make.buffer.rsrc",
    format = "operands attr-dict `:` type($base) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyPointer(base), I16(stride), I64(num_records), I32(flags), LLVM_AnyPointer(res))
)]
pub struct MakeBufferRsrcOp {
    #[dtype(stripped = "!llvm.ptr")]
    pub base: ValueId,
    #[dtype(is = i16)]
    pub stride: ValueId,
    #[name = "numRecords"]
    #[dtype(is = i64)]
    pub num_records: ValueId,
    #[dtype(is = i32)]
    pub flags: ValueId,
    #[dtype(stripped = "!llvm.ptr")]
    pub res: Type<'static>,
}
