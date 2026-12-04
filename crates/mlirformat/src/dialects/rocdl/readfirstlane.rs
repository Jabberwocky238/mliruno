#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.readfirstlane`: Get the value in first active lane.
///
/// Returns the value in the lowest active lane of the input operand.
///
/// Example:
/// ```mlir
/// // Scalar readfirstlane.
/// %0 = rocdl.readfirstlane %src0 : f32
///
/// // Vector readfirstlane.
/// %1 = rocdl.readfirstlane %src1 : vector<2xf32>
/// ```
#[mlir::op("rocdl.readfirstlane", format = "$src attr-dict `:` type($res)", results(res))]
pub struct ReadfirstlaneOp<'a> {
    #[slot(res)]
    pub src: ValueId,
    pub res: Type<'a>,
}
