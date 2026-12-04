#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.id", format = "$align `,` $promise `,` $coroaddr `,` $fnaddrs attr-dict `:` functional-type($align $promise $coroaddr $fnaddrs, $res)", results(res), traits(TokenProducerTrait), kinds(operands = [K::Integer, K::Any, K::Any, K::Any]))]
pub struct CoroIdOp<'a> {
    #[slot(align_ty)]
    pub align: ValueId,
    #[slot(promise_ty)]
    pub promise: ValueId,
    #[slot(coroaddr_ty)]
    pub coroaddr: ValueId,
    #[slot(fnaddrs_ty)]
    pub fnaddrs: ValueId,
    #[dtype(is = i32)]
    pub align_ty: Type<'a>,
    pub promise_ty: Type<'a>,
    pub coroaddr_ty: Type<'a>,
    pub fnaddrs_ty: Type<'a>,
    pub res: Type<'a>,
}
