use super::*;

#[mlir::op(
    "llvm.intr.var.annotation",
    traits(AllTypesMatch(annotation, file_name, attr))
)]
pub struct VarAnnotation {
    pub val: ValueId,
    pub annotation: ValueId,
    #[name = "fileName"]
    pub file_name: ValueId,
    #[dtype(is = i32)]
    pub line: ValueId,
    pub attr: ValueId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VarAnnotation {}

impl crate::IRPrint for VarAnnotation {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
