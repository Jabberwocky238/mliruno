#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Step`: Return 0.0 if x < edge, else 1.0
///
/// Result is 0.0 if x < edge; otherwise result is 1.0.
///
/// The operands must all be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of all operands must be the same type. Results
/// are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Step %edge, %x : f32
/// %3 = spirv.GL.Step %edge, %x : vector<3xf32>
/// ```
#[mlir::op("spirv.GL.Step", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLStepOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
