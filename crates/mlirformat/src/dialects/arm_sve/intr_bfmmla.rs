#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from arm_sve.gen.rs ----

/// `arm_sve.intr.bfmmla`: BFloat16 matrix multiply-accumulate
///
/// BFMMLA: BFloat16 matrix multiply-accumulate into 2×2 matrices";
///
/// This operation multiplies the 2x4 BFloat16 matrix held in each 128-bit
/// segment of the first source vector by the 4x2 BFloat16 matrix in the
/// corresponding segment of the second source vector, then accumulates
/// this intermediate result with the 2x2 Float32 matrix in the corresponding
/// segment of the accumulator vector, yielding the final 2x2 Float32
/// segment of the result.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op("arm_sve.intr.bfmmla", format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct BfmmlaOp<'a> {
    #[slot(res)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}
