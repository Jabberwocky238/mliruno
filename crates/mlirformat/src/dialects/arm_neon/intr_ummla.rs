#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.intr.ummla`: Unsinged matrix-matrix multiply and accumulate op
///
/// UMMLA: Signed integer matrix multiply-accumulate.
///
/// Unsigned 8-bit integer matrix multiply-accumulate. This instruction
/// multiplies the 2x8 matrix of unsigned 8-bit integer values in the first
/// source vector by the 8x2 matrix of unsigned 8-bit integer values in the
/// second source vector. The resulting 2x2 32-bit integer matrix product is
/// destructively added to the 32-bit integer matrix accumulator in the
/// destination vector. This is equivalent to performing an 8-way dot product
/// per destination element.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/intrinsics/#f:@navigationhierarchiessimdisa=[Neon]&q=ummla
#[mlir::op("arm_neon.intr.ummla", format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct UmmlaOp<'a> {
    #[slot(res)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}
