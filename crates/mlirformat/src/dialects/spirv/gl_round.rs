#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Round`: Rounds to the nearest whole number
///
/// Result is the value equal to the nearest whole number to x. The fraction
/// 0.5 will round in a direction chosen by the implementation, presumably
/// the direction that is fastest. This includes the possibility that
/// Round x is the same value as RoundEven x for all values of x.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Round %0 : f32
/// %3 = spirv.GL.Round %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Round", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLRoundOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
