use super::*;

#[mlir::op(
    "tensor.bitcast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TensorOf<(AnySignlessInteger, AnyUnsignedInteger, AnySignedInteger, AnyFloat)>(source, dest), BitcastCompatible(source, dest))
)]
pub struct BitcastOp {
    pub source: ValueId,
    pub dest: Type<'static>,
}
