use super::*;

#[mlir::op(
    "sparse_tensor.new",
    format = "$source attr-dict `:` type($source) `to` type($result)",
)]
pub struct NewOp {
    pub source: ValueId,
    pub result: Type<'static>,
}
