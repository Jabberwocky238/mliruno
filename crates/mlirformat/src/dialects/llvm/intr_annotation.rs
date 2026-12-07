use super::*;

#[mlir::op(
    "llvm.intr.annotation",
    generic_only,
    traits(AllTypesMatch(annotation, file_name), AllTypesMatch(integer, res))
)]
pub struct Annotation {
    pub integer: ValueId,
    pub annotation: ValueId,
    #[name = "fileName"]
    pub file_name: ValueId,
    #[dtype(is = i32)]
    pub line: ValueId,
    pub res: Type<'static>,
}
