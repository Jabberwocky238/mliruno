use super::*;

#[mlir::op(
    "llvm.intr.ptr.annotation", generic_only,
    results(res)
)]
pub struct PtrAnnotation {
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
    pub annotation_ty: Type<'static>,
    #[dtype(is = i32)]
    pub line_ty: Type<'static>,
    pub res: Type<'static>,
}
