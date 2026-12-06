use super::*;

#[mlir::op(
    "memref.memory_space_cast",
    asm_name = "memspacecast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, MemRefsNormalizable, SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct MemorySpaceCastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub dest: Type<'static>,
}
