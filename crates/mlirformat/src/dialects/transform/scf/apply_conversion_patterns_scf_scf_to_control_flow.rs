use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.scf.scf_to_control_flow",
    format = "attr-dict"
)]
pub struct ApplySCFToControlFlowPatternsOp {

}
