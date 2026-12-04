#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.usmmla`: Matrix-matrix multiply and accumulate op
///
/// USMMLA: Unsigned by signed integer matrix multiply-accumulate.
///
/// The unsigned by signed integer matrix multiply-accumulate operation
/// multiplies the 2×8 matrix of unsigned 8-bit integer values held
/// the first source vector by the 8×2 matrix of signed 8-bit integer
/// values in the second source vector. The resulting 2×2 widened 32-bit
/// integer matrix product is then added to the 32-bit integer matrix
/// accumulator.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op("arm_sve.usmmla", format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct UsmmlaOp<'a> {
    #[slot(dst)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub dst: Type<'a>,
}
