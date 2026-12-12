use super::*;

/// Literal operation
#[mlir::op(
    "emitc.literal",
    format = "$value attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LiteralOp {
    pub value: String,
    pub result: Type<'static>,
}
