use super::*;

#[mlir::op(
    "func.constant",
    asm_name = "f",
    format = "$value attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct Constant {
    pub value: Attribute<'static>,
    pub result: Type<'static>,
}
