use super::*;

#[mlir::op(
    "llvm.intr.ptr.annotation",
    generic_only,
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
    pub res: Type<'static>,
}
