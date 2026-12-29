use super::*;

use mlircontext::Attr;

/// Convert the layout of the input operand
#[mlir::op(
    "xegpu.convert_layout",
    format = "$source prop-dict attr-dict `:` type($source)",
    traits(AllTypesMatch(source, result), ConvertLayout(source, input_layout, target_layout), ReadsAny, WritesAny)
)]
pub struct ConvertLayoutOp {
    pub source: ValueId,
    pub input_layout: Attr,
    pub target_layout: Attr,
    pub result: Ty,
}
