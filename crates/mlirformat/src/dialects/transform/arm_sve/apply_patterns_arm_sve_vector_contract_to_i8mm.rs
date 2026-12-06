use super::*;

#[mlir::op(
    "transform.apply_patterns.arm_sve.vector_contract_to_i8mm",
    format = "attr-dict"
)]
pub struct ApplyArmSVELowerContractionToI8MMPatternsOp {

}
