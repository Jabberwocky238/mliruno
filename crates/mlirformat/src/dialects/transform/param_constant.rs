#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.param.constant`: Produces a new transform dialect parameter value associated with the given attribute
///
/// Produces a new transform dialect parameter associated with the singleton
/// list containing the given attribute. The operation itself always succeeds,
/// but the general association check may fail if the parameter type does not
/// accept the given kind of attribute as valid.
#[mlir::op(
    "transform.param.constant",
    format = "$value attr-dict `->` type($param)",
    results(param),
    traits(ParamProducerTransformOpTrait),
    effects(custom)
)]
pub struct ParamConstantOp<'a> {
    pub value: Attribute<'a>,
    pub param: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept param_constant_accept_0 {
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
        accept param_constant_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constrained_param(%arg0: !transform.any_op {transform.readonly}) {
    %param_as_param = transform.param.constant 42 -> !transform.param<i64>

    transform.smt.constrain_params(%param_as_param) : (!transform.param<i64>) -> () {
      ^bb0(%param_as_smt_var: !smt.int):
      %c0 = smt.int.constant 0
      %c43 = smt.int.constant 43
      %lower_bound = smt.int.cmp le %c0, %param_as_smt_var
      smt.assert %lower_bound
      %upper_bound = smt.int.cmp le %param_as_smt_var, %c43
      smt.assert %upper_bound
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constrained_param(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant 42 : i64 -> !transform.param<i64>
    transform.smt.constrain_params(%0) : (!transform.param<i64>) -> () {
    ^bb0(%arg1: !smt.int):
      %c0 = smt.int.constant 0
      %c43 = smt.int.constant 43
      %1 = smt.int.cmp le %c0, %arg1
      smt.assert %1
      %2 = smt.int.cmp le %arg1, %c43
      smt.assert %2
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_constrained_param"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 42 : i64}> : () -> !transform.param<i64>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.int):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 43 : ui8}> : () -> !smt.int
      %3 = "smt.int.cmp"(%1, %arg1) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%3) : (!smt.bool) -> ()
      %4 = "smt.int.cmp"(%arg1, %2) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept param_constant_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constraint_on_multiple_params_returning_computed_value(%arg0: !transform.any_op {transform.readonly}) {
    %param_a = transform.param.constant 4 -> !transform.param<i64>
    %param_b = transform.param.constant 32 -> !transform.param<i64>

    %divisor = transform.smt.constrain_params(%param_a, %param_b) : (!transform.param<i64>, !transform.param<i64>) -> (!transform.param<i64>) {
      ^bb0(%var_a: !smt.int, %var_b: !smt.int):
      %divisor = smt.int.div %var_b, %var_a
      %c0 = smt.int.constant 0
      %remainder = smt.int.mod %var_b, %var_a
      %eq = smt.eq %remainder, %c0 : !smt.int
      smt.assert %eq
      smt.yield %divisor : !smt.int
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constraint_on_multiple_params_returning_computed_value(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant 4 : i64 -> !transform.param<i64>
    %1 = transform.param.constant 32 : i64 -> !transform.param<i64>
    %2 = transform.smt.constrain_params(%0, %1) : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64> {
    ^bb0(%arg1: !smt.int, %arg2: !smt.int):
      %3 = smt.int.div %arg2, %arg1
      %c0 = smt.int.constant 0
      %4 = smt.int.mod %arg2, %arg1
      %5 = smt.eq %4, %c0 : !smt.int
      smt.assert %5
      smt.yield %3 : !smt.int
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_constraint_on_multiple_params_returning_computed_value"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 4 : i64}> : () -> !transform.param<i64>
    %1 = "transform.param.constant"() <{value = 32 : i64}> : () -> !transform.param<i64>
    %2 = "transform.smt.constrain_params"(%0, %1) ({
    ^bb0(%arg1: !smt.int, %arg2: !smt.int):
      %3 = "smt.int.div"(%arg2, %arg1) : (!smt.int, !smt.int) -> !smt.int
      %4 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %5 = "smt.int.mod"(%arg2, %arg1) : (!smt.int, !smt.int) -> !smt.int
      %6 = "smt.eq"(%5, %4) : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%6) : (!smt.bool) -> ()
      "smt.yield"(%3) : (!smt.int) -> ()
    }) : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
