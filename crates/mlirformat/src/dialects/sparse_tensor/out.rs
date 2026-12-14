use super::*;

#[mlir::op(
    "sparse_tensor.out",
    format = "$tensor `,` $dest attr-dict `:` type($tensor) `,` type($dest)",
    traits(AnySparseTensor(tensor))
)]
pub struct OutOp {
    pub tensor: ValueId,
    pub dest: ValueId,
}
