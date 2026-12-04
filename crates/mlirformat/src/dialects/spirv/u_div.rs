#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.UDiv`: Unsigned-integer division of Operand 1 divided by Operand 2.
///
/// Result Type must be a scalar or vector of integer type, whose Signedness
/// operand is 0.
///
/// The types of Operand 1 and Operand 2 both must be the same as Result
/// Type.
///
/// Results are computed per component.  The resulting value is undefined
/// if Operand 2 is 0.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.UDiv %0, %1 : i32
/// %5 = spirv.UDiv %2, %3 : vector<4xi32>
/// ```
#[mlir::op("spirv.UDiv", format = "$operand1 `,` $operand2 attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UnsignedOp, UsableInSpecConstantOp), effects())]
pub struct UDivOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}
