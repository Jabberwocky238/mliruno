#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.memref.multibuffer`: Multibuffers an allocation
///
/// Transformation to do multi-buffering/array expansion to remove
/// dependencies on the temporary allocation between consecutive loop
/// iterations. This transform expands the size of an allocation by
/// a given multiplicative factor and fixes up any users of the
/// multibuffered allocation.
/// If skip analysis is not set the transformation will only apply
/// if it can prove that there is no data being carried across loop
/// iterations.
///
/// #### Return modes
///
/// This operation returns the new allocation if multi-buffering
/// succeeds, and failure otherwise.
#[mlir::op(
    "transform.memref.multibuffer",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed),
    types("target" = Tp::Dialect("transform.op"))
)]
pub struct MemRefMultiBufferOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'a>,
    pub skip_analysis: bool,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memref_multibuffer_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["memref.alloc"]} in %arg1 : (!transform.any_op) -> !transform.op<"memref.alloc">
    %1 = transform.memref.multibuffer %0 {factor = 2 : i64} : (!transform.op<"memref.alloc">) -> !transform.any_op
    // Verify that the returned handle is usable.
    transform.debug.emit_remark_at %1, "transformed" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["memref.alloc"]} in %arg0 : (!transform.any_op) -> !transform.op<"memref.alloc">
    %1 = transform.memref.multibuffer %0 {factor = 2 : i64} : (!transform.op<"memref.alloc">) -> !transform.any_op
    transform.debug.emit_remark_at %1, "transformed" : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["memref.alloc"]}> : (!transform.any_op) -> !transform.op<"memref.alloc">
    %1 = "transform.memref.multibuffer"(%0) <{factor = 2 : i64}> : (!transform.op<"memref.alloc">) -> !transform.any_op
    "transform.debug.emit_remark_at"(%1) <{message = "transformed"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept memref_multibuffer_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["memref.alloc"]} in %arg1 : (!transform.any_op) -> !transform.op<"memref.alloc">
    %1 = transform.memref.multibuffer %0 {factor = 2 : i64, skip_analysis} : (!transform.op<"memref.alloc">) -> !transform.any_op
    // Verify that the returned handle is usable.
    transform.debug.emit_remark_at %1, "transformed" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["memref.alloc"]} in %arg0 : (!transform.any_op) -> !transform.op<"memref.alloc">
    %1 = transform.memref.multibuffer %0 {factor = 2 : i64, skip_analysis} : (!transform.op<"memref.alloc">) -> !transform.any_op
    transform.debug.emit_remark_at %1, "transformed" : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["memref.alloc"]}> : (!transform.any_op) -> !transform.op<"memref.alloc">
    %1 = "transform.memref.multibuffer"(%0) <{factor = 2 : i64, skip_analysis}> : (!transform.op<"memref.alloc">) -> !transform.any_op
    "transform.debug.emit_remark_at"(%1) <{message = "transformed"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
