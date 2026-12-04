#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Reflect`: Calculate reflection direction vector
///
/// For the incident vector I and surface orientation N, the result is the reflection direction:
///
/// I - 2 * dot(N, I) * N
///
/// N must already be normalized in order to achieve the desired result.
///
/// The operands must all be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of all operands must be the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Reflect %0, %1 : f32
/// %3 = spirv.GL.Reflect %0, %1 : vector<3xf32>
/// ```
#[mlir::op("spirv.GL.Reflect", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLReflectOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
