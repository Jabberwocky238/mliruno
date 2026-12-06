use super::*;

#[mlir::op(
    "complex.create",
    format = "$real `,` $imaginary attr-dict `:` type($complex)",
    results(complex),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CreateOp {
    #[slot(part)]
    pub real: ValueId,
    #[slot(part)]
    pub imaginary: ValueId,
    #[dtype(map(complex, part_type))]
    pub part: Type<'static>,
    pub complex: Type<'static>,
}
