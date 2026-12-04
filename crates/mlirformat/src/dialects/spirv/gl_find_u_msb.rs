#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FindUMsb`: Unsigned-integer most-significant bit
///
/// Results in the bit number of the most-significant 1-bit in the binary
/// representation of Value. If Value is 0, the result is -1.
///
/// Result Type and the type of Value must both be integer scalar or
/// integer vector types. Result Type and operand types must have the
/// same number of components with the same component width. Results are
/// computed per component.
///
/// This instruction is currently limited to 32-bit width components.
#[mlir::op("spirv.GL.FindUMsb", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLFindUMsbOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
