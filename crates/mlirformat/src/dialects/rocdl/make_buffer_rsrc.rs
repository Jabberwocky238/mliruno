#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.make.buffer.rsrc", format = "$base `,` $stride `,` $numRecords `,` $flags attr-dict `:` type($base) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Any, K::Integer, K::Integer, K::Integer]))]
pub struct MakeBufferRsrcOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(num_records_ty, name = "numRecords")]
    pub num_records: ValueId,
    #[slot(flags_ty)]
    pub flags: ValueId,
    #[dtype(strip = "llvm.ptr")]
    pub base_ty: Type<'a>,
    #[dtype(is = i16)]
    pub stride_ty: Type<'a>,
    #[dtype(is = i64)]
    pub num_records_ty: Type<'a>,
    #[dtype(is = i32)]
    pub flags_ty: Type<'a>,
    #[dtype(strip = "llvm.ptr")]
    pub res: Type<'a>,
}
