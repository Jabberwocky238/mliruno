use super::*;

#[mlir::op(
    "complex.constant",
    asm_name = "cst",
    format = "$value attr-dict `:` type($complex)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, ArrayAttr(value), AnyComplex(complex), ComplexConstant(value, complex))
)]
pub struct ConstantOp {
    pub value: Attribute<'static>,
    pub complex: Type<'static>,
}
