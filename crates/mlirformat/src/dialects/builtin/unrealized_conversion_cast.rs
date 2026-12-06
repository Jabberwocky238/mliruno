use super::*;

#[mlir::op(
    "builtin.unrealized_conversion_cast",
    format = "($inputs^ `:` type($inputs))? `to` type($outputs) attr-dict",
    results(outputs)
)]
pub struct UnrealizedConversionCast {
    #[slot(input_types)]
    pub inputs: Vec<ValueId>,
    pub input_types: Vec<Type<'static>>,
    pub outputs: Vec<Type<'static>>,
}
