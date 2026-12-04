#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vp.select", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Integer]))]
pub struct VPSelectMinOp<'a> {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(true_val_ty)]
    pub true_val: ValueId,
    #[slot(false_val_ty)]
    pub false_val: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub cond_ty: Type<'a>,
    pub true_val_ty: Type<'a>,
    pub false_val_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
    pub res: Type<'a>,
}
