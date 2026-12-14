use super::*;

#[mlir::op(
    "sparse_tensor.concatenate",
    format = "$inputs attr-dict `:` type($inputs) `to` type($result)",
    traits(RankedTensorOf<AnyType>(inputs), AnyRankedTensor(result), Concatenate(inputs, dimension, result))
)]
pub struct ConcatenateOp {
    pub inputs: Vec<ValueId>,
    #[attr(int = "index")]
    pub dimension: Attribute<'static>,
    pub result: Type<'static>,
}
