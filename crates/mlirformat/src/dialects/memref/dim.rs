use super::*;

#[mlir::op(
    "memref.dim",
    asm_name = "dim",
    format = "attr-dict $source `,` $index `:` type($source)",
    traits(ConditionallySpeculatable, MemRefsNormalizable, NoMemoryEffect, AnyNon0RankedOrUnrankedMemRef(source), Index(index, result))
)]
pub struct DimOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub index: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
