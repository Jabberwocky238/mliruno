#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.masked.compressstore", kinds(operands = [K::Vector, K::Any, K::Vector]))]
pub struct masked_compressstore<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    pub ptr_ty: Type<'a>,
    pub mask_ty: Type<'a>,
}
