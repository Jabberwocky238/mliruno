#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from arm_neon.gen.rs ----

/// `arm_neon.intr.bfmmla`: BFloat16 matrix multiply-accumulate to single-precision
///
/// BFMMLA: BFloat16 matrix multiply-accumulate to single-precision.
///
/// The operation multiplies the 2x4 BFloat16 matrix in the first source vector
/// with the 4x2 BFloat16 matrix in the second source vector, then accumulates
/// this intermediate result with the 2x2 Float32 matrix in the accumulator
/// vector, yielding the final 2x2 Float32 result.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/intrinsics/vbfmmlaq_f32
#[mlir::op("arm_neon.intr.bfmmla", format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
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
