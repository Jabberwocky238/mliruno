#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.outerproduct`: Outer product with optional fused add/sub
///
/// This operation represents an outer product that fits within an SME tile.
/// All operands must be SVE vectors and the result a SME tile. Unlike
/// `vector.outerproduct` masking is on the operands (rather than the result),
/// which mirrors the SME instructions.
///
/// Example 1: Unmasked outerproduct (without accumulator)
/// ```mlir
/// // Not specifying an accumulator implicitly zeros the destination tile.
/// %result = arm_sme.outerproduct $lhs, $rhs : vector<[4]xf32>, vector<[4]xf32>
/// ```
///
/// Example 2: Unmasked outerproduct (with accumulator)
/// ```mlir
/// %result = arm_sme.outerproduct $lhs, $rhs acc($accumulator)
///             : vector<[4]xf32>, vector<[4]xf32>
/// ```
///
/// Example 3: Masked outerproduct
/// ```mlir
/// %result = arm_sme.outerproduct $lhs, $rhs masks($lhsMask, $rhsMask)
///             : vector<[4]xf32>, vector<[4]xf32>
/// ```
///
/// Example 4: Masked outerproduct (with accumulator)
/// ```mlir
/// %result = arm_sme.outerproduct $lhs, $rhs acc($accumulator) masks($lhsMask, $rhsMask)
///             : vector<[4]xf32>, vector<[4]xf32>
/// ```
#[mlir::op("arm_sme.outerproduct", format = "$lhs `,` $rhs oilist( `kind` `` $kind | `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("kind" = C::DialectCases("arm_sme.kind", Pick::OneOf(&["add", "sub"]))))]
pub struct OuterProductOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[slot(lhs_mask_ty, name = "lhsMask")]
    pub lhs_mask: Vec<ValueId>,
    #[slot(rhs_mask_ty, name = "rhsMask")]
    pub rhs_mask: Vec<ValueId>,
    #[slot(acc_ty)]
    pub acc: Vec<ValueId>,
    #[attr(dialect = "arm_sme.kind", default = "<add>")]
    pub kind: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub lhs_mask_ty: Vec<Type<'a>>,
    #[dtype(i1 = lhs_ty)]
    pub rhs_mask_ty: Vec<Type<'a>>,
    #[dtype(outer = lhs_ty)]
    pub acc_ty: Vec<Type<'a>>,
    #[dtype(outer = lhs_ty)]
    pub result: Type<'a>,
}
