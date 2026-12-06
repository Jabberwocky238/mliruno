use super::*;

#[mlir::op(
    "llvm.intr.var.annotation", generic_only
)]
pub struct VarAnnotation {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(annotation_ty)]
    pub annotation: ValueId,
    #[slot(annotation_ty, name = "fileName")]
    pub file_name: ValueId,
    #[slot(line_ty)]
    pub line: ValueId,
    #[slot(annotation_ty)]
    pub attr: ValueId,
    pub val_ty: Type<'static>,
    pub annotation_ty: Type<'static>,
    #[dtype(is = i32)]
    pub line_ty: Type<'static>,
}
