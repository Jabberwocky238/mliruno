use super::*;

#[mlir::op(
    "tensor.extract",
    asm_name = "extracted",
    format = "$tensor `[` $indices `]` attr-dict `:` type($tensor)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ExtractIndices(tensor, indices))
)]
pub struct ExtractOp {
    pub tensor: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(el = tensor)]
    pub result: Type<'static>,
}
