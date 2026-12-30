use super::*;

#[mlir::op(
    "memref.reshape",
    format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)",
    traits(Pure, MemrefReshape(source, shape, result))
)]
pub struct ReshapeOp {
    pub source: ValueId,
    pub shape: ValueId,
    pub result: Ty,
}

impl ReshapeOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("reshape".into())]);
}
