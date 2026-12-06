use super::*;

#[mlir::op(
    "memref.cast",
    asm_name = "cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, MemRefsNormalizable, SameOperandsAndResultShape)
)]
pub struct CastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub dest: Type<'static>,
}
