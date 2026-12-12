use super::*;

/// Obtain access to a global variable
#[mlir::op(
    "emitc.get_global",
    format = "$name `:` type($result) attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GetGlobalOp {
    pub name: Attribute<'static>,
    pub result: Type<'static>,
}
