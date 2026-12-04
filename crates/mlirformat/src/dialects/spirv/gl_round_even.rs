#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.RoundEven`: Rounds to the nearest even whole number
///
/// Result is the value equal to the nearest whole number to x. A fractional
/// part of 0.5 will round toward the nearest even whole number. (Both 3.5 and
/// 4.5 for x will be 4.0.)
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
/// %2 = spirv.GL.RoundEven %0 : f32
/// %3 = spirv.GL.RoundEven %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.RoundEven", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLRoundEvenOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
