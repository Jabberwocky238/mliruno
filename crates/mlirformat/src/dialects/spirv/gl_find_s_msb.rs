#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FindSMsb`: Signed-integer most-significant bit, with Value interpreted as a signed integer
///
/// For positive numbers, the result will be the bit number of the most significant
/// 1-bit. For negative numbers, the result will be the bit number of the most
/// significant 0-bit. For a Value of 0 or -1, the result is -1.
///
/// Result Type and the type of Value must both be integer scalar or
/// integer vector types. Result Type and operand types must have the
/// same number of components with the same component width. Results are
/// computed per component.
///
/// This instruction is currently limited to 32-bit width components.
#[mlir::op("spirv.GL.FindSMsb", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLFindSMsbOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
