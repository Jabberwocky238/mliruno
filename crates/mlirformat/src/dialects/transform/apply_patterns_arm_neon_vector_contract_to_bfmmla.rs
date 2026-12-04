#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector contract operations should be lowered to
/// to ArmNeon dialect operations mapping to instructions from FEAT_BF16.
#[mlir::op(
    "transform.apply_patterns.arm_neon.vector_contract_to_bfmmla",
    format = "attr-dict"
)]
pub struct ApplyArmNeonContractionToBFMMLAPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_arm_neon_vector_contract_to_bfmmla_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.arm_neon.vector_contract_to_bfmmla"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.arm_neon.vector_contract_to_bfmmla
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.arm_neon.vector_contract_to_bfmmla"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
