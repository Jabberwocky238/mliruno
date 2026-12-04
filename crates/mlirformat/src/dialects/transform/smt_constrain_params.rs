#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Transform as Rules;

/// `transform.smt.constrain_params`: Express contraints on params interpreted as symbolic values
///
/// Allows expressing constraints on params using the SMT dialect.
///
/// Each Transform-dialect param provided as an operand has a corresponding
/// argument of SMT-type in the region. The SMT-Dialect ops in the region use
/// these params-as-SMT-vars as operands, thereby expressing relevant
/// constraints on their allowed values.
///
/// Computations w.r.t. passed-in params can also be expressed through the
/// region's SMT-ops. Namely, the constraints express relationships to other
/// SMT-variables which can then be yielded from the region (with `smt.yield`).
///
/// The semantics of this op is that all the ops in the region together express
/// a constraint on the params-interpreted-as-smt-vars. The op fails in case the
/// expressed constraint is not satisfiable per SMTLIB semantics. Otherwise the
/// op succeeds and any one satisfying assignment is used to map the
/// SMT-variables yielded in the region to `transform.param`s.
///
/// ---
///
/// TODO: currently the operational semantics per the Transform interpreter is
/// to always fail. The intention is build out support for hooking in your own
/// operational semantics so you can invoke your favourite solver to determine
/// satisfiability of the corresponding constraint problem.
#[mlir::op(
    "transform.smt.constrain_params",
    format = "`(` $params `)` attr-dict `:` functional-type($params, $results) $body",
    results(results),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::smt::YieldOp
    ),
    verifier
)]
pub struct ConstrainParamsOp<'a> {
    #[slot(params_ty)]
    pub params: Vec<ValueId>,
    pub body: RegionId,
    pub params_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for ConstrainParamsOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some((_, args)) = Rules::body(v, op, 0)
                && args != v.ssa().operands(op).len()
            {
                return Err("must have the same number of block arguments as operands".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept smt_constrain_params_accept_0 {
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
        accept smt_constrain_params_accept_1 {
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
        accept smt_constrain_params_accept_2 {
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
        reject_verify smt_constrain_params_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"() ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"(%1, %2) : (!smt.int, !smt.int) -> !smt.bool
      %4 = "smt.or"(%arg1, %3) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : () -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'transform.smt.constrain_params' op must have the same number of block arguments as operands"#,
        }
    }
}
