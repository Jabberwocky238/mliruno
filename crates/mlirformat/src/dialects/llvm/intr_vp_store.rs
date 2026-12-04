#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vp.store", kinds(operands = [K::Vector, K::Any, K::Vector, K::Integer]))]
pub struct VPStoreOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub val_ty: Type<'a>,
    pub ptr_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'a>,
}
