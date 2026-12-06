use super::*;

#[mlir::op(
    "memref.get_global",
    format = "$name `:` type($result) attr-dict",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct GetGlobalOp {
    pub name: Attribute<'static>,
    pub result: Type<'static>,
}
