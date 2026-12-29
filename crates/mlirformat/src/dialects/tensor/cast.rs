use super::*;

#[mlir::op(
    "tensor.cast",
    asm_name = "cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(Pure, TensorCastCompatible(source, dest))
)]
pub struct CastOp {
    pub source: ValueId,
    pub dest: Ty,
}
