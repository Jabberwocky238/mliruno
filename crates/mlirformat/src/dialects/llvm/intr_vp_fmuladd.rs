#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vp.fmuladd", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Vector, K::Integer]))]
pub struct VPFMulAddOp<'a> {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    #[slot(op3_ty)]
    pub op3: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub op1_ty: Type<'a>,
    pub op2_ty: Type<'a>,
    pub op3_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
    pub res: Type<'a>,
}
