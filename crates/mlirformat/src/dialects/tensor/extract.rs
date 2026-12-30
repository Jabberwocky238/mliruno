use super::*;

#[mlir::op(
    "tensor.extract",
    format = "$tensor `[` $indices `]` attr-dict `:` type($tensor)",
    traits(Pure, ExtractIndices(tensor, indices))
)]
pub struct ExtractOp {
    pub tensor: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(map(tensor, crate::Shaped::elem_of))]
    pub result: Ty,
}

impl ExtractOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("extracted".into())]);
}
