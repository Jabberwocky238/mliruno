use super::*;

#[mlir::op(
    "llvm.intr.nearbyint",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct NearbyintOp {
    #[name = "in"]
    pub in_: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
