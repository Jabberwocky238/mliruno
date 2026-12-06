//! arm_sve 方言的变换 op（`transform.arm_sve.*` 与 `transform.apply_patterns.arm_sve.*` 等）

#[allow(unused_imports)]
use super::*;

mod apply_patterns_arm_sve_vector_contract_to_bfmmla;
mod apply_patterns_arm_sve_vector_contract_to_i8mm;

pub use apply_patterns_arm_sve_vector_contract_to_bfmmla::ApplyArmSVELowerContractionToBFMMLAPatternsOp;
pub use apply_patterns_arm_sve_vector_contract_to_i8mm::ApplyArmSVELowerContractionToI8MMPatternsOp;
