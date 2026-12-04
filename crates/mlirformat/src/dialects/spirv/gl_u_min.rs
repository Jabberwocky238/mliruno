#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UMin`: Return minimum of two unsigned integer operands
///
/// Result is y if y < x; otherwise result is x, where x and y are interpreted
/// as unsigned integers.
///
/// Result Type and the type of x and y must both be integer scalar or integer
/// vector types. Result Type and operand types must have the same number of
/// components with the same component width. Results are computed per
/// component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.UMin %0, %1 : i32
/// %3 = spirv.GL.UMin %0, %1 : vector<3xi16>
/// ```
#[mlir::op("spirv.GL.UMin", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLUMinOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
