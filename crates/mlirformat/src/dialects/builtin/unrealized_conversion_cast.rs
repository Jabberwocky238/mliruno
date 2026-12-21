use super::*;

#[mlir::op(
    "builtin.unrealized_conversion_cast",
    format = "($inputs^ `:` type($inputs))? `to` type($outputs) attr-dict",
    traits(Pure)
)]
pub struct UnrealizedConversionCast {
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<Ty>,
}
