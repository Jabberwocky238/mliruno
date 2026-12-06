use super::*;

#[mlir::op(
    "bufferization.to_buffer",
    format = "$tensor (`read_only` $read_only^)? attr-dict `:` type($tensor) `to` type($buffer)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct ToBufferOp {
    pub tensor: ValueId,
    #[attr]
    pub read_only: bool,
    pub buffer: Type<'static>,
}
