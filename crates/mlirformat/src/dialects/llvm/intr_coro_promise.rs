#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.coro.promise", format = "$handle `,` $align `,` $from attr-dict `:` functional-type($handle $align $from, $res)", results(res), kinds(operands = [K::Any, K::Integer, K::Integer]))]
pub struct CoroPromiseOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[slot(align_ty)]
    pub align: ValueId,
    #[slot(from_ty)]
    pub from: ValueId,
    pub handle_ty: Type<'a>,
    #[dtype(is = i32)]
    pub align_ty: Type<'a>,
    #[dtype(is = i1)]
    pub from_ty: Type<'a>,
    pub res: Type<'a>,
}
