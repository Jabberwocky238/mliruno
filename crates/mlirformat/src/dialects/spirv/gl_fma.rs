#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Fma`: Computes a * b + c.
///
/// In uses where this operation is decorated with NoContraction:
///
/// - fma is considered a single operation, whereas the expression a * b + c
///   is considered two operations.
/// - The precision of fma can differ from the precision of the expression
///   a * b + c.
/// - fma will be computed with the same precision as any other fma decorated
///   with NoContraction, giving invariant results for the same input values
///   of a, b, and c.
///
/// Otherwise, in the absence of a NoContraction decoration, there are no
/// special constraints on the number of operations or difference in precision
/// between fma and the expression a * b +c.
///
/// The operands must all be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of all operands must be the same type. Results
/// are computed per component.
///
/// <!-- End of AutoGen section -->
/// ```text
/// fma-op ::= ssa-id `=` `spirv.GL.Fma` ssa-use, ssa-use, ssa-use `:`
///            float-scalar-vector-type
/// ```
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GL.Fma %a, %b, %c : f32
/// %1 = spirv.GL.Fma %a, %b, %c : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Fma", format = "$x `,` $y `,` $z attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GLFmaOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(result)]
    pub y: ValueId,
    #[slot(result)]
    pub z: ValueId,
    pub result: Type<'a>,
}
