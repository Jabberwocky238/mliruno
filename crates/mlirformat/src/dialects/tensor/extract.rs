use super::*;

#[mlir::op(
    "tensor.extract",
    asm_name = "extracted",
    format = "$tensor `[` $indices `]` attr-dict `:` type($tensor)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ExtractOp {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub tensor_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    #[dtype(el = tensor_ty)]
    pub result: Type<'static>,
}
