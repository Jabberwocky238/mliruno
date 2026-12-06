use super::*;

#[mlir::op(
    "bufferization.to_buffer",
    format = "$tensor (`read_only` $read_only^)? attr-dict `:` type($tensor) `to` type($buffer)",
    results(buffer),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct ToBufferOp {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[attr]
    pub read_only: bool,
    pub tensor_ty: Type<'static>,
    pub buffer: Type<'static>,
}
