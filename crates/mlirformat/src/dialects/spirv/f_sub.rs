#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FSub`: Floating-point subtraction of Operand 2 from Operand 1.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// The types of Operand 1 and Operand 2 both must be the same as Result
/// Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.FSub %0, %1 : f32
/// %5 = spirv.FSub %2, %3 : vector<4xf32>
/// ```
#[mlir::op("spirv.FSub", format = "$operand1 `,` $operand2 attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct FSubOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}
