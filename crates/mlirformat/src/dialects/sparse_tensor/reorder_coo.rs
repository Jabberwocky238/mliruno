use super::*;

#[mlir::op(
    "sparse_tensor.reorder_coo",
    format = "$algorithm $input_coo attr-dict `:` type($input_coo) `to` type($result_coo)",
    traits(AnySparseTensor(input_coo, result_coo), ReorderCoo(input_coo, result_coo))
)]
pub struct ReorderCOOOp {
    pub input_coo: ValueId,
    pub algorithm: SortKind,
    pub result_coo: Type<'static>,
}
