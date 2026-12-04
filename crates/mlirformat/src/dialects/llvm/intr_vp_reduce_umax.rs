#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vp.reduce.umax", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Integer, K::Vector, K::Vector, K::Integer]))]
pub struct VPReduceUMaxOp<'a> {
    #[slot(satrt_value_ty)]
    pub satrt_value: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub satrt_value_ty: Type<'a>,
    pub val_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
    pub res: Type<'a>,
}
