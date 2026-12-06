use super::*;

#[mlir::op(
    "complex.create",
    format = "$real `,` $imaginary attr-dict `:` type($complex)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(real, imaginary))
)]
pub struct CreateOp {
    #[dtype(map(complex, part_type))]
    pub real: ValueId,
    pub imaginary: ValueId,
    pub complex: Type<'static>,
}
