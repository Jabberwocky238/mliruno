use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tensor.scatter",
    format = "$source `into` $dest `[` $indices `]` `scatter_dims` `(` $scatter_dims `)` (`unique` $unique^)? attr-dict `:` functional-type($source $dest $indices, $result)",
    traits(Pure, TensorScatter(source, dest, indices, scatter_dims, unique))
)]
pub struct ScatterOp {
    pub source: ValueId,
    pub dest: ValueId,
    pub indices: ValueId,
    #[attr(dense = "i64")]
    pub scatter_dims: Attr,
    pub unique: bool,
    pub result: Ty,
}

impl ScatterOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("scatter".into())]);
}
