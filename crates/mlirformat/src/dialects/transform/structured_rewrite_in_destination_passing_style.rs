#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Rewrite a supported tensor operation that is not in destination-passing style
/// into a form that is in destination-passing style.
/// Currently supported operations are:
///   - tensor.pad
///   - tensor.generate
///   - tensor.from_elements
/// This dichotomy hints at a future interface, for now the implementation just
/// switches between different implementation.
///
/// #### Return modes
///
/// This operation ignores non-unsupported ops and drops them from the return.
/// If all the operations referred to by the `target` handle generalize
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.
/// The return handle points to a subset of successfully produced operations:
///   - `tensor.pad` case, the returned handle points to the tensor.insert_slice.
///   - `tensor.generate` case, the returned handle points to the linalg.generic.
///   - `tensor.from_elements` case, the returned handle points to the last
///     `tensor.insert`.
#[mlir::op(
    "transform.structured.rewrite_in_destination_passing_style",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct RewriteInDestinationPassingStyleOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_rewrite_in_destination_passing_style_accept_0 {
            input: r#"func.func @tensor_from_elements_0d(%arg0: index) -> tensor<index> {
  %0 = tensor.from_elements %arg0 : tensor<index>
  return %0 : tensor<index>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.from_elements"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.structured.rewrite_in_destination_passing_style %0
      : (!transform.any_op) -> !transform.any_op
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @tensor_from_elements_0d(%arg0: index) -> tensor<index> {
    %from_elements = tensor.from_elements %arg0 : tensor<index>
    return %from_elements : tensor<index>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["tensor.from_elements"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.rewrite_in_destination_passing_style %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> tensor<index>, sym_name = "tensor_from_elements_0d"}> ({
  ^bb0(%arg1: index):
    %2 = "tensor.from_elements"(%arg1) : (index) -> tensor<index>
    "func.return"(%2) : (tensor<index>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.from_elements"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.rewrite_in_destination_passing_style"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_rewrite_in_destination_passing_style_accept_1 {
            input: r#"func.func @tensor_from_elements_1d(%arg0: index, %arg1: index) -> tensor<2xindex> {
  %0 = tensor.from_elements %arg0, %arg1 : tensor<2xindex>
  return %0 : tensor<2xindex>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.from_elements"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.structured.rewrite_in_destination_passing_style %0
      : (!transform.any_op) -> !transform.any_op
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @tensor_from_elements_1d(%arg0: index, %arg1: index) -> tensor<2xindex> {
    %from_elements = tensor.from_elements %arg0, %arg1 : tensor<2xindex>
    return %from_elements : tensor<2xindex>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["tensor.from_elements"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.rewrite_in_destination_passing_style %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> tensor<2xindex>, sym_name = "tensor_from_elements_1d"}> ({
  ^bb0(%arg1: index, %arg2: index):
    %2 = "tensor.from_elements"(%arg1, %arg2) : (index, index) -> tensor<2xindex>
    "func.return"(%2) : (tensor<2xindex>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.from_elements"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.rewrite_in_destination_passing_style"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_rewrite_in_destination_passing_style_accept_2 {
            input: r#"func.func @tensor_from_elements_2d(%arg0: index, %arg1: index) -> tensor<3x2xindex> {
  %0 = tensor.from_elements %arg0, %arg1, %arg0, %arg1, %arg0, %arg1
         : tensor<3x2xindex>
  return %0 : tensor<3x2xindex>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.from_elements"]} in %arg1
      : (!transform.any_op) -> !transform.any_op
    transform.structured.rewrite_in_destination_passing_style %0
      : (!transform.any_op) -> !transform.any_op
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @tensor_from_elements_2d(%arg0: index, %arg1: index) -> tensor<3x2xindex> {
    %from_elements = tensor.from_elements %arg0, %arg1, %arg0, %arg1, %arg0, %arg1 : tensor<3x2xindex>
    return %from_elements : tensor<3x2xindex>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["tensor.from_elements"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.rewrite_in_destination_passing_style %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> tensor<3x2xindex>, sym_name = "tensor_from_elements_2d"}> ({
  ^bb0(%arg1: index, %arg2: index):
    %2 = "tensor.from_elements"(%arg1, %arg2, %arg1, %arg2, %arg1, %arg2) : (index, index, index, index, index, index) -> tensor<3x2xindex>
    "func.return"(%2) : (tensor<3x2xindex>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.from_elements"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.rewrite_in_destination_passing_style"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
