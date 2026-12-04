#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.masked.expandload", results(res), kinds(operands = [K::Any, K::Vector, K::Vector]))]
pub struct masked_expandload<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(passthru_ty)]
    pub passthru: ValueId,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub ptr_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub passthru_ty: Type<'a>,
    pub res: Type<'a>,
}
