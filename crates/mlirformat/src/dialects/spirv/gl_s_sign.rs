#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.SSign`: Returns the sign of the operand
///
/// Result is 1 if x > 0, 0 if x = 0, or -1 if x < 0, where x is interpreted as
/// a signed integer.
///
/// Result Type and the type of x must both be integer scalar or integer vector
/// types. Result Type and operand types must have the same number of components
/// with the same component width. Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.SSign %0 : i32
/// %3 = spirv.GL.SSign %1 : vector<3xi16>
/// ```
#[mlir::op("spirv.GL.SSign", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLSSignOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
