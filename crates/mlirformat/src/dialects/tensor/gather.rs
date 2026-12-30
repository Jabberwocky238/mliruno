use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tensor.gather",
    format = "$source `[` $indices `]` `gather_dims` `(` $gather_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $indices, $result)",
    traits(Pure, TensorGather(source, indices, gather_dims, result))
)]
pub struct GatherOp {
    pub source: ValueId,
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub gather_dims: Attr,
    pub unique: bool,
    pub result: Ty,
}

impl GatherOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("gather".into())]);
}
