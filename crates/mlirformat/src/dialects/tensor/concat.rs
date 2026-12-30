use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tensor.concat",
    format = "`dim` `(` $dim `)` $inputs attr-dict `:` functional-type($inputs, $result)",
    traits(Pure, Concat(inputs, dim, result))
)]
pub struct ConcatOp {
    pub inputs: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dim: Attr,
    pub result: Ty,
}

impl ConcatOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("concat".into())]);
}
