#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// // TODO:
#[mlir::op(
    "transform.apply_patterns.linalg.fold_pack_unpack_into_empty",
    format = "attr-dict"
)]
pub struct ApplyFoldPackUnpackIntoEmptyPatternsOp<'a> {
    #[attr(default = "false")]
    pub fold_single_use_only: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_fold_pack_unpack_into_empty_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.linalg.fold_pack_unpack_into_empty"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.linalg.fold_pack_unpack_into_empty
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.linalg.fold_pack_unpack_into_empty"() <{fold_single_use_only = false}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
