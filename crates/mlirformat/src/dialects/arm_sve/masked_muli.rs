#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.masked.muli`: masked multiplication for scalable vectors of integers
///
/// The `arm_sve.masked.muli` operation takes one scalable vector mask
/// and two scalable vector operands, and perform integer multiplication on active lanes. Inactive lanes will keep the value of
/// the first operand.
#[mlir::op("arm_sve.masked.muli", format = "$mask `,` $src1 `,` $src2 attr-dict `:` type($mask) `,` type($res)", results(res), traits(IsCommutative), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct ScalableMaskedMulIOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(res)]
    pub src1: ValueId,
    #[slot(res)]
    pub src2: ValueId,
    #[dtype(i1 = res)]
    pub mask_ty: Type<'a>,
    pub res: Type<'a>,
}
