#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.or`: a boolean disjunction
///
/// This operation performs a boolean disjunction.
/// The semantics are equivalent to the 'or' operator in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2).
/// of the SMT-LIB Standard 2.7.
///
/// It supports a variadic number of operands, but requires at least two.
/// This is because the operator is annotated with the `:left-assoc` attribute
/// which means that `op a b c` is equivalent to `(op (op a b) c)`.
#[mlir::op(
    "smt.or",
    format = "$inputs attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "inputs" = Tp::Dialect("smt.bool"),
        "result" = Tp::Dialect("smt.bool")
    )
)]
pub struct OrOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!smt.bool")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept or_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %param_as_param = transform.param.constant true -> !transform.param<i1>

    transform.smt.constrain_params(%param_as_param) : (!transform.param<i1>) -> () {
      ^bb0(%param_as_smt_var: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %falsehood = smt.eq %c0, %c1 : !smt.int
      %true_iff_param_is = smt.or %param_as_smt_var, %falsehood
      smt.assert %true_iff_param_is
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant true -> !transform.param<i1>
    transform.smt.constrain_params(%0) : (!transform.param<i1>) -> () {
    ^bb0(%arg1: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %1 = smt.eq %c0, %c1 : !smt.int
      %2 = smt.or %arg1, %1
      smt.assert %2
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"(%1, %2) : (!smt.int, !smt.int) -> !smt.bool
      %4 = "smt.or"(%arg1, %3) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i1>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept or_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"(%1, %2) : (!smt.int, !smt.int) -> !smt.bool
      %4 = "smt.or"() : () -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i1>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant true -> !transform.param<i1>
    transform.smt.constrain_params(%0) : (!transform.param<i1>) -> () {
    ^bb0(%arg1: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %1 = smt.eq %c0, %c1 : !smt.int
      %2 = smt.or 
      smt.assert %2
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"(%1, %2) : (!smt.int, !smt.int) -> !smt.bool
      %4 = "smt.or"() : () -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i1>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
