use super::*;

#[mlir::op(
    "tensor.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(Pure, TensorOf<(AnySignlessInteger, AnyUnsignedInteger, AnySignedInteger, AnyFloat)>(source, dest), TensorBitcastCompatible(source, dest))
)]
pub struct BitcastOp {
    pub source: ValueId,
    pub dest: Ty,
}
