#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.landingpad", results(res))]
pub struct LandingpadOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub cleanup: bool,
    pub operand_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
