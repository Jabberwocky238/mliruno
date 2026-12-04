#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sve.intr.convert.to.svbool", results(res), kinds(operands = [K::Vector]))]
pub struct ConvertToSvboolIntrOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    pub mask_ty: Type<'a>,
    pub res: Type<'a>,
}
