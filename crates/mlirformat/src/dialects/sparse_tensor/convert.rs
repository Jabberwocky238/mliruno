use super::*;

#[mlir::op(
    "sparse_tensor.convert",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(AnyRankedTensor(source, dest), Convert(source, dest))
)]
pub struct ConvertOp {
    pub source: ValueId,
    pub dest: Type<'static>,
}
