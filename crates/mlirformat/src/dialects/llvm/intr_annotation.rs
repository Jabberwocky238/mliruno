#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.annotation", results(res), kinds(operands = [K::Integer, K::Any, K::Any, K::Integer], results = [K::Integer]))]
pub struct Annotation<'a> {
    #[slot(res)]
    pub integer: ValueId,
    #[slot(annotation_ty)]
    pub annotation: ValueId,
    #[slot(annotation_ty, name = "fileName")]
    pub file_name: ValueId,
    #[slot(line_ty)]
    pub line: ValueId,
    pub annotation_ty: Type<'a>,
    #[dtype(is = i32)]
    pub line_ty: Type<'a>,
    pub res: Type<'a>,
}
