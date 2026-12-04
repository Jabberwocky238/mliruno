#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitReverse`: Reverse the bits in an object.
///
/// Results are computed per component.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Base must be the same as Result Type.
///
/// The bit-number n of the result will be taken from bit-number Width - 1 -
/// n of Base, where Width is the OpTypeInt operand of the Result Type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.BitReverse %0 : i32
/// %3 = spirv.BitReverse %1 : vector<4xi32>
/// ```
#[mlir::op("spirv.BitReverse", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct BitReverseOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
