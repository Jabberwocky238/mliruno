#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that operations like tensor.pad and tensor.extract_slice should
/// be folded into linalg.pack and linalg.unpack operations, respectively.
#[mlir::op(
    "transform.apply_patterns.tensor.fold_into_pack_and_unpack",
    format = "attr-dict"
)]
pub struct ApplyFoldIntoPackAndUnpackPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_fold_into_pack_and_unpack_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.fold_into_pack_and_unpack"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.fold_into_pack_and_unpack
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.fold_into_pack_and_unpack"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
