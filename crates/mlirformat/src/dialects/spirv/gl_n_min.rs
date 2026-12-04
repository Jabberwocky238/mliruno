#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.NMin`: Return minimum of two floating-point operands, NaN-aware
///
/// Result is y if y < x; otherwise result is x, where x and y are interpreted
/// as floating-point. NMin considers a NaN argument as missing, so if one
/// operand is a NaN the result is the other operand. If both operands are NaNs,
/// the result is a NaN.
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
/// %2 = spirv.GL.NMin %0, %1 : f32
/// %3 = spirv.GL.NMin %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.NMin", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLNMinOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
