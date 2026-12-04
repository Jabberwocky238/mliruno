#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.intr.sdot`: sdot op
///
/// Signed integer addition of dot product (vector). This instruction performs
/// the following operation on signed integer vectors: res = dot(b, c) + a,
/// where vector operands are partitioned into groups of four elements.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/simd-isas/neon/intrinsics
#[mlir::op("arm_neon.intr.sdot", format = "$a `,` $b `,` $c attr-dict `:` type($b) `,` type($c) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct SdotOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(b_ty)]
    pub c: ValueId,
    pub b_ty: Type<'a>,
    pub res: Type<'a>,
}
