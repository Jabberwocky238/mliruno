use super::*;

#[mlir::op(
    "complex.constant",
    asm_name = "cst",
    format = "$value attr-dict `:` type($complex)",
    results(complex),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct ConstantOp {
    pub value: Attribute<'static>,
    pub complex: Type<'static>,
}
