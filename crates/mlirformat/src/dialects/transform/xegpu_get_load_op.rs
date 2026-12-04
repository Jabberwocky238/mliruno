#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.get_load_op`: Get a handle to the load_nd op in producer chain of a value.
///
/// Traces the producers of the given value until an `xegpu.load_nd` or
/// `xegpu.load` op is found. Returns a handle to it. Currently traces
/// producers by following only the first operand of producer ops.
#[mlir::op(
    "transform.xegpu.get_load_op",
    format = "$target attr-dict `:` functional-type($target, $loadNdHandle)",
    results(load_nd_handle)
)]
pub struct GetLoadOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    #[dtype(name = "loadNdHandle")]
    pub load_nd_handle: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xegpu_get_load_op_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.extf"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.get_load_op %1 : (!transform.any_value) -> !transform.any_op
    transform.debug.emit_remark_at %2, "found load op" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["arith.extf"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.get_load_op %1 : (!transform.any_value) -> !transform.any_op
    transform.debug.emit_remark_at %2, "found load op" : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.extf"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.get_load_op"(%1) : (!transform.any_value) -> !transform.any_op
    "transform.debug.emit_remark_at"(%2) <{message = "found load op"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
