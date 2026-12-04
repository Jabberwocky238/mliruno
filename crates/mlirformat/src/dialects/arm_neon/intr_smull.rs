#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.intr.smull`: smull roundscale op
///
/// Signed Multiply Long (vector). This instruction multiplies corresponding
/// signed integer values in the lower or upper half of the vectors of the two
/// source SIMD&FP registers, places the results in a vector, and writes the
/// vector to the destination SIMD&FP register.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/simd-isas/neon/intrinsics
#[mlir::op("arm_neon.intr.smull", format = "$a `,` $b attr-dict `:` type($a) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct SMullOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub res: Type<'a>,
}
