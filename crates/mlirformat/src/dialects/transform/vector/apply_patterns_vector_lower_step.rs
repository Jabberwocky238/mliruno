use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.lower_step",
    format = "`index_bitwidth` `=` $index_bitwidth attr-dict"
)]
pub struct ApplyLowerStepPatternsOp {
    #[attr(int = "i64")]
    pub index_bitwidth: Attribute<'static>,
}
