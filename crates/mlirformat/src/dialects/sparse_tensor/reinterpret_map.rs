use super::*;

#[mlir::op(
    "sparse_tensor.reinterpret_map",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
)]
pub struct ReinterpretMapOp {
    pub source: ValueId,
    pub dest: Type<'static>,
}
