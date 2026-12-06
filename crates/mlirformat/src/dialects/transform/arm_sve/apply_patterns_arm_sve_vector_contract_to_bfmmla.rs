use super::*;

#[mlir::op(
    "transform.apply_patterns.arm_sve.vector_contract_to_bfmmla",
    format = "attr-dict"
)]
pub struct ApplyArmSVELowerContractionToBFMMLAPatternsOp {

}
