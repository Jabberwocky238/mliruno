#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Normalize`: Normalizes a vector operand
///
/// Result is the vector in the same direction as x but with a length of 1.
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of x must be the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Normalize %0 : vector<3xf32>
/// %3 = spirv.GL.Normalize %1 : vector<4xf16>
/// ```
#[mlir::op("spirv.GL.Normalize", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLNormalizeOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
