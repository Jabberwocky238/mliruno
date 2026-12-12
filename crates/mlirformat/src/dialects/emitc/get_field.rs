use super::*;

/// Obtain access to a field within a class instance
#[mlir::op(
    "emitc.get_field",
    format = "$field_name `:` type($result) attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GetFieldOp {
    pub field_name: Attribute<'static>,
    pub result: Type<'static>,
}
