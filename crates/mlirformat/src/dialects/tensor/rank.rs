use super::*;

#[mlir::op(
    "tensor.rank",
    asm_name = "rank",
    format = "$tensor attr-dict `:` type($tensor)",
    traits(Pure, AnyTensor(tensor), Index(result))
)]
pub struct RankOp {
    pub tensor: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}
