use super::*;

#[mlir::op("complex.constant", asm_name = "cst", format = "$value attr-dict `:` type($complex)", results(complex), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub complex: Type<'a>,
}
