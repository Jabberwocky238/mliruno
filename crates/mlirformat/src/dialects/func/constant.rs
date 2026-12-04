use super::*;

#[mlir::op("func.constant", asm_name = "f", format = "$value attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects(), ods("value" = C::FlatSymbolRef))]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}
