#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Pow`: Return x raised to the y power of two operands
///
/// Result is x raised to the y power; x^y.
///
/// The resulting value is poison if x < 0. Result is poison if x = 0 and y ≤ 0.
///
/// The operand x and y must be a scalar or vector whose component type is
/// 16-bit or 32-bit floating-point.
///
/// Result Type and the type of all operands must be the same type. Results are
/// computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Pow %0, %1 : f32
/// %3 = spirv.GL.Pow %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Pow", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(SameOperandsAndResultType), effects())]
pub struct GLPowOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
