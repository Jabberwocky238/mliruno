use super::*;

#[mlir::op(
    "memref.dim",
    asm_name = "dim",
    format = "attr-dict $source `,` $index `:` type($source)",
    results(result),
    traits(ConditionallySpeculatable, MemRefsNormalizable)
)]
pub struct DimOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
