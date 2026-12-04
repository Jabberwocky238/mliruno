#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.ptr.annotation", results(res), kinds(operands = [K::Any, K::Any, K::Any, K::Integer, K::Any]))]
pub struct PtrAnnotation<'a> {
    #[slot(res)]
    pub ptr: ValueId,
    #[slot(annotation_ty)]
    pub annotation: ValueId,
    #[slot(annotation_ty, name = "fileName")]
    pub file_name: ValueId,
    #[slot(line_ty)]
    pub line: ValueId,
    #[slot(annotation_ty)]
    pub attr: ValueId,
    pub annotation_ty: Type<'a>,
    #[dtype(is = i32)]
    pub line_ty: Type<'a>,
    pub res: Type<'a>,
}
