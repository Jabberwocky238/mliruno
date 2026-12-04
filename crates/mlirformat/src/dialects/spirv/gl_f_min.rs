#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FMin`: Return minimum of two floating-point operands
///
/// Result is y if y < x; otherwise result is x. Which operand is the result
/// if one of the operands is a NaN is implementation-dependent.
///
/// The operands must all be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of all operands must be the same type. Results are
/// computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.FMin %0, %1 : f32
/// %3 = spirv.GL.FMin %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.FMin", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLFMinOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
