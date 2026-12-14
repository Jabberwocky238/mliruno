use super::*;

/// `arm.sme.sumopa_4way`（上游 `arm_sme.sumopa_4way`）：有符号 × 无符号四路外积累加（`sumopa`）
#[mlir::op(
    "arm.sme.sumopa_4way",
    format = "$lhs `,` $rhs oilist( `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs) `into` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AttrSizedOperandSegments, AllTypesMatch(lhs, rhs), AllTypesMatch(acc, result), AnyVectorOfNonZeroRank(rhs, lhs_mask, rhs_mask, acc), OuterProductMasks(lhs, rhs, lhs_mask, rhs_mask), Widening4Way(lhs, acc, result), AnyTypeOf<(SveI8x16, SveI16x8)>(lhs), AnyTypeOf<(Tile4xI32, Tile2xI64)>(result))
)]
pub struct SmeSumopa4wayOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "lhsMask"]
    #[dtype(i1 = lhs)]
    pub lhs_mask: Option<ValueId>,
    #[name = "rhsMask"]
    #[dtype(i1 = rhs)]
    pub rhs_mask: Option<ValueId>,
    pub acc: Option<ValueId>,
    pub result: Type<'static>,
}
