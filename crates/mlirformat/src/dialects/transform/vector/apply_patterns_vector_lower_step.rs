use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.lower_step",
    format = "`index_bitwidth` `=` $index_bitwidth attr-dict",
    traits(I64Attr(index_bitwidth))
)]
pub struct ApplyLowerStepPatternsOp {
    #[attr(int = "i64")]
    pub index_bitwidth: Attribute<'static>,
}
