use super::*;

use mlircontext::Attr;

/// `arm.sme.outerproduct`（上游 `arm_sme.outerproduct`）：两个可伸缩向量的外积，累加（`kind<add>`）或累减（`kind<sub>`）进瓦片（`fmopa` / `fmops` 等）
#[mlir::op(
    "arm.sme.outerproduct",
    format = "$lhs `,` $rhs oilist( `kind` `` $kind | `acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)` ) attr-dict `:` type($lhs) `,` type($rhs)",
    traits(Pure, AllTypesMatch(lhs, rhs), AllTypesMatch(acc, result), AnyTypeOf<SmeSveVector>(lhs, rhs), AnyTypeOf<SmeSvePredicate>(lhs_mask, rhs_mask), AnyTypeOf<SMETile>(acc, result), OuterProductMasks(lhs, rhs, lhs_mask, rhs_mask), OuterProductTile(lhs, acc, result))
)]
pub struct SmeOuterProductOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "lhsMask"]
    #[dtype(i1 = lhs)]
    pub lhs_mask: Option<ValueId>,
    #[name = "rhsMask"]
    #[dtype(i1 = rhs)]
    pub rhs_mask: Option<ValueId>,
    pub acc: Option<ValueId>,
    #[attr(dialect = "arm.sme.kind", default = "<add>")]
    pub kind: Option<Attr>,
    #[dtype(map(lhs, square_tile))]
    pub result: Ty,
}
