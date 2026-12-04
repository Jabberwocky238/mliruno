#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Distance`: Return distance between two points
///
/// Result is the distance between p0 and p1, i.e., length(p0 - p1).
///
/// The operands must all be a scalar or vector whose component type is floating-point.
///
/// Result Type must be a scalar of the same type as the component type of the operands.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Distance %0, %1 : vector<3xf32>, vector<3xf32> -> f32
/// ```
#[mlir::op("spirv.GL.Distance", format = "$p0 `,` $p1 attr-dict `:` type($p0) `,` type($p1) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GLDistanceOp<'a> {
    #[slot(p0_ty)]
    pub p0: ValueId,
    #[slot(p0_ty)]
    pub p1: ValueId,
    pub p0_ty: Type<'a>,
    pub result: Type<'a>,
}
