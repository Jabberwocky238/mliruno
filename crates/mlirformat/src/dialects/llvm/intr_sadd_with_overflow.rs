#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.sadd.with.overflow", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsElementType), effects())]
pub struct SAddWithOverflowOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub res: Type<'a>,
}
