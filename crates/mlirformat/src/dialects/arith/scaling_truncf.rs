use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.scaling_truncf",
    format = "$in `,` $scale ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    traits(Pure, Scalarizable, Tensorizable, Vectorizable, Elementwise)
)]
pub struct ScalingTruncF {
    #[name = "in"]
    pub input: ValueId,
    pub scale: ValueId,
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attr>,
    pub out: Ty,
}
