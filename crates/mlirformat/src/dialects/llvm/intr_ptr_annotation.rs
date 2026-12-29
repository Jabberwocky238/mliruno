use super::*;

#[mlir::op(
    "llvm.intr.ptr.annotation",
    traits(AllTypesMatch(annotation, file_name, attr), AllTypesMatch(ptr, res))
)]
pub struct PtrAnnotation {
    pub ptr: ValueId,
    pub annotation: ValueId,
    #[name = "fileName"]
    pub file_name: ValueId,
    #[dtype(is = i32)]
    pub line: ValueId,
    pub attr: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for PtrAnnotation {}

impl crate::IRPrint for PtrAnnotation {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
