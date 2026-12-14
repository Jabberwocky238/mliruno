use super::*;

/// `arm.sme.fmops_2way`（上游 `arm_sme.fmops_2way`）：浮点两路外积累减（`fmops`，宽化）
#[mlir::op(
    "arm.sme.fmops_2way",
    format = "$lhs `,` $rhs oilist( `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs) `into` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AttrSizedOperandSegments, AllTypesMatch(lhs, rhs), AllTypesMatch(acc, result), AnyVectorOfNonZeroRank(rhs, lhs_mask, rhs_mask, acc), OuterProductMasks(lhs, rhs, lhs_mask, rhs_mask), Widening2Way(lhs, acc, result), AnyTypeOf<SveF16BF16x8>(lhs), AnyTypeOf<Tile4xF32>(result))
)]
pub struct SmeFmops2wayOp {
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
