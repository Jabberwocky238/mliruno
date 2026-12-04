#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.NMax`: Return maximum of two floating-point operands, NaN-aware
///
/// Result is y if x < y; otherwise result is x, where x and y are interpreted
/// as floating-point. NMax considers a NaN argument as missing, so if one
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
/// %2 = spirv.GL.NMax %0, %1 : f32
/// %3 = spirv.GL.NMax %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.NMax", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLNMaxOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
