#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Replace a tensor.empty with a bufferization.tensor_alloc.
///
/// #### Return modes
///
/// This operation consumes the `target` handle and produces the `transformed`
/// handle. `target` is expected to be a `tensor.empty` operation. The transform
/// always succeeds.
#[mlir::op(
    "transform.bufferization.empty_tensor_to_alloc_tensor",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed),
    types(
        "target" = Tp::Dialect("transform.op"),
        "transformed" = Tp::Dialect("transform.op")
    )
)]
pub struct EmptyTensorToAllocTensorOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bufferization_empty_tensor_to_alloc_tensor_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.empty"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.cast %0 : !transform.any_op to !transform.op<"tensor.empty">
    transform.bufferization.empty_tensor_to_alloc_tensor %1 : (!transform.op<"tensor.empty">) -> !transform.op<"bufferization.alloc_tensor">
    transform.yield
  }
}

// Expect `bufferization.empty_tensor_to_alloc_tensor` to replace the tensor.empty.
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.empty"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.cast %0 : !transform.any_op to !transform.op<"tensor.empty">
    %2 = transform.bufferization.empty_tensor_to_alloc_tensor %1 : (!transform.op<"tensor.empty">) -> !transform.op<"bufferization.alloc_tensor">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.empty"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.cast"(%0) : (!transform.any_op) -> !transform.op<"tensor.empty">
    %2 = "transform.bufferization.empty_tensor_to_alloc_tensor"(%1) : (!transform.op<"tensor.empty">) -> !transform.op<"bufferization.alloc_tensor">
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
