#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Cross`: Return the cross product of two 3-component vectors
///
/// Result is the cross product of x and y, i.e., the resulting components are, in order:
///
/// x[1] * y[2] - y[1] * x[2]
///
/// x[2] * y[0] - y[2] * x[0]
///
/// x[0] * y[1] - y[0] * x[1]
///
/// All the operands must be vectors of 3 components of a floating-point type.
///
/// Result Type and the type of all operands must be the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Cross %0, %1 : vector<3xf32>
/// %3 = spirv.GL.Cross %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Cross", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLCrossOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
