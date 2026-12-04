#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.convert_layout`: Convert the layout of the input operand
///
/// `convert_layout` redistribute data across subgroups and/or lanes from the `input_layout` to
/// the `target_layout`. Both `input_layout` and `target_layout` must correspond to the same programming
/// scope, such as workgroup level (wg) or subgroup level (sg) code. This operation is not valid once
/// the IR is lowered to WI level because that is the end result of all distributions.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
/// - `source`: The input vector whose data is to be redistributed. The source and
/// result types must match.
/// - `input_layout`: The layout attribute describing the current distribution of `source`
/// across subgroups and/or lanes.
/// - `target_layout`: The layout attribute describing the desired distribution of the result
/// across subgroups and/or lanes.
///
/// Example (Subgroup level):
/// ```mlir
///     %coop_a = xegpu.convert_layout %a <{
///           input_layout = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 128]>,
///           target_layout = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16]>}>
///       : vector<128x128xf16>
/// ```
#[mlir::op("xegpu.convert_layout", format = "$source prop-dict attr-dict `:` type($source)", results(result), effects(read(op), write(op)))]
pub struct ConvertLayoutOp<'a> {
    #[slot(result)]
    pub source: ValueId,
    pub input_layout: Attribute<'a>,
    pub target_layout: Attribute<'a>,
    pub result: Type<'a>,
}
