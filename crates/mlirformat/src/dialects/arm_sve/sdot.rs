#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.sdot`: Vector-vector dot product and accumulate op
///
/// SDOT: Signed integer addition of dot product.
///
/// This function maps to the SDOT instruction, and it takes signless integer
/// operands that the operation interprets as signed. It partitions the second
/// and third vector inputs into groups of four elements. They calculate the dot
/// product of each group (without loss of precision) and then add each result
/// to the overlapping element of the first vector input.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op("arm_sve.sdot", format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct SdotOp<'a> {
    #[slot(dst)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub dst: Type<'a>,
}
