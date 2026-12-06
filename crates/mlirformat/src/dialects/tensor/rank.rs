use super::*;

#[mlir::op(
    "tensor.rank",
    asm_name = "rank",
    format = "$tensor attr-dict `:` type($tensor)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct RankOp {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
