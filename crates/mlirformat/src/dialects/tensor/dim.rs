use super::*;

#[mlir::op(
    "tensor.dim",
    asm_name = "dim",
    format = "attr-dict $source `,` $index `:` type($source)",
    traits(ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DimOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub index: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
