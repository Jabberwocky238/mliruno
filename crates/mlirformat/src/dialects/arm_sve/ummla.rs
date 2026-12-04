#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.ummla`: Matrix-matrix multiply and accumulate op
///
/// UMMLA: Unsigned integer matrix multiply-accumulate.
///
/// This function maps to the UMMLA instruction, and it takes signless integer
/// operands that the operation interprets as unsigned. It partitions the inputs
/// into 128-bit quadwords, with the first input containing a row-by-row 2×2
/// matrix of 32-bit integers, the second input containing a row-by-row 2×8
/// matrix of 8-bit integers, and the third input containing a column-by-column
/// 8×2 matrix of 8-bit integers. For each quadword, they multiply the second
/// input matrix by the third input matrix using natural arithmetic and then add
/// the result to the first input using modular arithmetic.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op("arm_sve.ummla", format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct UmmlaOp<'a> {
    #[slot(dst)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub dst: Type<'a>,
}
