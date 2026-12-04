#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_consumers_of_result`: Get handle to the consumers of this operation's result number
///
/// The handle defined by this Transform op corresponds to all operations that
/// consume the SSA value defined by the `target` and `result_number`
/// arguments.
/// This operation applies to a single payload operation, otherwise it produces
/// a definite failure.
/// The return handle points to the consuming operations operations, which can
/// be empty.
#[mlir::op(
    "transform.get_consumers_of_result",
    format = "$target `[` $result_number `]` attr-dict `:` functional-type($target, $consumers)",
    results(consumers),
    traits(NavigationTransformOpTrait),
    effects(custom),
    ods("result_number" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct GetConsumersOfResult<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub result_number: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub consumers: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_consumers_of_result_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %muli = transform.structured.match ops{["arith.muli"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %addi = transform.get_consumers_of_result %muli[0] : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %addi, "found addi" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["arith.muli"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_consumers_of_result %0[0] : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %1, "found addi" : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.muli"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_consumers_of_result"(%0) <{result_number = 0 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.debug.emit_remark_at"(%1) <{message = "found addi"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
