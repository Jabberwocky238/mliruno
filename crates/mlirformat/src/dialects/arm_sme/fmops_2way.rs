#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.fmops_2way`: Floating-point sum of 2 outer products and subtract
///
/// Equivalent to `fmopa_2way` but outer products are subtracted from
/// destination `result`.
///
/// Example: FP16 to FP32
/// ```mlir
/// %result = arm_sme.fmops_2way $lhs, $rhs : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
/// ```
///
/// Example: BF16 to FP32
/// ```mlir
/// %result = arm_sme.fmops_2way $lhs, $rhs : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
/// ```
///
/// Refer to
/// [fmopa_2way](#arm_smefmopa_2way-arm_smefmopa2wayop) for a detailed
/// description of 2-way outer products.
///
/// | Spec | Features |
/// | ---- | -------- |
/// | [FMOPS (widening, 2-way, FP16 to FP32)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/FMOPS--widening---Half-precision-floating-point-sum-of-outer-products-and-subtract-) | +sme |
/// | [BFMOPS (widening, 2-way, BF16 to FP32)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/BMOPS--Bitwise-exclusive-NOR-population-count-outer-product-and-subtract-) | +sme |
#[mlir::op("arm_sme.fmops_2way", format = "$lhs `,` $rhs oilist( `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs) `into` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects())]
pub struct FMops2WayOp<'a> {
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
