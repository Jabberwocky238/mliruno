#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_type`: Get a parameter containing the type of the given value
///
/// This operation creates a new Transform parameter containing the
/// type(s) of the value(s) associated with the operand handle.
///
/// This transform never fails.
#[mlir::op(
    "transform.get_type",
    format = "(`elemental` $elemental^)? $value attr-dict `:`functional-type($value, $type_param)",
    results(type_param),
    effects(custom),
    ods("elemental" = C::Unit)
)]
pub struct GetTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub elemental: bool,
    pub value_ty: Type<'a>,
    pub type_param: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_type_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["arith.extf"]} in %arg0 : (!transform.any_op) -> !transform.op<"arith.extf">
    %1 = transform.get_result %0[0] : (!transform.op<"arith.extf">) -> !transform.any_value
    %2 = transform.get_type %1 : (!transform.any_value) -> !transform.type
    transform.debug.emit_param_as_remark %2 at %0 : !transform.type, !transform.op<"arith.extf">
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["arith.extf"]} in %arg0 : (!transform.any_op) -> !transform.op<"arith.extf">
    %1 = transform.get_result %0[0] : (!transform.op<"arith.extf">) -> !transform.any_value
    %2 = transform.get_type %1 : (!transform.any_value) -> !transform.type
    transform.debug.emit_param_as_remark %2 at %0 : !transform.type, !transform.op<"arith.extf">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.extf"]}> : (!transform.any_op) -> !transform.op<"arith.extf">
    %1 = "transform.get_result"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.op<"arith.extf">) -> !transform.any_value
    %2 = "transform.get_type"(%1) : (!transform.any_value) -> !transform.type
    "transform.debug.emit_param_as_remark"(%2, %0) : (!transform.type, !transform.op<"arith.extf">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_type_cover_0 {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %results, %types = transform.foreach %0 : !transform.any_op -> !transform.any_value, !transform.any_param {
    ^bb0(%op0 : !transform.any_op):
      %result = transform.get_result %op0[0] : (!transform.any_op) -> !transform.any_value
      %type = transform.get_type elemental %result  : (!transform.any_value) -> !transform.any_param
      transform.yield %result, %type : !transform.any_value, !transform.any_param
    }
    transform.debug.emit_remark_at %results, "result selected" : !transform.any_value
    transform.debug.emit_param_as_remark %types, "elemental types" at %0 : !transform.any_param, !transform.any_op

    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1:2 = transform.foreach %0 : !transform.any_op -> !transform.any_value, !transform.any_param {
    ^bb0(%arg1: !transform.any_op):
      %2 = transform.get_result %arg1[0] : (!transform.any_op) -> !transform.any_value
      %3 = transform.get_type elemental %2 : (!transform.any_value) -> !transform.any_param
      transform.yield %2, %3 : !transform.any_value, !transform.any_param
    }
    transform.debug.emit_remark_at %1#0, "result selected" : !transform.any_value
    transform.debug.emit_param_as_remark %1#1, "elemental types" at %0 : !transform.any_param, !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.foreach"(%0) ({
    ^bb0(%arg1: !transform.any_op):
      %2 = "transform.get_result"(%arg1) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %3 = "transform.get_type"(%2) <{elemental}> : (!transform.any_value) -> !transform.any_param
      "transform.yield"(%2, %3) : (!transform.any_value, !transform.any_param) -> ()
    }) : (!transform.any_op) -> (!transform.any_value, !transform.any_param)
    "transform.debug.emit_remark_at"(%1#0) <{message = "result selected"}> : (!transform.any_value) -> ()
    "transform.debug.emit_param_as_remark"(%1#1, %0) <{message = "elemental types"}> : (!transform.any_param, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
