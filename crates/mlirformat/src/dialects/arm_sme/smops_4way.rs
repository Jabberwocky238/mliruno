#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.smops_4way`: Signed integer sum of 4 outer products and subtract
///
/// Equivalent to `smopa_4way` but outer products are subtracted from
/// destination `result`.
///
/// Example: I8 to I32
/// ```mlir
/// %result = arm_sme.smops_4way $lhs, $rhs : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
/// ```
///
/// Example: I16 to I64
/// ```mlir
/// %result = arm_sme.smops_4way $lhs, $rhs : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
/// ```
///
/// Refer to [smopa_4way](#arm_smesmopa_4way-arm_smesmopa4wayop) for a
/// detailed description of 4-way outer products.
///
/// | Spec | Features |
/// | ---- | -------- |
/// | [SMOPS (4-way)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/SMOPS--4-way---Signed-integer-sum-of-outer-products-and-subtract-) | +sme (32-bit), +sme-i16i64 (64-bit)|
#[mlir::op("arm_sme.smops_4way", format = "$lhs `,` $rhs oilist( `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs) `into` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects())]
pub struct SMops4WayOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[slot(lhs_mask_ty, name = "lhsMask")]
    pub lhs_mask: Vec<ValueId>,
    #[slot(rhs_mask_ty, name = "rhsMask")]
    pub rhs_mask: Vec<ValueId>,
    #[slot(result)]
    pub acc: Vec<ValueId>,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub lhs_mask_ty: Vec<Type<'a>>,
    #[dtype(i1 = lhs_ty)]
    pub rhs_mask_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
