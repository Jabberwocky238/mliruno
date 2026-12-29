use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.scaling_extf",
    format = "$in `,` $scale (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    traits(Pure, Scalarizable, Tensorizable, Vectorizable, Elementwise)
)]
pub struct ScalingExtF {
    #[name = "in"]
    pub input: ValueId,
    pub scale: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attr>,
    pub out: Ty,
}
