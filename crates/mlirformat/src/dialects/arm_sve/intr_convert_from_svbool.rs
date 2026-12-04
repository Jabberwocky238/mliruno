#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sve.intr.convert.from.svbool", results(res), kinds(operands = [K::Vector]))]
pub struct ConvertFromSvboolIntrOp<'a> {
    #[slot(svbool_ty)]
    pub svbool: ValueId,
    pub svbool_ty: Type<'a>,
    pub res: Type<'a>,
}
