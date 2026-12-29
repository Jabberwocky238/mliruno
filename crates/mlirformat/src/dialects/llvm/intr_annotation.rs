use super::*;

#[mlir::op(
    "llvm.intr.annotation",
    traits(AllTypesMatch(annotation, file_name), AllTypesMatch(integer, res))
)]
pub struct Annotation {
    pub integer: ValueId,
    pub annotation: ValueId,
    #[name = "fileName"]
    pub file_name: ValueId,
    #[dtype(is = i32)]
    pub line: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for Annotation {}

impl crate::IRPrint for Annotation {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
