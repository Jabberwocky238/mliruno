use super::*;

#[mlir::op(
    "sparse_tensor.number_of_entries",
    format = "$tensor attr-dict `:` type($tensor)",
)]
pub struct NumberOfEntriesOp {
    pub tensor: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
