#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.num_associations`: Returns the number of payload objects associated with the argument
///
/// Given an argument, handle or parameter, returns a new parameter associated
/// with a single 64-bit number that corresponds to the number of payload
/// objects (operations or values for a handle, attributes for a parameter)
/// associated with the argument.
///
/// Always succeeds.
#[mlir::op(
    "transform.num_associations",
    format = "$handle attr-dict `:` functional-type($handle, $num)",
    results(num),
    traits(ParamProducerTransformOpTrait),
    effects(custom)
)]
pub struct NumAssociationsOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'a>,
    pub num: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept num_associations_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %addui = transform.structured.match ops{["arith.addi"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %operands = transform.get_operand %addui[all] : (!transform.any_op) -> !transform.any_value
    %p = transform.num_associations %operands : (!transform.any_value) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %p : !transform.param<i64>
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[all] : (!transform.any_op) -> !transform.any_value
    %2 = transform.num_associations %1 : (!transform.any_value) -> !transform.param<i64>
    transform.debug.emit_param_as_remark %2 : !transform.param<i64>
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.num_associations"(%1) : (!transform.any_value) -> !transform.param<i64>
    "transform.debug.emit_param_as_remark"(%2) : (!transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
