use super::*;

/// `arm.sme.usmopa_4way`（上游 `arm_sme.usmopa_4way`）：无符号 × 有符号四路外积累加（`usmopa`）
#[mlir::op(
    "arm.sme.usmopa_4way",
    format = "$lhs `,` $rhs oilist( `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs) `into` type($result)",
    traits(Pure, AllTypesMatch(lhs, rhs), AllTypesMatch(acc, result), AnyVectorOfNonZeroRank(rhs, lhs_mask, rhs_mask, acc), OuterProductMasks(lhs, rhs, lhs_mask, rhs_mask), Widening4Way(lhs, acc, result), AnyTypeOf<(SveI8x16, SveI16x8)>(lhs), AnyTypeOf<(Tile4xI32, Tile2xI64)>(result))
)]
pub struct SmeUsmopa4wayOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "lhsMask"]
    #[dtype(map(lhs, crate::Shaped::i1_like))]
    pub lhs_mask: Option<ValueId>,
    #[name = "rhsMask"]
    #[dtype(map(rhs, crate::Shaped::i1_like))]
    pub rhs_mask: Option<ValueId>,
    pub acc: Option<ValueId>,
    pub result: Ty,
}
