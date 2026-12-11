use super::*;

/// Convert the layout of the input operand
#[mlir::op(
    "xegpu.convert_layout",
    format = "$source prop-dict attr-dict `:` type($source)",
    traits(AllTypesMatch(source, result))
)]
pub struct ConvertLayoutOp {
    pub source: ValueId,
    pub input_layout: Attribute<'static>,
    pub target_layout: Attribute<'static>,
    pub result: Type<'static>,
}
