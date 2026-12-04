#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_type`: Get a parameter containing the type of the given value
///
/// This operation creates a new Transform parameter containing the
/// type(s) of the value(s) associated with the operand handle.
///
/// This transform never fails.
#[mlir::op("transform.get_type", format = "(`elemental` $elemental^)? $value attr-dict `:`functional-type($value, $type_param)", results(type_param), effects(custom), ods("elemental" = C::Unit))]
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
    }
}
