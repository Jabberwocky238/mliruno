#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Replace all `target` payload ops with the single op that is contained in
/// this op's region. All targets must have zero arguments and must be isolated
/// from above.
///
/// This op is for debugging/experiments only.
///
/// #### Return modes
///
/// This operation consumes the `target` handle.
#[mlir::op(
    "transform.structured.replace",
    format = "$target attr-dict-with-keyword $bodyRegion `:` custom<SemiFunctionType>(type($target), type($replacement), \"false\")",
    results(replacement),
    traits(NoTerminator)
)]
pub struct ReplaceOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub target_ty: Type<'a>,
    pub replacement: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_replace_hand {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.replace %0 {
      builtin.module {
      }
    } : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.replace %0 {
      builtin.module {
      }
    } : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.replace"(%0) ({
      "builtin.module"() ({
      ^bb0:
      }) : () -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
