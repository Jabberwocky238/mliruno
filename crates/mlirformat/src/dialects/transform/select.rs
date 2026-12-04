#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.select`: Select payload ops by name
///
/// The handle defined by this Transform op corresponds to all operations among
/// `target` that have the specified properties. Currently the following
/// properties are supported:
///
/// - `op_name`: The op must have the specified name.
///
/// The result payload ops are in the same relative order as the targeted ops.
/// This transform op reads the `target` handle and produces the `result`
/// handle. It reads the payload, but does not modify it.
#[mlir::op(
    "transform.select",
    format = "$op_name `in` $target attr-dict `:` functional-type($target, $result)",
    results(result),
    traits(NavigationTransformOpTrait),
    effects(custom),
    ods("op_name" = C::Str)
)]
pub struct SelectOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub op_name: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept select_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    // Match all ops inside the function (including the function itself).
    %func_op = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %0 = transform.structured.match in %func_op : (!transform.any_op) -> !transform.any_op
    %p = transform.num_associations %0 : (!transform.any_op) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %p : !transform.param<i64>

    // Select "test.foo".
    %foo = transform.select "test.foo" in %0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %foo, "found foo" : !transform.any_op

    // Select "test.bar".
    %bar = transform.select "test.bar" in %0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %bar, "found bar" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match in %0 : (!transform.any_op) -> !transform.any_op
    %2 = transform.num_associations %1 : (!transform.any_op) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %2 : !transform.param<i64>
    %3 = transform.select "test.foo" in %1 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %3, "found foo" : !transform.any_op
    %4 = transform.select "test.bar" in %1 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %4, "found bar" : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%0) : (!transform.any_op) -> !transform.any_op
    %2 = "transform.num_associations"(%1) : (!transform.any_op) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%2) : (!transform.param<i64>) -> ()
    %3 = "transform.select"(%1) <{op_name = "test.foo"}> : (!transform.any_op) -> !transform.any_op
    "transform.debug.emit_remark_at"(%3) <{message = "found foo"}> : (!transform.any_op) -> ()
    %4 = "transform.select"(%1) <{op_name = "test.bar"}> : (!transform.any_op) -> !transform.any_op
    "transform.debug.emit_remark_at"(%4) <{message = "found bar"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
