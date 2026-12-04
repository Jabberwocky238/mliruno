#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Exp`: Exponentiation of Operand 1
///
/// Result is the natural exponentiation of x; e^x.
///
/// The operand x must be a scalar or vector whose component type is
/// 16-bit or 32-bit floating-point.
///
/// Result Type and the type of x must be the same type. Results are
/// computed per component.";
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Exp %0 : f32
/// %3 = spirv.GL.Exp %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Exp", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLExpOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
