#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.readlane`: Get the value in the specific lane.
///
/// Get the value in lane `src1` from input `src0`.
///
/// Example:
/// ```mlir
/// // Scalar readlane.
/// %0 = rocdl.readlane %src0, %idx : (f32, i32) -> f32
///
/// // Vector readlane.
/// %1 = rocdl.readlane %src1, %idx : (vector<2xf32>, i32) -> vector<2xf32>
/// ```
#[mlir::op("rocdl.readlane", format = "$src0 `,` $src1 attr-dict `:` `(` type($src0) `,` type($src1) `)` `->` type($res)", results(res), kinds(operands = [K::Any, K::Integer]))]
pub struct ReadlaneOp<'a> {
    #[slot(res)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[dtype(is = i32)]
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}
